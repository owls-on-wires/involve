//! The GPU probe `involve version` reports.
//!
//! Phase R needs no GPU: the tendon mode's systems have a few dozen
//! unknowns and the CPU wins (phase R's plan, 0.2.0, "GPU in phase R").  `wgpu` is
//! wired in now only as far as this probe, so that the fallback path - no
//! GPU, no driver, no Vulkan loader, a static binary that cannot load one -
//! is exercised from the first rung, before R.P (particles) and phase C
//! (contact) depend on a device.
//!
//! The probe never fails the command.  Whatever goes wrong - no adapter,
//! no loader library, a driver that panics or hangs - it reports "none,
//! CPU" with the reason, after at most [`PROBE_TIMEOUT`].
//!
//! A driver's panic is caught by the probe thread's `catch_unwind`, the
//! second of Involve's two boundaries (1.0.0's record, "Ruling during V.2: the
//! GPU probe's `catch_unwind` stays"): a wall around code Involve does not
//! own, as the viewer's request boundary is around a request.  The panic
//! hook, which ends the process with 70 on any other thread, asks
//! [`in_probe`] and lets the panic unwind to it.  Tested end to end with
//! `INVOLVE_TEST_GPU_PANIC` set, which makes the probe panic on purpose.

//!
//! The probe is the `gpu` feature (on by default).  The static Linux
//! release binaries are built without it (rung R.8): a statically linked
//! executable cannot load the Vulkan loader safely (musl's cannot `dlopen`
//! at all; glibc's can, but the loader brings the system's shared libc
//! into a process that already holds a static one), so there `involve
//! version` prints `gpu: none (static build, no probe)` ([`NO_PROBE`],
//! rung V.8's wording) and wgpu is not linked.  The
//! dynamically linked build (`cargo build --release`) keeps it; R.P, which
//! needs the GPU, builds on that.

#[cfg(feature = "gpu")]
use std::future::Future;
#[cfg(feature = "gpu")]
use std::pin::pin;
#[cfg(feature = "gpu")]
use std::sync::Arc;
#[cfg(feature = "gpu")]
use std::sync::mpsc;
#[cfg(feature = "gpu")]
use std::task::{Context, Poll, Wake, Waker};
#[cfg(feature = "gpu")]
use std::thread::{self, Thread};
use std::time::Duration;

/// How long the probe waits for the driver before it reports none.  A
/// healthy Vulkan, Metal or DX12 stack answers in well under a second; a
/// broken one (an ICD stuck on a device it cannot open) is the case this
/// bounds, so `involve version` always returns.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(feature = "gpu")]
thread_local! {
    /// Whether this thread is the probe's (inside its `catch_unwind`).
    static IN_PROBE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the calling thread is the GPU probe's, where a panic is caught
/// and reported as "none" (the panic hook asks; rung V.2, 1.0.0).
#[must_use]
pub fn in_probe() -> bool {
    // `try_with`: the panic hook calls this, and a hook that panicked
    // itself would abort with no report
    #[cfg(feature = "gpu")]
    {
        IN_PROBE.try_with(std::cell::Cell::get).unwrap_or(false)
    }
    #[cfg(not(feature = "gpu"))]
    {
        false
    }
}

/// What the probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    /// The adapter wgpu would choose for compute (high performance first).
    Adapter {
        /// The adapter's name as the driver reports it.
        name: String,
        /// The graphics API it is reached through (Vulkan, Metal, Dx12).
        backend: String,
        /// Discrete, integrated, virtual or a CPU rasteriser.
        device_type: String,
        /// The driver's name and version, when the backend reports them.
        driver: String,
    },
    /// No usable adapter: Involve runs on the CPU.
    None {
        /// Why: no adapter on the enabled backends, or the probe failed.
        reason: String,
    },
    /// A build without the probe (the `gpu` feature off: the static Linux
    /// release binaries): nothing was asked, Involve runs on the CPU.
    NotBuilt,
}

impl Probe {
    /// The one line `involve version` prints after "gpu: ".
    #[must_use]
    pub fn line(&self) -> String {
        match self {
            Probe::Adapter {
                name,
                backend,
                device_type,
                driver,
            } => {
                let drv = if driver.is_empty() {
                    String::new()
                } else {
                    format!(", {driver}")
                };
                format!("{name} ({backend}, {device_type}{drv})")
            }
            Probe::None { reason } => format!("none, CPU ({reason})"),
            Probe::NotBuilt => NO_PROBE.to_string(),
        }
    }
}

/// What a build without the `gpu` feature reports after "gpu: " (rung V.8).
/// Why it has no probe: a statically linked binary cannot load a Vulkan
/// loader (the module's documentation); the dynamically linked build has it.
pub const NO_PROBE: &str = "none (static build, no probe)";

/// The probe of a build without the `gpu` feature: [`Probe::NotBuilt`].
#[cfg(not(feature = "gpu"))]
#[must_use]
pub fn probe() -> Probe {
    Probe::NotBuilt
}

/// The probe on the backends Involve is built with (Vulkan, Metal, DX12),
/// bounded by [`PROBE_TIMEOUT`].
#[cfg(feature = "gpu")]
#[must_use]
pub fn probe() -> Probe {
    probe_with(
        wgpu::Backends::VULKAN | wgpu::Backends::METAL | wgpu::Backends::DX12,
        PROBE_TIMEOUT,
    )
}

