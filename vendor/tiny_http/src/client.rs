use ascii::AsciiString;

use std::io::Error as IoError;
use std::io::Result as IoResult;
use std::io::{BufReader, BufWriter, ErrorKind, Read};

use std::net::SocketAddr;
use std::str::FromStr;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::common::{HTTPVersion, Method};
use crate::util::{Clock, RefinedTcpStream};
use crate::util::{SequentialReader, SequentialReaderBuilder, SequentialWriterBuilder};
use crate::{Limits, Request};


/// A ClientConnection is an object that will store a socket to a client
/// and return Request objects.
pub struct ClientConnection {
    // address of the client
    remote_addr: IoResult<Option<SocketAddr>>,

    // sequence of Readers to the stream, so that the data is not read in
    //  the wrong order
    source: SequentialReaderBuilder<BufReader<RefinedTcpStream>>,

    // sequence of Writers to the stream, to avoid writing response #2 before
    //  response #1
    sink: SequentialWriterBuilder<BufWriter<RefinedTcpStream>>,

    // Reader to read the next header from
    next_header_source: SequentialReader<BufReader<RefinedTcpStream>>,

    // set to true if we know that the previous request is the last one
    no_more_requests: bool,

    // true if the connection goes through SSL
    secure: bool,

    // Involve's patch (rung V.5, vendor/README.md): the bounds on a
    // request's head and on the connection's time (`Limits`), the clocks of
    // the two halves (`util::clock`), and the server's closing flag: once
    // it is set the connection takes no new request.
    limits: Arc<Limits>,
    read_clock: Arc<Clock>,
    write_clock: Arc<Clock>,
    closing: Arc<AtomicBool>,
}

/// Error that can happen when reading a request.
#[derive(Debug)]
enum ReadError {
    WrongRequestLine,
    WrongHeader(HTTPVersion),
    /// the client sent an unrecognized `Expect` header
    ExpectationFailed(HTTPVersion),
    ReadIoError(IoError),
    // Involve's patch (rung V.5): no request came within the keep-alive
    // limit (closed without an answer), a request line too long (414), a
    // head too large (431), and a request read while the server closes (503)
    Idle,
    UriTooLong,
    HeadTooLarge(HTTPVersion),
    Closing(HTTPVersion),
}

/// Why a line of the head could not be read (Involve's patch, rung V.5).
enum LineError {
    Io(IoError),
    NotAscii,
    /// the line passed its own bound or the head's
    TooLong,
}

impl ClientConnection {
    /// Creates a new `ClientConnection` that takes ownership of the `TcpStream`.
    pub fn new(
        write_socket: RefinedTcpStream,
        mut read_socket: RefinedTcpStream,
        limits: Arc<Limits>,
        closing: Arc<AtomicBool>,
    ) -> ClientConnection {
        let remote_addr = read_socket.peer_addr();
        let secure = read_socket.secure();
        let read_clock = read_socket.clock();
        let write_clock = write_socket.clock();

        let mut source = SequentialReaderBuilder::new(BufReader::with_capacity(1024, read_socket));
        let first_header = source.next().unwrap();

        ClientConnection {
            source,
            sink: SequentialWriterBuilder::new(BufWriter::with_capacity(1024, write_socket)),
            remote_addr,
            next_header_source: first_header,
            no_more_requests: false,
            secure,
            limits,
            read_clock,
            write_clock,
            closing,
        }
    }

    /// true if the connection is HTTPS
    pub fn secure(&self) -> bool {
        self.secure
    }

    /// Reads the next line from self.next_header_source.
    ///
    /// Reads until `CRLF` is reached. The next read will start
    ///  at the first byte of the new line.
    ///
    /// Involve's patch (rungs V.3, V.5): a line is read up to `line_max`
    /// bytes and within what is left of the head's `budget`; past either
    /// it is [`LineError::TooLong`] (414 or 431, the caller says which) and
    /// the connection is closed, as after a malformed header - upstream
    /// held every byte the client sent before a CRLF.  `first` is called at
    /// the line's first byte (the request line's: the keep-alive wait ends
    /// there, the head's limit begins).
    fn read_next_line(
        &mut self,
        budget: &mut usize,
        line_max: usize,
        mut first: Option<&mut dyn FnMut()>,
    ) -> Result<AsciiString, LineError> {
        let mut buf = Vec::new();
        let mut prev_byte_was_cr = false;

        loop {
            let byte = self.next_header_source.by_ref().bytes().next();

            let byte = match byte {
                Some(b) => b.map_err(LineError::Io)?,
                None => {
                    return Err(LineError::Io(IoError::new(
                        ErrorKind::ConnectionAborted,
                        "Unexpected EOF",
                    )))
                }
            };
            if let Some(f) = first.take() {
                f();
            }

            if byte == b'\n' && prev_byte_was_cr {
                buf.pop(); // removing the '\r'
                return AsciiString::from_ascii(buf).map_err(|_| LineError::NotAscii);
            }

            prev_byte_was_cr = byte == b'\r';

            if *budget == 0 || buf.len() >= line_max {
                return Err(LineError::TooLong);
            }
            *budget -= 1;
            buf.push(byte);
        }
    }

