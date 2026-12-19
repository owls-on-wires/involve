"""Make the npz variants under tests/fixtures/npz_variants/ (rung V.5, 1.0.0).

Run ONCE, by hand, with NumPy, from the repository's root:

    python3 -I tests/fixtures/npz_variants/make.py

The files it writes are committed; no test runs this script or any Python.
Each variant is the smoke subset's T1/faults trajectory.npz (the same arrays,
read with NumPy) written again the way another tool or another NumPy
writes an npz: NumPy's own savez (zip64 records forced) and
savez_compressed, a zip without zip64, a streamed zip (sizes in data
descriptors, general-purpose flag bit 3), member names flagged UTF-8 (bit
11), arrays in Fortran order, .npy format versions 2.0 and 3.0, headers
padded to 16 bytes (NumPy before 1.14) and Python 2's long integers in the
shape, members without the .npy suffix, an extra member holding a pickled
object array, and two that a reader must refuse by name (the meta pickled,
the positions big-endian).  `variants.json` lists each file, how it was
written and what the viewer must answer; README.md says how they are used.
"""

import io
import json
import os
import sys
import zipfile

import numpy as np
from numpy.lib import format as npf

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCE = os.path.join(HERE, "..", "..", "golden", "smoke", "T1", "faults", "trajectory.npz")


def arrays():
    with np.load(SOURCE) as z:
        return {k: z[k] for k in z.files}


def npy_bytes(a, version=None):
    b = io.BytesIO()
    npf.write_array(b, a, version=version, allow_pickle=True)
    return b.getvalue()


def npy_old(a, py2_long=False):
    """A .npy as NumPy before 1.14 wrote it: the header padded so the data
    starts on a 16-byte boundary (not 64), version 1.0; with `py2_long` the
    shape's integers as Python 2 printed longs (`(41L, 11L, 3L)`)."""
    if a.ndim == 0:
        shape = "()"
    elif py2_long:
        shape = "(" + ", ".join(f"{n}L" for n in a.shape) + ("," if a.ndim == 1 else "") + ")"
    else:
        shape = repr(tuple(a.shape))
    d = npf.dtype_to_descr(a.dtype)
    head = "{'descr': %r, 'fortran_order': False, 'shape': %s, }" % (d, shape)
    pad = 16 - (10 + len(head) + 1) % 16
    head = head + " " * (pad % 16) + "\n"
    out = b"\x93NUMPY\x01\x00" + len(head).to_bytes(2, "little") + head.encode("latin1")
    return out + np.ascontiguousarray(a).tobytes()


def write_zip(path, members, compression=zipfile.ZIP_DEFLATED, zip64=False, stream=False):
    """`members` as (name, bytes); written with Python's zipfile."""
    if stream:
        # an unseekable sink: zipfile writes each member's sizes in a data
        # descriptor after it (flag bit 3), as a writer to a pipe must
        class Sink(io.RawIOBase):
            def __init__(self):
                self.b = bytearray()

            def writable(self):
                return True

            def write(self, data):
                self.b += data
                return len(data)

        sink = Sink()
        with zipfile.ZipFile(sink, "w", compression=compression) as zf:
            for name, data in members:
                with zf.open(name, "w", force_zip64=zip64) as f:
                    f.write(data)
        with open(path, "wb") as f:
            f.write(bytes(sink.b))
        return
    with zipfile.ZipFile(path, "w", compression=compression, allowZip64=True) as zf:
        for name, data in members:
            info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = compression
            with zf.open(info, "w", force_zip64=zip64) as f:
                f.write(data)


def set_flag_bits(path, bits):
    """Sets general-purpose flag `bits` on every member, in its local header
    and its central directory entry (zipfile resets the flags it writes, and
    sets bit 11 only for a name that is not ASCII)."""
    import struct

    b = bytearray(open(path, "rb").read())
    with zipfile.ZipFile(path) as zf:
        infos = zf.infolist()
    for i in infos:
        o = i.header_offset
        assert b[o : o + 4] == b"PK\x03\x04"
        (flag,) = struct.unpack_from("<H", b, o + 6)
        struct.pack_into("<H", b, o + 6, flag | bits)
    e = b.rfind(b"PK\x05\x06")
    (count,) = struct.unpack_from("<H", b, e + 10)
    (o,) = struct.unpack_from("<I", b, e + 16)
    for _ in range(count):
        assert b[o : o + 4] == b"PK\x01\x02"
        (flag,) = struct.unpack_from("<H", b, o + 8)
        struct.pack_into("<H", b, o + 8, flag | bits)
        nl, xl, cl = struct.unpack_from("<HHH", b, o + 28)
        o += 46 + nl + xl + cl
    open(path, "wb").write(bytes(b))


