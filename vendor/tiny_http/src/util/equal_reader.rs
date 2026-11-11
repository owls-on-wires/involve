use std::io::Read;
use std::io::Result as IoResult;
use std::sync::Arc;

use crate::util::Clock;
use std::sync::mpsc::channel;
use std::sync::mpsc::{Receiver, Sender};

/// A `Reader` that reads exactly the number of bytes from a sub-reader.
///
/// If the limit is reached, it returns EOF. If the limit is not reached
/// when the destructor is called, the remaining bytes will be read and
/// thrown away.
pub struct EqualReader<R>
where
    R: Read,
{
    reader: R,
    size: usize,
    last_read_signal: Sender<IoResult<()>>,
    // Involve's patch (rung V.5): the connection's read clock and the most
    // an unread body may drain; past it the clock is closed instead
    drain: Option<(Arc<Clock>, usize)>,
}

impl<R> EqualReader<R>
where
    R: Read,
{
    pub fn new(
        reader: R,
        size: usize,
        drain: Option<(Arc<Clock>, usize)>,
    ) -> (EqualReader<R>, Receiver<IoResult<()>>) {
        let (tx, rx) = channel();

        let r = EqualReader {
            reader,
            size,
            last_read_signal: tx,
            drain,
        };

        (r, rx)
    }
}

impl<R> Read for EqualReader<R>
where
    R: Read,
{
    fn read(&mut self, buf: &mut [u8]) -> IoResult<usize> {
        if self.size == 0 {
            return Ok(0);
        }

        let buf = if buf.len() < self.size {
            buf
        } else {
            &mut buf[..self.size]
        };

        match self.reader.read(buf) {
            Ok(len) => {
                self.size -= len;
                Ok(len)
            }
            err @ Err(_) => err,
        }
    }
}

impl<R> Drop for EqualReader<R>
where
    R: Read,
{
    fn drop(&mut self) {
        let mut remaining_to_read = self.size;
        // Involve's patch (GOAL.md rung V.3, vendor/README.md): the unread
        // body is drained through a fixed buffer.  Upstream allocated
        // `vec![0; remaining_to_read]`, the client's declared
        // Content-Length, on every pass of this loop: one request declaring
        // 99999999999 bytes and dropped unread (every viewer request: it
        // serves GET and HEAD) aborted the whole server on the allocation
        // failure, which no panic hook sees.
        let mut buf = [0u8; 8192];

        // Involve's patch (rung V.5): a body larger than the drain's size
        // bound is not read at all, and one that does not arrive within the
        // drain's time (the request's drop arms it) stops the drain: either
        // way the connection is closed (its clock), as its next request
        // would start inside this body.  Upstream read whatever the client
        // declared for as long as it took: a client that declared a body
        // and sent none held the worker that answered it for ever.
        if let Some((clock, most)) = &self.drain {
            if remaining_to_read > *most {
                clock.close();
                return;
            }
        }
        while remaining_to_read > 0 {
            let n = remaining_to_read.min(buf.len());

            match self.reader.read(&mut buf[..n]) {
                Err(e) => {
                    self.last_read_signal.send(Err(e)).ok();
                    if let Some((clock, _)) = &self.drain {
                        clock.close();
                    }
                    break;
                }
                Ok(0) => {
                    self.last_read_signal.send(Ok(())).ok();
                    if let Some((clock, _)) = &self.drain {
                        clock.close();
                    }
                    break;
                }
                Ok(other) => {
                    remaining_to_read -= other;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EqualReader;
    use std::io::Read;

    #[test]
    fn test_limit() {
        use std::io::Cursor;

        let mut org_reader = Cursor::new("hello world".to_string().into_bytes());

        {
            let (mut equal_reader, _) = EqualReader::new(org_reader.by_ref(), 5, None);

            let mut string = String::new();
            equal_reader.read_to_string(&mut string).unwrap();
            assert_eq!(string, "hello");
        }

        let mut string = String::new();
        org_reader.read_to_string(&mut string).unwrap();
        assert_eq!(string, " world");
    }

    #[test]
    fn test_not_enough() {
        use std::io::Cursor;

        let mut org_reader = Cursor::new("hello world".to_string().into_bytes());

        {
            let (mut equal_reader, _) = EqualReader::new(org_reader.by_ref(), 5, None);

            let mut vec = [0];
            equal_reader.read_exact(&mut vec).unwrap();
            assert_eq!(vec[0], b'h');
        }

        let mut string = String::new();
        org_reader.read_to_string(&mut string).unwrap();
        assert_eq!(string, " world");
    }
}