    /// Reads a request from the stream.
    /// Blocks until the header has been read.
    fn read(&mut self) -> Result<Request, ReadError> {
        // Involve's patch (rung V.5): the wait for a request is the
        // keep-alive limit; from its first byte the head has its own
        let limits = self.limits.clone();
        self.read_clock.arm(limits.idle);
        let mut budget = limits.head_bytes;
        let (method, path, version, headers) = {
            // reading the request line
            let (method, path, version) = {
                let clock = self.read_clock.clone();
                let mut started = false;
                let mut on_first = || {
                    started = true;
                    clock.arm(limits.head);
                };
                let line =
                    self.read_next_line(&mut budget, limits.request_line, Some(&mut on_first));
                let line = line.map_err(|e| match e {
                    LineError::TooLong => ReadError::UriTooLong,
                    LineError::NotAscii => ReadError::WrongRequestLine,
                    // no byte of a request within the keep-alive limit:
                    // the connection is closed with no answer
                    LineError::Io(e) if !started && e.kind() == ErrorKind::TimedOut => {
                        ReadError::Idle
                    }
                    LineError::Io(e) => ReadError::ReadIoError(e),
                })?;

                parse_request_line(
                    line.as_str().trim(), // TODO: remove this conversion
                )?
            };

            // getting all headers
            let headers = {
                let mut headers = Vec::new();
                loop {
                    let line = self
                        .read_next_line(&mut budget, limits.header_line, None)
                        .map_err(|e| match e {
                            LineError::TooLong => ReadError::HeadTooLarge(version.clone()),
                            LineError::NotAscii => ReadError::WrongHeader(version.clone()),
                            LineError::Io(e) => ReadError::ReadIoError(e),
                        })?;

                    if line.is_empty() {
                        break;
                    };
                    if headers.len() >= limits.headers {
                        return Err(ReadError::HeadTooLarge(version));
                    }
                    headers.push(match FromStr::from_str(line.as_str().trim()) {
                        // TODO: remove this conversion
                        Ok(h) => h,
                        _ => return Err(ReadError::WrongHeader(version)),
                    });
                }

                headers
            };

            (method, path, version, headers)
        };

        // Involve's patch (rung V.5): a request whose head arrives while
        // the server closes is answered 503 and the connection closed
        if self.closing.load(Ordering::SeqCst) {
            return Err(ReadError::Closing(version));
        }

        // building the writer for the request
        let writer = self.sink.next().unwrap();

        // follow-up for next potential request
        let mut data_source = self.source.next().unwrap();
        std::mem::swap(&mut self.next_header_source, &mut data_source);

        // building the next reader
        let request = crate::request::new_request(
            self.secure,
            method,
            path,
            version.clone(),
            headers,
            *self.remote_addr.as_ref().unwrap(),
            data_source,
            writer,
            Some(crate::request::Bounds {
                limits: self.limits.clone(),
                read_clock: self.read_clock.clone(),
                write_clock: self.write_clock.clone(),
            }),
        )
        .map_err(|e| {
            use crate::request;
            match e {
                request::RequestCreationError::CreationIoError(e) => ReadError::ReadIoError(e),
                request::RequestCreationError::ExpectationFailed => {
                    ReadError::ExpectationFailed(version)
                }
            }
        })?;

        // return the request
        Ok(request)
    }
}

impl Iterator for ClientConnection {
    type Item = Request;

