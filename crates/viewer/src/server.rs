//! The HTTP layer: `tiny_http` on a loopback address, worker threads
//! taking requests from it (so a mesh being decimated does not stall a
//! chunk of frames, as uvicorn's thread pool does not), each answered by
//! [`crate::app::App::answer`].
//!
//! It binds a loopback interface only: there is no authentication, so the
//! server must not listen on a public interface (`ui/serve.py`'s rule).  A
//! HEAD request gets a GET's headers without the body (`tiny_http` drops the
//! body for HEAD).
//!
//! Rung V.5 bounds it ([`crate::config`]): the HTTP layer's limits on a
//! request's head, a connection's time and the connections open (the
//! vendored `tiny_http`'s patches, `vendor/README.md`); an answer's body
//! written from the bytes the app holds (a cached mesh level is shared,
//! not copied); [`WORKERS`] workers plus one for each decimation slot and
//! each place in the decimation queue, so requests waiting for
//! decimations never hold every worker; and a graceful shutdown
//! ([`Server::shutdown`]): the listening socket closed, a request that
//! arrives on an open connection answered 503, the requests received
//! answered, up to [`crate::config::Config::shutdown_grace`].

use std::cell::Cell;
use std::io::Read;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::app::App;
use crate::config::Config;

/// The default port (`serve.py`'s `DEFAULT_PORT`; `INVOLVE_UI_PORT`
/// overrides it there and here).
pub const DEFAULT_PORT: u16 = 8790;
/// Worker threads for the answers that are not decimations; the server
/// adds one for each decimation slot and each place in its queue.
pub const WORKERS: usize = 8;

thread_local! {
    /// Whether this thread is answering a request (inside [`respond`]'s
    /// `catch_unwind`): the command line's panic hook then reports the bug
    /// and lets the request answer 500, instead of ending the process.
    static IN_HANDLER: Cell<bool> = const { Cell::new(false) };
}

/// Whether the calling thread is answering a request, where a panic is
/// caught and answered with a 500 (the panic hook asks, rung V.2, 1.0.0).
#[must_use]
pub fn in_handler() -> bool {
    // `try_with`: the panic hook calls this, and a hook that panicked
    // itself would abort the process with no report (a thread-local being
    // torn down is not one answering a request)
    IN_HANDLER.try_with(Cell::get).unwrap_or(false)
}

/// The request that panics on purpose, for the test of the boundary
/// below; answered only by a server started with `INVOLVE_TEST_PANIC` set.
pub const PANIC_PATH: &str = "/api/__panic_for_test";

/// The request that takes `ms` milliseconds on purpose (`?ms=N`, at most a
/// minute), for the tests of the graceful shutdown (rung V.5); answered
/// only by a server started with `INVOLVE_TEST_SLEEP` set, which says
/// `involve: test sleep N ms` on stderr when it starts.
pub const SLEEP_PATH: &str = "/api/__sleep_for_test";

/// Whether `host` is a loopback name or address (`serve.loopback`).
#[must_use]
pub fn loopback(host: &str) -> bool {
    if host == "localhost" {
        return true;
    }
    host.parse::<IpAddr>()
        .map(|a| a.is_loopback())
        .unwrap_or(false)
}

/// A running server.
pub struct Server {
    http: Arc<tiny_http::Server>,
    /// The state the requests are answered from.
    pub app: Arc<App>,
    /// The port bound (useful when 0 asked for a free one).
    pub port: u16,
    /// Whether [`PANIC_PATH`] panics (`INVOLVE_TEST_PANIC` set at bind).
    test_panic: bool,
    /// Whether [`SLEEP_PATH`] sleeps (`INVOLVE_TEST_SLEEP` set at bind).
    test_sleep: bool,
    /// Set by [`Server::shutdown`].
    closing: Arc<AtomicBool>,
    /// The worker threads ([`WORKERS`] and the decimations' share).
    workers: usize,
}

/// How a server's [`Server::run`] ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stopped {
    /// Requests still being answered when the grace ran out (their
    /// connections end with the process).
    pub abandoned: usize,
}

/// A handle that shuts a server down from another thread (a signal
/// handler's): [`Server::shutdown`]'s work, without the server itself.
#[derive(Clone)]
pub struct ShutdownHandle {
    http: Arc<tiny_http::Server>,
    closing: Arc<AtomicBool>,
}

impl ShutdownHandle {
    /// Starts the graceful shutdown ([`Server::shutdown`]).
    pub fn shutdown(&self) {
        self.closing.store(true, Ordering::SeqCst);
        self.http.stop_accepting();
    }
}

impl Server {
    /// Binds `host:port` (loopback only) and builds the state over `roots`.
    ///
    /// # Errors
    ///
    /// The host is not loopback, or the address cannot be bound.
    pub fn bind(
        host: &str,
        port: u16,
        roots: &[PathBuf],
        cache: Option<PathBuf>,
    ) -> Result<Server, String> {
        Server::bind_with(host, port, roots, cache, Config::default())
    }

