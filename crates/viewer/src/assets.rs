//! The web app compiled into the binary (build.rs copies the app's built
//! `dist/` into `OUT_DIR/app`), served at `/` as a static folder whose
//! folders answer with their `index.html`, the way the first engine's server
//! served it, with the same cache headers: the page itself is never
//! cached (it names the hashed bundle, so a cached page would keep a
//! browser on an old build after a rebuild - seen 2026-11-08), and the
//! hashed assets are cached for good.

use include_dir::{Dir, include_dir};

static APP: Dir<'static> = include_dir!("$OUT_DIR/app");

/// Whether the binary carries the app (else `/` is the placeholder page).
#[must_use]
pub fn built() -> bool {
    APP.get_file("index.html").is_some()
}

/// The page served at `/` when the app is not built (as the first engine's server had it).
pub const PLACEHOLDER: &str = "<!doctype html><meta charset=utf-8><title>Involve UI</title>\
<p>The web app is not built (ui/app/dist). The API is up: \
<a href='/api/runs'>/api/runs</a>, <a href='/api/docs'>/api/docs</a>.</p>";

/// A file of the app: (bytes, content type, cache header if any) for a
/// request path (`/` and a folder are their index.html).
#[must_use]
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the extensions are the formats' own, matched in lower case as the app's build writes them"
)]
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

/// The content type a file is served with, by its extension (the types the
/// frozen responses carry, `; charset=utf-8` on text types).
#[must_use]
pub fn content_type(name: &str) -> &'static str {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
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

/// A strong validator for a file (its FNV-1a 64 hash): an `ETag`, for a
/// browser revalidating the never-cached page.
#[must_use]
pub fn etag(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("\"{h:016x}\"")
}
