//! Every `/api` endpoint through `App::handle` (rung V.3), over a root of
//! the smoke subset's T1 runs and two containers: a method, a path and a
//! query built from the run ids, the parameters' names and arbitrary
//! values (numbers past i64, negative, text), or arbitrary raw text.  A
//! reply is never a panic and never a 5xx.  Since rung E.3 (1.6.0) the root
//! also holds the spring ladder's scenes alone, and `springs` is among the
//! parameters (`/api/nodes?springs=1`: each spring's rest length is the
//! solver's lay).  Since rung F.4 (1.7.0) `looks` is among them too
//! (`/api/run` and `/api/nodes`: the scene's colours and a spring's sizes),
//! and the root holds the smoke spring run, whose `tendon.npz` answers
//! `/api/turns?springs=1`.  Since rung J.5 (1.9.0) `twists` is among them
//! (`/api/nodes?twists=1`: each twisted segment's rest length is the
//! solver's lay; `/api/turns?twists=1`: its angle and length), over the
//! ladder's twist scenes alone and its packed `twist_statics` run.
#![no_main]

use std::fmt::Write;

use arbitrary::Arbitrary;

/// A query parameter's value.
#[derive(Arbitrary, Debug)]
enum Val {
    /// A run id the listing gave (modulo their count).
    Run(u8),
    /// A body's name, or not.
    Body(u8),
    /// An integer, as text.
    Int(i64),
    /// A large or odd number, as text.
    Odd(u8),
    /// Any text.
    Raw(String),
}

#[derive(Arbitrary, Debug)]
struct Request {
    method: u8,
    path: u8,
    raw_path: String,
    params: Vec<(u8, Val)>,
    raw_query: Option<String>,
}

const PATHS: &[&str] = &[
    "/api/runs",
    "/api/run",
    "/api/frames",
    "/api/mesh",
    "/api/events",
    "/api/summary",
    "/api/nodes",
    "/api/turns",
    "/",
    "/index.html",
];
const KEYS: &[&str] = &[
    "run", "start", "count", "body", "faces", "bends", "joints", "rates", "cords", "chain",
    "springs", "looks", "twists", "x",
];
const ODD: &[&str] = &[
    "99999999999999999999",
    "-99999999999999999999",
    "18446744073709551616",
    "9223372036854775807",
    "-9223372036854775808",
    "1e12",
    "1.5",
    "0",
    "-1",
    "+3",
    " 4",
    "0x10",
    "",
    "nan",
    "inf",
];
const BODIES: &[&str] = &["A", "B", "Top", "Wall", "Drum", "", "../A"];

fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            o.push(char::from(b));
        } else {
            let _ = write!(o, "%{b:02X}");
        }
    }
    o
}

libfuzzer_sys::fuzz_target!(|r: Request| {
    let (app, ids) = involve_fuzz::app();
    let method = ["GET", "HEAD", "POST", "get"][usize::from(r.method) % 4];
    let path = if usize::from(r.path) < PATHS.len() * 4 {
        PATHS[usize::from(r.path) % PATHS.len()].to_string()
    } else {
        r.raw_path.clone()
    };
    let query = r.raw_query.clone().unwrap_or_else(|| {
        r.params
            .iter()
            .take(6)
            .map(|(k, v)| {
                let k = KEYS[usize::from(*k) % KEYS.len()];
                let v = match v {
                    Val::Run(i) if !ids.is_empty() => ids[usize::from(*i) % ids.len()].clone(),
                    Val::Run(i) => format!("{i}"),
                    Val::Body(i) => BODIES[usize::from(*i) % BODIES.len()].to_string(),
                    Val::Int(i) => i.to_string(),
                    Val::Odd(i) => ODD[usize::from(*i) % ODD.len()].to_string(),
                    Val::Raw(s) => s.clone(),
                };
                format!("{k}={}", enc(&v))
            })
            .collect::<Vec<_>>()
            .join("&")
    });
    let reply = app.handle(method, &path, &query);
    assert!(
        reply.status < 500,
        "{method} {path}?{query}: {} {}",
        reply.status,
        String::from_utf8_lossy(&reply.body)
    );
});
