//! The viewer's bounds (GOAL.md rung V.5), in one place: what a request may
//! be, how long reading it, answering it and writing the answer may take,
//! how many decimations run at once, how much a run's frames and text files
//! may hold in memory, and how long a shutdown waits for the requests in
//! flight.  `/api/status` reports them (`ui/PROTOCOL.md`).
//!
//! **Requests.**  A request line of at most [`REQUEST_LINE_MAX`] bytes (414
//! past it), header lines of at most [`HEADER_LINE_MAX`], at most
//! [`HEADERS_MAX`] of them and [`HEAD_MAX`] bytes in all (431); a URL of
//! at most [`URL_MAX`] bytes (414), at most [`QUERY_PARAMS_MAX`] query
//! parameters, each value at most [`QUERY_VALUE_MAX`] bytes and a run id
//! at most [`RUN_ID_MAX`] (400).  A request's body is never read (the
//! server answers GET and HEAD): one of at most [`DRAIN_MAX`] bytes is
//! drained after the answer so the connection can go on, a larger one
//! closes the connection.
//!
//! **Time.**  A connection may wait [`IDLE`] for its next request (then
//! closed, unanswered); a request's head must arrive within [`HEAD_TIME`]
//! of its first byte (408); an answer must be produced within
//! [`RESPONSE_TIME`] (503 with `Retry-After`: what was loaded stays loaded,
//! so the request asked again continues) - except a decimation, which has
//! its own bounds ([`crate::meshes::Decimation`]); the answer must be
//! written within [`WRITE_TIME`] and a body drained within [`DRAIN_TIME`]
//! (the connection closed past either).
//!
//! **Memory.**  The answers held at once are one per worker: a frame chunk
//! at most [`crate::app::MAX_CHUNK_BYTES`] (16 MiB) and its header; a mesh
//! level the cache's own bytes, shared, never copied (24 bytes a face, at
//! most [`involve_scene::stl::MAX_FACES`] faces); the JSON answers are
//! bounded by the run's scene and its frames' time axis.  The mesh cache
//! holds at most [`crate::meshes::MEMORY_CACHE_BYTES`]; a decimation about
//! [`crate::meshes::BYTES_PER_FACE`] bytes a face, the running ones at most
//! [`crate::meshes::Decimation::faces`] faces together (one larger mesh
//! alone).  A run's frames, held for display as float32, may take at most
//! [`VIEW_FIELDS_MAX`] (a larger run is refused, 422, naming its numbers),
//! at most [`crate::app::VIEWS_KEPT`] runs held; a container's trajectory
//! member at most [`CONTAINER_TRAJECTORY_MAX`] bytes; `summary.md` and
//! `events.csv` at most [`TEXT_FILE_MAX`]; an STL at most [`STL_BYTES_MAX`].
//!
//! **Connections and workers.**  At most [`CONNECTIONS_MAX`] connections
//! (503 past it), each with one request in flight; [`crate::server::WORKERS`]
//! worker threads plus one for each decimation slot and each place in its
//! queue, so a burst of mesh requests waiting for decimations never holds
//! every worker.

use std::time::Duration;

use crate::meshes::Decimation;

/// The longest request line (`tiny_http` answers 414 past it).
pub const REQUEST_LINE_MAX: usize = 16 << 10;
/// The longest header line (431 past it): a browser's cookies for a
/// loopback host it shares with other servers can run to kilobytes.
pub const HEADER_LINE_MAX: usize = 16 << 10;
/// The most header lines (431 past it).
pub const HEADERS_MAX: usize = 100;
/// The most bytes of a request's line and headers together (431 past it).
pub const HEAD_MAX: usize = 64 << 10;
/// The longest URL the app is asked (414 with a detail past it): the
/// app's longest is a mesh's, a run id and a body name.
pub const URL_MAX: usize = 8 << 10;
/// The most query parameters (400 past it): the API's most is four.
pub const QUERY_PARAMS_MAX: usize = 16;
/// The longest query value, decoded (400 past it).
pub const QUERY_VALUE_MAX: usize = 4 << 10;
/// The longest run id (400 past it): a root's index and a path under it.
pub const RUN_ID_MAX: usize = 2 << 10;
/// The largest unread body drained so the connection goes on.
pub const DRAIN_MAX: usize = 1 << 20;

/// How long a connection may wait for its next request (keep-alive).
pub const IDLE: Duration = Duration::from_secs(30);
/// How long a request's line and headers may take from their first byte.
pub const HEAD_TIME: Duration = Duration::from_secs(10);
/// How long an answer may take to produce, a decimation excepted.
pub const RESPONSE_TIME: Duration = Duration::from_secs(30);
/// How long an answer may take to write: 16 MiB at 0.3 MB/s.
pub const WRITE_TIME: Duration = Duration::from_secs(60);
/// How long an unread body may take to drain.
pub const DRAIN_TIME: Duration = Duration::from_secs(5);
/// How long a shutdown waits for the requests in flight.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);

/// The most connections open at once (503 past it).  Each holds a thread
/// and two descriptors; a browser opens six to a host.
pub const CONNECTIONS_MAX: usize = 256;

/// The most a run's display fields (positions, orientations, angles, the
/// cords' points, tensions and contact states, float32) may take: about 2.3
/// million frames of the L5 cycle (233 bytes a frame).
pub const VIEW_FIELDS_MAX: u64 = 512 << 20;
/// The largest trajectory member of a container the viewer reads into
/// memory (a container run's trajectory is held as its bytes).
pub const CONTAINER_TRAJECTORY_MAX: u64 = 1 << 30;
/// The largest `summary.md` or `events.csv` the viewer reads.
pub const TEXT_FILE_MAX: u64 = 64 << 20;
/// The largest STL (a file, or a container's member as its directory
/// declares it) the viewer reads into memory to serve a mesh: a binary STL
/// of [`involve_scene::stl::MAX_FACES`] faces is 500 MB; an ASCII one of a
/// few million.  Checked before the read, so a member that would inflate
/// to gigabytes (a deflate bomb) is never read.
pub const STL_BYTES_MAX: u64 = 1 << 30;

/// The server's bounds: the defaults above, which a test may shorten.
#[derive(Clone, Debug)]
pub struct Config {
    /// The decimations' bounds (`--decimate-jobs` sets `jobs`).
    pub decimation: Decimation,
    /// [`RESPONSE_TIME`].
    pub response: Duration,
    /// The HTTP layer's bounds (`tiny_http::Limits`).
    pub http: tiny_http::Limits,
    /// [`SHUTDOWN_GRACE`].
    pub shutdown_grace: Duration,
    /// The commit the program was built from, as `involve version` prints
    /// it (the CLI's build script reads it; this crate has none): named in
    /// `/api/status` beside the version, for the app's title (rung N.7).
    /// "unknown" where nothing set it (a test's server).
    pub commit: String,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            decimation: Decimation::default(),
            response: RESPONSE_TIME,
            http: http_limits(),
            shutdown_grace: SHUTDOWN_GRACE,
            commit: "unknown".to_string(),
        }
    }
}

/// The HTTP layer's bounds, Involve's values.
#[must_use]
pub fn http_limits() -> tiny_http::Limits {
    tiny_http::Limits {
        idle: IDLE,
        head: HEAD_TIME,
        drain: DRAIN_TIME,
        write: WRITE_TIME,
        request_line: REQUEST_LINE_MAX,
        header_line: HEADER_LINE_MAX,
        head_bytes: HEAD_MAX,
        headers: HEADERS_MAX,
        drain_bytes: DRAIN_MAX,
        connections: CONNECTIONS_MAX,
    }
}
