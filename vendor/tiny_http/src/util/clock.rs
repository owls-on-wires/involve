//! Involve's patch (GOAL.md rung V.5, vendor/README.md): a deadline on a
//! connection's socket calls.
//!
//! Upstream, a socket read or write blocked for as long as the peer kept
//! it waiting: a client that opened a connection and sent nothing, sent a
//! request head a byte at a time, declared a body and never sent it, or
//! never read its answer held the thread serving it for ever (the
//! verifier's V.3 probe: ten such connections stalled every worker).
//!
//! Each half of a connection (the read half, the write half) has a
//! [`Clock`].  Whoever starts a phase of the connection's life arms it:
//! the connection's thread before it waits for a request (the keep-alive
//! limit) and again at a request's first byte (the head's), the request
//! before it writes its answer (the write limit) and before it drains a
//! body it did not read (the drain limit).  Every socket call of that half
//! is then given only the time left (`SO_RCVTIMEO` / `SO_SNDTIMEO`, set
//! before each call), and a call past the deadline fails with
//! `ErrorKind::TimedOut` without touching the socket.  A clock that is
//! closed fails every later call: the connection cannot be resumed (a body
//! left half-read, a response left half-written).

use std::io;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The deadline of one half of a connection.
#[derive(Debug, Default)]
pub struct Clock {
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    deadline: Option<Instant>,
    closed: bool,
}

impl Clock {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        // a plain value (an instant and a flag): a panic elsewhere cannot
        // leave it half-changed, so a poisoned lock is used as it is
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The calls from now on must end within `limit`.
    pub fn arm(&self, limit: Duration) {
        let mut s = self.state();
        // a limit too large for an instant is no limit
        s.deadline = Instant::now().checked_add(limit);
    }

    /// Every later call fails: the connection is not to be read or written
    /// again.
    pub fn close(&self) {
        self.state().closed = true;
    }

    /// Whether [`Clock::close`] was called.
    pub fn is_closed(&self) -> bool {
        self.state().closed
    }

    /// The time the next call may take: `None` when there is no deadline;
    /// `TimedOut` past it, `ConnectionAborted` once closed.
    pub fn left(&self) -> io::Result<Option<Duration>> {
        let s = self.state();
        if s.closed {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "the connection was closed by its time or size bound",
            ));
        }
        match s.deadline {
            None => Ok(None),
            Some(d) => {
                let now = Instant::now();
                if now >= d {
                    Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "the connection's time bound passed",
                    ))
                } else {
                    // never zero: a zero timeout means "none" to the socket
                    Ok(Some((d - now).max(Duration::from_millis(1))))
                }
            }
        }
    }
}