/// The probe on `backends`, in a thread of its own so that a panic or a
/// hang in a driver is reported, not suffered: a panic becomes "none" with
/// its message, a hang longer than `timeout` "none" (the thread is left to
/// the process's exit).
#[cfg(feature = "gpu")]
#[must_use]
pub fn probe_with(backends: wgpu::Backends, timeout: Duration) -> Probe {
    let (tx, rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("gpu-probe".into())
        .spawn(move || {
            IN_PROBE.with(|p| p.set(true));
            let r = std::panic::catch_unwind(|| find_adapter(backends));
            IN_PROBE.with(|p| p.set(false));
            // the receiver may have given up (timeout): nothing to report then
            let _ = tx.send(r);
        });
    if let Err(e) = spawned {
        return Probe::None {
            reason: format!("the probe thread did not start: {e}"),
        };
    }
    match rx.recv_timeout(timeout) {
        Ok(Ok(p)) => p,
        Ok(Err(panic)) => {
            let msg = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| {
                    panic
                        .downcast_ref::<&str>()
                        .map(std::string::ToString::to_string)
                })
                .unwrap_or_else(|| "a panic".to_string());
            Probe::None {
                reason: format!("the driver probe failed: {msg}"),
            }
        }
        Err(_) => Probe::None {
            reason: format!("no answer from the driver in {} s", timeout.as_secs()),
        },
    }
}

/// The probe's deliberate panic (`INVOLVE_TEST_GPU_PANIC` set: the test of
/// the probe's boundary, standing in for a driver that panics).
#[cfg(feature = "gpu")]
#[expect(
    clippy::panic,
    reason = "the test of the probe's boundary: a panic on purpose, only with INVOLVE_TEST_GPU_PANIC set"
)]
fn panic_for_test() {
    panic!("a deliberate panic in the GPU probe (INVOLVE_TEST_GPU_PANIC)");
}

#[cfg(feature = "gpu")]
fn find_adapter(backends: wgpu::Backends) -> Probe {
    if std::env::var_os("INVOLVE_TEST_GPU_PANIC").is_some() {
        panic_for_test();
    }
    if backends.is_empty() {
        return Probe::None {
            reason: "no GPU backend enabled".into(),
        };
    }
    // Not new_without_display_handle_from_env: WGPU_BACKEND and the like
    // would let the environment change what `involve version` reports.
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = backends;
    let instance = wgpu::Instance::new(desc);
    let req = wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        ..Default::default()
    };
    match block_on(instance.request_adapter(&req)) {
        Ok(a) => {
            let i = a.get_info();
            let driver = [i.driver.trim(), i.driver_info.trim()]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>();
            Probe::Adapter {
                name: i.name,
                backend: format!("{:?}", i.backend),
                device_type: format!("{:?}", i.device_type),
                driver: driver.join(" "),
            }
        }
        Err(e) => Probe::None {
            reason: format!("no adapter on {}: {e}", names(backends)),
        },
    }
}

#[cfg(feature = "gpu")]
fn names(b: wgpu::Backends) -> String {
    let mut v = Vec::new();
    for (flag, n) in [
        (wgpu::Backends::VULKAN, "Vulkan"),
        (wgpu::Backends::METAL, "Metal"),
        (wgpu::Backends::DX12, "DX12"),
    ] {
        if b.contains(flag) {
            v.push(n);
        }
    }
    v.join(", ")
}

/// A minimal executor for the one future the probe awaits: wgpu's native
/// adapter request completes on its first poll, so this parks only in the
/// unusual case it does not.  (Not the `pollster` crate: ten lines of std
/// do the same, and the dependency table stays the goal's.)
#[cfg(feature = "gpu")]
fn block_on<F: Future>(fut: F) -> F::Output {
    struct Unpark(Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut fut = pin!(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "gpu")]
    #[test]
    fn no_backend_is_none_not_an_error() {
        // The fallback path: nothing to probe is reported, never raised.
        let p = probe_with(wgpu::Backends::empty(), PROBE_TIMEOUT);
        assert!(matches!(p, Probe::None { .. }), "{p:?}");
        assert!(p.line().starts_with("none, CPU ("), "{}", p.line());
    }

    #[test]
    fn a_build_without_the_probe_says_so() {
        assert_eq!(Probe::NotBuilt.line(), "none (static build, no probe)");
        #[cfg(not(feature = "gpu"))]
        assert_eq!(probe(), Probe::NotBuilt);
    }

    #[test]
    fn the_real_probe_returns() {
        // Whatever this machine has, the probe answers within its timeout
        // and gives one line.
        let p = probe();
        assert!(!p.line().is_empty());
        assert!(!p.line().contains('\n'));
    }

    #[cfg(feature = "gpu")]
    #[test]
    fn block_on_parks_until_woken() {
        // A future that is pending once and wakes itself: the executor
        // must park and resume, not spin or hang.
        struct Once(bool);
        impl Future for Once {
            type Output = u8;
            fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u8> {
                if self.0 {
                    Poll::Ready(7)
                } else {
                    self.0 = true;
                    cx.waker().wake_by_ref();
                    Poll::Pending
                }
            }
        }
        assert_eq!(block_on(Once(false)), 7);
    }
}