def main():
    a = arrays()
    out = lambda n: os.path.join(HERE, n)  # noqa: E731
    variants = []

    def add(name, how, expect="same"):
        variants.append({"file": name, "how": how, "expect": expect})

    np.savez(out("savez.npz"), **a)
    add("savez.npz", "numpy.savez: stored, zip64 extra fields forced (NumPy's own writer)")

    np.savez_compressed(out("savez_compressed.npz"), **a)
    add("savez_compressed.npz", "numpy.savez_compressed: deflated, zip64 forced")

    write_zip(out("no_zip64.npz"), [(k + ".npy", npy_bytes(v)) for k, v in a.items()])
    add("no_zip64.npz", "zipfile, deflated, no zip64 records")

    write_zip(out("streamed.npz"), [(k + ".npy", npy_bytes(v)) for k, v in a.items()], stream=True)
    add("streamed.npz", "zipfile to an unseekable sink: data descriptors (flag bit 3), deflated")

    write_zip(
        out("streamed_stored_zip64.npz"),
        [(k + ".npy", npy_bytes(v)) for k, v in a.items()],
        compression=zipfile.ZIP_STORED,
        zip64=True,
        stream=True,
    )
    add("streamed_stored_zip64.npz", "unseekable sink, stored, zip64 forced: data descriptors with 64-bit sizes")

    write_zip(out("utf8_flag.npz"), [(k + ".npy", npy_bytes(v)) for k, v in a.items()])
    set_flag_bits(out("utf8_flag.npz"), 0x800)
    add("utf8_flag.npz", "member names flagged UTF-8 (flag bit 11)")

    # np.asfortranarray makes a 0-d array 1-d: only the arrays of two or
    # more axes are reordered (the 0-d meta and version keep their shape)
    fa = {k: np.asfortranarray(v) if v.ndim >= 2 else v for k, v in a.items()}
    np.savez(out("fortran.npz"), **fa)
    add("fortran.npz", "numpy.savez of Fortran-ordered arrays: fortran_order True for every array of 2 or more axes")

    write_zip(out("npy_v2.npz"), [(k + ".npy", npy_bytes(v, (2, 0))) for k, v in a.items()])
    add("npy_v2.npz", ".npy format version 2.0 (a 4-byte header length)")

    write_zip(out("npy_v3.npz"), [(k + ".npy", npy_bytes(v, (3, 0))) for k, v in a.items()])
    add("npy_v3.npz", ".npy format version 3.0 (a UTF-8 header)")

    write_zip(out("pad16.npz"), [(k + ".npy", npy_old(v)) for k, v in a.items()])
    add("pad16.npz", "headers padded to 16 bytes, as NumPy before 1.14 wrote them")

    write_zip(out("py2_long.npz"), [(k + ".npy", npy_old(v, py2_long=True)) for k, v in a.items()])
    add("py2_long.npz", "Python 2's longs in the shape: (41L, 11L, 3L), padded to 16 bytes")

    write_zip(out("no_suffix.npz"), [(k, npy_bytes(v)) for k, v in a.items()])
    add("no_suffix.npz", "members named without .npy (np.load reads both)")

    extra = dict(a)
    extra["notes"] = np.array([{"by": "another tool"}, None], dtype=object)
    np.savez(out("pickled_extra.npz"), **extra)
    add("pickled_extra.npz", "an extra member holding a pickled object array (|O), never read")

    bad = dict(a)
    bad["meta"] = np.array(str(a["meta"]), dtype=object)
    np.savez(out("pickled_meta.npz"), **bad)
    add("pickled_meta.npz", "the meta as a pickled object array: refused by name, never unpickled", expect="422")

    be = dict(a)
    be["X"] = a["X"].astype(">f8")
    np.savez(out("big_endian.npz"), **be)
    add("big_endian.npz", "X big-endian (>f8): not the float64 the format names, refused by name", expect="422")

    with open(out("variants.json"), "w") as f:
        json.dump(
            {
                "made_by": "tests/fixtures/npz_variants/make.py",
                "numpy": np.__version__,
                "python": sys.version.split()[0],
                "source": "tests/golden/smoke/T1/faults/trajectory.npz",
                "variants": variants,
            },
            f,
            indent=1,
        )
        f.write("\n")


if __name__ == "__main__":
    main()