    /// [`Server::bind`] with its bounds given ([`Config`]).
    ///
    /// # Errors
    ///
    /// The host is not loopback, or the address cannot be bound.
    pub fn bind_with(
        host: &str,
        port: u16,
        roots: &[PathBuf],
        cache: Option<PathBuf>,
        config: Config,
    ) -> Result<Server, String> {
        if !loopback(host) {
            return Err(format!(
                "--host {host}: the server has no authentication and binds loopback only"
            ));
        }
        let http = tiny_http::Server::http_with((host, port), config.http.clone())
            .map_err(|e| format!("{host}:{port}: {e}"))?;
        let port = http.server_addr().to_ip().map_or(port, |a| a.port());
        let workers = WORKERS + config.decimation.jobs.max(1) + config.decimation.queue;
        let app = Arc::new(App::with_config(roots, cache, config));
        Ok(Server {
            http: Arc::new(http),
            app,
            port,
            test_panic: std::env::var_os("INVOLVE_TEST_PANIC").is_some(),
            test_sleep: std::env::var_os("INVOLVE_TEST_SLEEP").is_some(),
            closing: Arc::new(AtomicBool::new(false)),
            workers,
        })
    }

    /// The worker threads [`Server::run`] starts.
    #[must_use]
    pub fn workers(&self) -> usize {
        self.workers
    }

    /// A handle for [`Server::shutdown`] from another thread.
    #[must_use]
    pub fn shutdown_handle(&self) -> ShutdownHandle {
        ShutdownHandle {
            http: self.http.clone(),
            closing: self.closing.clone(),
        }
    }

    /// Starts the graceful shutdown: no new connection (the listening
    /// socket closes), a request that arrives on an open one answered 503
    /// and its connection closed; [`Server::run`] returns once the requests
    /// received are answered, or when the grace runs out.
    pub fn shutdown(&self) {
        self.shutdown_handle().shutdown();
    }

    /// Serves until [`Server::shutdown`] (or the process ends), then
    /// answers the requests received, for at most the grace.
    #[must_use]
    pub fn run(&self) -> Stopped {
        let busy = Arc::new(AtomicUsize::new(0));
        let exited = Arc::new(AtomicUsize::new(0));
        let handles: Vec<_> = (0..self.workers)
            .map(|_| {
                let http = self.http.clone();
                let app = self.app.clone();
                let (test_panic, test_sleep) = (self.test_panic, self.test_sleep);
                let (closing, busy, exited) = (self.closing.clone(), busy.clone(), exited.clone());
                std::thread::spawn(move || {
                    loop {
                        match http.recv_timeout(Duration::from_millis(100)) {
                            Ok(Some(rq)) => {
                                busy.fetch_add(1, Ordering::SeqCst);
                                respond(&app, rq, test_panic, test_sleep);
                                busy.fetch_sub(1, Ordering::SeqCst);
                            }
                            // nothing received for a while: once closing,
                            // every request received has been taken
                            Ok(None) | Err(_) => {
                                if closing.load(Ordering::SeqCst) {
                                    break;
                                }
                            }
                        }
                    }
                    exited.fetch_add(1, Ordering::SeqCst);
                })
            })
            .collect();
        while !self.closing.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
        }
        let grace = Instant::now() + self.app.config().shutdown_grace;
        while exited.load(Ordering::SeqCst) < handles.len() && Instant::now() < grace {
            std::thread::sleep(Duration::from_millis(20));
        }
        if exited.load(Ordering::SeqCst) == handles.len() {
            for h in handles {
                let _ = h.join();
            }
        }
        Stopped {
            abandoned: busy.load(Ordering::SeqCst),
        }
    }

    /// [`Server::shutdown`] (the name before rung V.5).
    pub fn stop(&self) {
        self.shutdown();
    }
}

/// An answer's body as the response's reader: the app's bytes, shared (a
/// cached mesh level is the cache's own buffer), never copied (rung V.5).
struct Body(Arc<Vec<u8>>, usize);

impl Read for Body {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let rest = self.0.get(self.1..).unwrap_or_default();
        let n = rest.len().min(buf.len());
        buf[..n].copy_from_slice(&rest[..n]);
        self.1 += n;
        Ok(n)
    }
}

