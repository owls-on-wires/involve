//! Raw bytes to a live server (rung V.3): `involve serve`'s HTTP layer
//! (`tiny_http`'s request parser, the URL split and decoding, the headers
//! `respond` reads) over a loopback socket, on the root the `api` target
//! uses.  The server must answer or close, never panic or hang: a panic
//! on its threads aborts the process (libFuzzer's hook), and a connection
//! neither answered nor closed within 5 s fails the target.
#![no_main]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::OnceLock;
use std::time::Duration;

fn port() -> Option<u16> {
    static PORT: OnceLock<Option<u16>> = OnceLock::new();
    *PORT.get_or_init(|| {
        let roots = [involve_fuzz::app_root().to_path_buf()];
        let s = involve_viewer::server::Server::bind("127.0.0.1", 0, &roots, None).ok()?;
        let port = s.port;
        std::thread::spawn(move || s.run());
        Some(port)
    })
}

// the root is built and the server bound before the first input, outside
// libFuzzer's per-input timeout (rung AN.3, as the `api` target's)
libfuzzer_sys::fuzz_target!(init: { let _ = port(); }, |data: &[u8]| {
    let Some(port) = port() else {
        return;
    };
    let Ok(mut c) = TcpStream::connect(("127.0.0.1", port)) else {
        return;
    };
    let _ = c.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = c.set_write_timeout(Some(Duration::from_secs(5)));
    if c.write_all(data).is_err() {
        return;
    }
    let _ = c.shutdown(std::net::Shutdown::Write);
    let mut out = Vec::new();
    // an answer and a close within 5 s, or the server hung on these bytes
    // (`tiny_http`'s HTTP/2.0 deadlock was such a hang: vendor/README.md)
    if let Err(e) = c.read_to_end(&mut out) {
        assert!(
            !matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ),
            "no answer and no close in 5 s ({e}); {} bytes so far",
            out.len()
        );
    }
});
