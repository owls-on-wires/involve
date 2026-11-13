//! An address the server does not have (rung M.3; walk 6: `/nosuchpage`
//! answered the API's raw JSON).  Under `/api` the answer is the API's,
//! `{"detail":"Not Found"}`, as before; anywhere else it is a page a
//! person can read, with the address escaped into it and a link back to
//! the viewer.  No run is needed: the app is made over an empty root.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use involve_viewer::app::App;

fn app() -> App {
    let d = std::env::temp_dir().join(format!("involve-viewer-notfound-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    App::new(&[d], None)
}

#[test]
fn a_page_the_server_does_not_have_is_a_page_with_the_way_back() {
    let a = app();
    let r = a.handle("GET", "/nosuchpage", "");
    assert_eq!(r.status, 404);
    assert_eq!(r.content_type, "text/html; charset=utf-8");
    let body = String::from_utf8(r.body.to_vec()).unwrap();
    assert!(body.starts_with("<!doctype html>"), "{body}");
    assert!(body.contains("<code>/nosuchpage</code>"), "{body}");
    assert!(
        body.contains(r#"<a id="home" href="/">Open the viewer</a>"#),
        "{body}"
    );
    assert!(
        r.headers
            .iter()
            .any(|(k, v)| k == "cache-control" && v == "no-cache")
    );
    // the asker's text is escaped, never markup
    let r = a.handle("GET", "/<script>alert(\"x\")</script>&'", "");
    let body = String::from_utf8(r.body.to_vec()).unwrap();
    assert!(!body.contains("<script>"), "{body}");
    assert!(
        body.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;&amp;&#39;"),
        "{body}"
    );
    // a HEAD is answered as a GET (the body is the server's to drop)
    assert_eq!(a.handle("HEAD", "/deep/no/such.html", "").status, 404);
}

#[test]
fn an_address_under_the_api_keeps_the_apis_answer() {
    let a = app();
    for p in ["/api/nosuch", "/api", "/api/runs/extra"] {
        let r = a.handle("GET", p, "");
        assert_eq!(r.status, 404, "{p}");
        assert_eq!(r.content_type, "application/json", "{p}");
        assert_eq!(r.body.as_slice(), br#"{"detail":"Not Found"}"#, "{p}");
    }
}
