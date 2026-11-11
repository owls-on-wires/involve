//! The web app compiled into the binary (build.rs copies the app's built
//! `dist/` into `OUT_DIR/app`), served at `/` as the Python server's
//! `StaticFiles(directory=app_dist, html=True)` serves it, with
//! `app.py`'s `_no_stale_app` cache headers: the page itself is never
//! cached (it names the hashed bundle, so a cached page would keep a
//! browser on an old build after a rebuild - seen 2026-11-08), and the
//! hashed assets are cached for good.

use include_dir::{Dir, include_dir};

static APP: Dir<'static> = include_dir!("$OUT_DIR/app");

/// Whether the binary carries the app (else `/` is the placeholder page).
pub fn built() -> bool {
    APP.get_file("index.html").is_some()
}

/// The page served at `/` when the app is not built (`app.py`'s placeholder).
pub const PLACEHOLDER: &str = "<!doctype html><meta charset=utf-8><title>Involve UI</title>\
<p>The web app is not built (ui/app/dist). The API is up: \
<a href='/api/runs'>/api/runs</a>, <a href='/api/docs'>/api/docs</a>.</p>";

/// A file of the app: (bytes, content type, cache header if any) for a
/// request path (`/` and a folder are their index.html).
pub fn get(path: &str) -> Option<(&'static [u8], &'static str, Option<&'static str>)> {
    let rel = path.trim_start_matches('/');
    if rel.split('/').any(|p| p == ".." || p == ".") || rel.contains('\\') || rel.contains('\0') {
        return None;
    }
    let rel = if rel.is_empty() || rel.ends_with('/') {
        format!("{rel}index.html")
    } else {
        rel.to_string()
    };
    let f = APP.get_file(&rel)?;
    let cache = if path == "/" || path.ends_with(".html") {
        Some("no-cache")
    } else if path.starts_with("/assets/") {
        Some("public, max-age=31536000, immutable")
    } else {
        None
    };
    Some((f.contents(), content_type(&rel), cache))
}

/// The content type Starlette's FileResponse gives a file (Python's
/// `mimetypes`, `; charset=utf-8` on text types).
pub fn content_type(name: &str) -> &'static str {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/vnd.microsoft.icon",
        "jpg" | "jpeg" => "image/jpeg",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// A strong validator for a file (its FNV-1a 64 hash): what Starlette's
/// `etag` is for, a browser revalidating the never-cached page.
pub fn etag(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("\"{h:016x}\"")
}