    /// Blocks until the next Request is available.
    /// Returns None when no new Requests will come from the client.
    fn next(&mut self) -> Option<Request> {
        use crate::{Response, StatusCode};

        // the client sent a "connection: close" header in this previous request
        //  or is using HTTP 1.0, meaning that no new request will come
        if self.no_more_requests {
            return None;
        }

        // Involve's patch (rung V.5): a closing server takes no new request
        if self.closing.load(Ordering::SeqCst) {
            return None;
        }

        loop {
            let rq = match self.read() {
                Err(ReadError::Idle) => return None,

                // Involve's patch (rung V.5): the head's bounds and the
                // closing server, each answered and the connection closed
                // (the rest of a head too long is unread)
                Err(ReadError::UriTooLong) => {
                    let writer = self.sink.next().unwrap();
                    self.write_clock.arm(self.limits.write);
                    let response = Response::new_empty(StatusCode(414));
                    response
                        .raw_print(writer, HTTPVersion(1, 1), &[], false, None)
                        .ok();
                    return None;
                }

                Err(ReadError::HeadTooLarge(ver)) => {
                    let writer = self.sink.next().unwrap();
                    self.write_clock.arm(self.limits.write);
                    let response = Response::new_empty(StatusCode(431));
                    response.raw_print(writer, ver, &[], false, None).ok();
                    return None;
                }

                Err(ReadError::Closing(ver)) => {
                    let writer = self.sink.next().unwrap();
                    self.write_clock.arm(self.limits.write);
                    let response = Response::from_string("the server is shutting down")
                        .with_status_code(StatusCode(503))
                        .with_header(
                            crate::Header::from_bytes(&b"Retry-After"[..], &b"1"[..]).unwrap(),
                        );
                    response.raw_print(writer, ver, &[], false, None).ok();
                    return None;
                }

                Err(ReadError::WrongRequestLine) => {
                    let writer = self.sink.next().unwrap();
                    // Involve's patch (rung V.5): written within the write limit
                    self.write_clock.arm(self.limits.write);
                    let response = Response::new_empty(StatusCode(400));
                    response
                        .raw_print(writer, HTTPVersion(1, 1), &[], false, None)
                        .ok();
                    return None; // we don't know where the next request would start,
                                 // se we have to close
                }

                Err(ReadError::WrongHeader(ver)) => {
                    let writer = self.sink.next().unwrap();
                    // Involve's patch (rung V.5): written within the write limit
                    self.write_clock.arm(self.limits.write);
                    let response = Response::new_empty(StatusCode(400));
                    response.raw_print(writer, ver, &[], false, None).ok();
                    return None; // we don't know where the next request would start,
                                 // se we have to close
                }

                Err(ReadError::ReadIoError(ref err)) if err.kind() == ErrorKind::TimedOut => {
                    // request timeout
                    let writer = self.sink.next().unwrap();
                    // Involve's patch (rung V.5): written within the write limit
                    self.write_clock.arm(self.limits.write);
                    let response = Response::new_empty(StatusCode(408));
                    response
                        .raw_print(writer, HTTPVersion(1, 1), &[], false, None)
                        .ok();
                    return None; // closing the connection
                }

                Err(ReadError::ExpectationFailed(ver)) => {
                    let writer = self.sink.next().unwrap();
                    // Involve's patch (rung V.5): written within the write limit
                    self.write_clock.arm(self.limits.write);
                    let response = Response::new_empty(StatusCode(417));
                    response.raw_print(writer, ver, &[], true, None).ok();
                    return None; // TODO: should be recoverable, but needs handling in case of body
                }

                Err(ReadError::ReadIoError(_)) => return None,

                Ok(rq) => rq,
            };

            // checking HTTP version
            if *rq.http_version() > (1, 1) {
                // Involve's patch (GOAL.md rung V.3, vendor/README.md): the
                // request holds the connection's next writer, so asking the
                // sink for another waited for it for ever - a request line
                // naming HTTP/2.0 or HTTP/3.0 hung its connection, unanswered
                // and never closed.  The 505 goes through the request's own
                // writer, taken from it so its drop sends nothing more.
                let writer = rq.into_writer();
                self.write_clock.arm(self.limits.write); // Involve's patch (rung V.5)
                let response = Response::from_string(
                    "This server only supports HTTP versions 1.0 and 1.1".to_owned(),
                )
                .with_status_code(StatusCode(505));
                response
                    .raw_print(writer, HTTPVersion(1, 1), &[], false, None)
                    .ok();
                continue;
            }

            // updating the status of the connection
            let connection_header = rq
                .headers()
                .iter()
                .find(|h| h.field.equiv("Connection"))
                .map(|h| h.value.as_str());

            let lowercase = connection_header.map(|h| h.to_ascii_lowercase());

            match lowercase {
                Some(ref val) if val.contains("close") => self.no_more_requests = true,
                Some(ref val) if val.contains("upgrade") => self.no_more_requests = true,
                Some(ref val)
                    if !val.contains("keep-alive") && *rq.http_version() == HTTPVersion(1, 0) =>
                {
                    self.no_more_requests = true
                }
                None if *rq.http_version() == HTTPVersion(1, 0) => self.no_more_requests = true,
                _ => (),
            };

            // returning the request
            return Some(rq);
        }
    }
}

/// Parses a "HTTP/1.1" string.
fn parse_http_version(version: &str) -> Result<HTTPVersion, ReadError> {
    let (major, minor) = match version {
        "HTTP/0.9" => (0, 9),
        "HTTP/1.0" => (1, 0),
        "HTTP/1.1" => (1, 1),
        "HTTP/2.0" => (2, 0),
        "HTTP/3.0" => (3, 0),
        _ => return Err(ReadError::WrongRequestLine),
    };

    Ok(HTTPVersion(major, minor))
}

/// Parses the request line of the request.
/// eg. GET / HTTP/1.1
fn parse_request_line(line: &str) -> Result<(Method, String, HTTPVersion), ReadError> {
    let mut parts = line.split(' ');

    let method = parts.next().and_then(|w| w.parse().ok());
    let path = parts.next().map(ToOwned::to_owned);
    let version = parts.next().and_then(|w| parse_http_version(w).ok());

    method
        .and_then(|method| Some((method, path?, version?)))
        .ok_or(ReadError::WrongRequestLine)
}

#[cfg(test)]
mod test {
    #[test]
    fn test_parse_request_line() {
        let (method, path, ver) = super::parse_request_line("GET /hello HTTP/1.1").unwrap();

        assert!(method == crate::Method::Get);
        assert!(path == "/hello");
        assert!(ver == crate::common::HTTPVersion(1, 1));

        assert!(super::parse_request_line("GET /hello").is_err());
        assert!(super::parse_request_line("qsd qsd qsd").is_err());
    }
}
