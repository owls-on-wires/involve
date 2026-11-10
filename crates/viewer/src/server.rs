//! The HTTP layer: `tiny_http` on a loopback address, a few worker
//! threads taking requests from it (so a mesh being decimated does not
//! stall a chunk of frames, as uvicorn's thread pool does not), each
//! answered by [`crate::app::App::handle`].
//!
//! It binds a loopback interface only: there is no authentication, so the
//! server must not listen on a public interface (`ui/serve.py`'s rule).  A
//! HEAD request gets a GET's headers without the body (tiny_http drops the
//! body for HEAD).

use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;

use crate::app::App;

/// The default port (`serve.py`'s DEFAULT_PORT; `INVOLVE_UI_PORT`
/// overrides it there and here).
pub const DEFAULT_PORT: u16 = 8790;
/// Worker threads.
pub const WORKERS: usize = 8;

/// Whether `host` is a loopback name or address (`serve.loopback`).
pub fn loopback(host: &str) -> bool {
    if host == "localhost" {
        return true;
    }
    host.parse::<IpAddr>().map(|a| a.is_loopback()).unwrap_or(false)
}

/// A running server.
pub struct Server {
    http: Arc<tiny_http::Server>,
    /// The state the requests are answered from.
    pub app: Arc<App>,
    /// The port bound (useful when 0 asked for a free one).
    pub port: u16,
}

impl Server {
    /// Binds `host:port` (loopback only) and builds the state over `roots`.
    pub fn bind(host: &str, port: u16, roots: &[PathBuf], cache: Option<PathBuf>) -> Result<Server, String> {
        if !loopback(host) {
            return Err(format!("--host {host}: the server has no authentication and binds loopback only"));
        }
        let http = tiny_http::Server::http((host, port)).map_err(|e| format!("{host}:{port}: {e}"))?;
        let port = http.server_addr().to_ip().map(|a| a.port()).unwrap_or(port);
        let app = Arc::new(App::new(roots, cache));
        Ok(Server { http: Arc::new(http), app, port })
    }

    /// Serves until the process ends (or [`Server::stop`]).
    pub fn run(&self) {
        let handles: Vec<_> = (0..WORKERS)
            .map(|_| {
                let http = self.http.clone();
                let app = self.app.clone();
                std::thread::spawn(move || {
                    while let Ok(rq) = http.recv() {
                        respond(&app, rq);
                    }
                })
            })
            .collect();
        for h in handles {
            let _ = h.join();
        }
    }

    /// Stops the workers (their `recv` returns an error).
    pub fn stop(&self) {
        self.http.unblock();
    }
}

fn respond(app: &App, rq: tiny_http::Request) {
    let url = rq.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let path = crate::app::unquote(path, false);
    let method = rq.method().as_str().to_string();
    let reply = app.handle(&method, &path, query);
    let mut resp = tiny_http::Response::from_data(reply.body.to_vec()).with_status_code(reply.status);
    let mut add = |k: &str, v: &str| {
        if let Ok(h) = tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()) {
            resp.add_header(h);
        }
    };
    add("content-type", &reply.content_type);
    for (k, v) in &reply.headers {
        add(k, v);
    }
    let _ = rq.respond(resp);
}