/// Answers one request.  A panic in the answer is a bug (no input is meant
/// to reach one: rung V.2, 1.0.0), and it is caught here, one of
/// Involve's two `catch_unwind`s (the other the GPU probe's, around a
/// driver; the ruling during rung V.2, 1.0.0): the guide's rule is to let a panic end the
/// process, and this boundary is the exception it allows, defense in depth
/// for a long-running server, so one bad request answers 500 (the hook
/// having printed the report on stderr) and the others go on.  The state
/// a panic may leave half-changed is behind mutexes, which
/// [`crate::sync::lock_or_reset`] resets when poisoned.
fn respond(app: &App, rq: tiny_http::Request, test_panic: bool, test_sleep: bool) {
    let url = rq.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let path = crate::app::unquote(path, false);
    let method = rq.method().as_str().to_string();
    IN_HANDLER.with(|h| h.set(true));
    let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if test_panic && path == PANIC_PATH {
            panic_for_test();
        }
        if test_sleep && path == SLEEP_PATH {
            return sleep_for_test(query);
        }
        app.answer(&method, &path, query)
    }));
    IN_HANDLER.with(|h| h.set(false));
    let mut reply = answer.unwrap_or_else(|_| bug_reply(&method, &path));
    if let Some(inm) = rq.headers().iter().find(|h| h.field.equiv("if-none-match")) {
        reply = not_modified(reply, inm.value.as_str());
    }
    let len = reply.body.len();
    let mut resp = tiny_http::Response::new(
        tiny_http::StatusCode(reply.status),
        Vec::new(),
        Body(reply.body.clone(), 0),
        Some(len),
        None,
    );
    let mut add = |k: &str, v: &str| {
        if let Ok(h) = tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()) {
            resp.add_header(h);
        }
    };
    if !reply.content_type.is_empty() {
        // a 304 carries no body, so no type
        add("content-type", &reply.content_type);
    }
    for (k, v) in &reply.headers {
        add(k, v);
    }
    let _ = rq.respond(resp);
}

/// The deliberate panic behind [`PANIC_PATH`].
#[expect(
    clippy::panic,
    reason = "the test of the request boundary: a panic on purpose, served only with INVOLVE_TEST_PANIC set"
)]
fn panic_for_test() {
    panic!("a deliberate panic for the test of the request boundary ({PANIC_PATH})");
}

/// The answer of [`SLEEP_PATH`]: `?ms=N` milliseconds (a minute at most)
/// slept, announced on stderr first.
fn sleep_for_test(query: &str) -> crate::app::Reply {
    let ms = crate::app::parse_query(query)
        .iter()
        .find(|(k, _)| k == "ms")
        .and_then(|(_, v)| v.parse::<u64>().ok())
        .unwrap_or(0)
        .min(60_000);
    eprintln!("involve: test sleep {ms} ms");
    std::thread::sleep(Duration::from_millis(ms));
    crate::app::Reply {
        status: 200,
        content_type: "application/json".into(),
        headers: Vec::new(),
        body: Arc::new(format!("{{\"slept_ms\": {ms}}}").into_bytes()),
    }
}

/// The 500 a request that panicked gets: it names the request and says
/// the server's stderr has the report.
fn bug_reply(method: &str, path: &str) -> crate::app::Reply {
    let text = format!(
        "{{\"detail\": \"a bug in Involve answering {method} {}: the server's stderr has the report\"}}",
        path.replace(['"', '\\'], "")
    );
    crate::app::Reply {
        status: 500,
        content_type: "application/json".into(),
        headers: Vec::new(),
        body: std::sync::Arc::new(text.into_bytes()),
    }
}

/// Revalidation of the app's files, as Starlette's `StaticFiles` answers it
/// (`is_not_modified` / `NotModifiedResponse`): a 200 that carries an `ETag`
/// the request's `If-None-Match` names (a comma list, each tag stripped of
/// spaces, `W/` and quotes' surroundings as Starlette's `strip(" W/")`
/// does) becomes a 304 with no body, keeping only the headers Starlette
/// keeps (`etag`, `cache-control`; the others it keeps are never set here).
/// `/` is `no-cache` (`app.py`'s `_no_stale_app`): the browser revalidates
/// it on every load, and this answers that cheaply when nothing changed.
#[must_use]
pub fn not_modified(reply: crate::app::Reply, if_none_match: &str) -> crate::app::Reply {
    if reply.status != 200 {
        return reply;
    }
    let Some(etag) = reply
        .headers
        .iter()
        .find(|(k, _)| k == "etag")
        .map(|(_, v)| v.clone())
    else {
        return reply;
    };
    let hit = if_none_match.trim() == "*"
        || if_none_match.split(',').any(|t| {
            let t = t.trim();
            t.strip_prefix("W/").unwrap_or(t) == etag
        });
    if !hit {
        return reply;
    }
    let headers = reply
        .headers
        .into_iter()
        .filter(|(k, _)| k == "etag" || k == "cache-control")
        .collect();
    crate::app::Reply {
        status: 304,
        content_type: String::new(),
        headers,
        body: std::sync::Arc::new(Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_none_match_gives_304_as_starlette() {
        let reply = |headers: Vec<(&str, &str)>| crate::app::Reply {
            status: 200,
            content_type: "text/html".into(),
            headers: headers
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            body: std::sync::Arc::new(b"x".to_vec()),
        };
        let r = || reply(vec![("etag", "\"abc\""), ("cache-control", "no-cache")]);
        let nm = not_modified(r(), "\"zz\", W/\"abc\"");
        assert_eq!(nm.status, 304);
        assert!(nm.body.is_empty());
        assert_eq!(nm.headers.len(), 2);
        assert_eq!(not_modified(r(), "\"zz\"").status, 200);
        assert_eq!(not_modified(r(), " * ").status, 304);
        assert_eq!(not_modified(reply(vec![]), "\"abc\"").status, 200);
    }
}
