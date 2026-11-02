"""Find the CUDA driver and start Warp.

The NVIDIA driver library lives in the nix store, off every library path
this shell sets (shell.nix puts nix libraries on LD_LIBRARY_PATH for
CadQuery, not for CUDA).  Warp dlopens `libcuda.so.1` by soname; glibc hands
back a library already loaded under that name, so loading it here with
RTLD_GLOBAL before Warp initialises is enough, and nothing in the shell has
to change.  With no GPU, Warp's CPU backend runs the same kernels (slowly)
and `device()` says so.
"""

import ctypes
import glob
import os

_CANDIDATES = [
    "/nix/store/*nvidia-x11*/lib/libcuda.so.1",
    "/usr/lib/x86_64-linux-gnu/libcuda.so.1",
    "/usr/lib64/libcuda.so.1",
    "/run/opengl-driver/lib/libcuda.so.1",
]

_wp = None
_device = None


def _preload_cuda():
    if os.environ.get("INVOLVE_CPU"):
        return
    for pattern in _CANDIDATES:
        for path in sorted(glob.glob(pattern)):
            try:
                ctypes.CDLL(path, mode=ctypes.RTLD_GLOBAL)
                return
            except OSError:
                continue


def warp():
    """The initialised warp module."""
    global _wp, _device
    if _wp is None:
        _preload_cuda()
        import warp as wp
        wp.config.quiet = True
        wp.init()
        _wp = wp
        cuda = [] if os.environ.get("INVOLVE_CPU") else wp.get_cuda_devices()
        _device = str(cuda[0]) if cuda else "cpu"
    return _wp


def device():
    warp()
    return _device
