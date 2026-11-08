"""The Involve UI server (rung U.1): runs, scenes, meshes and frames over
HTTP, read-only, from the run folders under its roots.  See ../PROTOCOL.md
for the wire formats and ../README.md for how to start it.

Modules:
    paths    the roots and the one rule every file read obeys: under a root
    index    finding runs (a trajectory.npz and its scene, or a scene alone)
    frames   the trajectory reader (an adapter over involve.trajectory) and
             the frame encoding (encode / decode: the reference decoder)
    meshes   STL -> indexed, optionally decimated, cached binary meshes
    events   events.csv -> JSON
    app      the FastAPI application
"""
