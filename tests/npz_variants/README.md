# npz written by other tools

Rung V.5's fixtures (GOAL.md: "tolerant reading of npz written by other
tools"): the smoke subset's `T1/faults/trajectory.npz`, its arrays read with
NumPy and written again fifteen other ways - NumPy's own `savez` and
`savez_compressed`, Python's zipfile without zip64, streamed (sizes in data
descriptors), member names flagged UTF-8, Fortran-ordered arrays, `.npy`
format versions 2.0 and 3.0, headers padded to 16 bytes as NumPy before 1.14
wrote them, Python 2's `L` in a shape, members without `.npy`, an extra
pickled member, and two the viewer must refuse by name (the meta pickled,
`X` big-endian).  `variants.json` lists each with how it was written and
what the viewer must answer (`same`: every answer as the original's; `422`:
refused naming the file).

`make.py` made them once, by hand, with NumPy 2.4.0 and Python 3.11.14,
and again at rung S.1 of GOAL.md v1.4 (NumPy 2.4.6), when the smoke run
they are made from was regenerated with the counted clock:

    python3 -I tests/npz_variants/make.py

No test runs it or any Python; the files are committed.  The test is
`crates/viewer/tests/npz_variants.rs`.
