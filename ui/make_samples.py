"""Sample runs for the UI: a few small trajectories under
/workspace/involve/out/ui-samples/ (git-ignored), each a self-contained run
folder - the scene it ran (scene JSON + its meshes, hard-linked where the
filesystem allows) beside trajectory.npz, events.csv and summary.md.

No trajectory is kept on disk by the ladder (its tests write them to temp
dirs), so the server and its tests need these.  They are made by Involve's
own runner (involve.run.run) on existing scenes, never by a second solver:

    capstan    rung 1.2's calibration case (level1.capstan, 180 deg, mu 0.1):
               a cord over a fixed cylinder, a mass hanging, the other end
               pulled until the wrap slips.  Generated fresh into the folder.
    cascade    rung 4.1's A-B-C cascade, one column (the exporter's
               r4/ABC_cascade scene as it stands on disk, copied: running
               level4.cascade() would re-export into radiant-strike-mk2's
               output, which another session owns), cut to --cascade-duration.
    r4         rung 4.4a-style: the whole r4 collapsed, the drum turning
               (r4/r4_extend_f0_1, level4.extend's default variant, on
               the meshes; copied), to --r4-duration (30 ms).  Not the
               guided r4_extend_f0_1_g: as it stands on disk the design
               check refuses it (guide_off_mesh on the drum's six grooves
               against the worktree's check.py), and a sample is not the
               place to override a refusal.

Measured (rung U.1, CPU): capstan 25 s; cascade 864 s; r4 unfinished
after 29 min (the GPU's job; see README.md).

    python3 ui/make_samples.py [--out DIR] [--only capstan,cascade,r4]
                               [--cascade-duration S] [--r4-duration S]

run from /root/wt/involve-ui/involve.  INVOLVE_CPU=1 is set unless --gpu is
given: the GPU is shared with the ladder's own workflow, and only one GPU job
may run at a time (check nvidia-smi before passing --gpu).  Each sample is
skipped if its trajectory.npz already exists (--force remakes it).
"""

import argparse
import os
import shutil
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
INVOLVE = os.path.dirname(HERE)                 # .../involve (the project folder: involve/, scenes/)
WORKSPACE = "/workspace"
DEFAULT_OUT = os.path.join(WORKSPACE, "involve", "out", "ui-samples")
MK2_R4 = os.path.join(WORKSPACE, "radiant-strike-mk2", "output", "involve", "r4")

# rung 1.2's capstan writes frames at the scenario's default output rate
# (100 Hz: 70 frames over its 0.7 s); for watching it the UI wants more.
CAPSTAN_RATE = 500.0


def _link_or_copy(src, dst):
    if os.path.exists(dst):
        return
    try:
        os.link(src, dst)
    except OSError:
        shutil.copy2(src, dst)


def copy_scene(src_json, folder):
    """The scene at src_json, with its meshes, as folder/scene.json +
    folder/meshes/: the run folder then does not depend on mk2's output
    (whose meshes are named by content hash and replaced on every export)."""
    from involve.scene import Scene
    sc = Scene.load(src_json)
    os.makedirs(os.path.join(folder, "meshes"), exist_ok=True)
    for b in sc.bodies:
        if b.mesh is None:
            continue
        src = sc.mesh_path(b)
        name = os.path.basename(src)
        _link_or_copy(src, os.path.join(folder, "meshes", name))
        b.mesh = "meshes/" + name
    return Scene.load(sc.save(os.path.join(folder, "scene.json")))


def make_capstan(folder):
    sys.path.insert(0, os.path.join(INVOLVE, "scenes"))
    import level1
    os.makedirs(folder, exist_ok=True)
    sc, _ = level1.capstan(folder, wrap_deg=180.0, mu=0.1)
    sc.scenario.output_rate = CAPSTAN_RATE
    sc.save(os.path.join(folder, "capstan.json"))
    return sc


def make_copied(name):
    def make(folder):
        return copy_scene(os.path.join(MK2_R4, name, "scene.json"), folder)
    return make


SAMPLES = {
    "capstan": (make_capstan, None),
    "cascade": (make_copied("ABC_cascade"), "cascade_duration"),
    "r4": (make_copied("r4_extend_f0_1_fairleads"), "r4_duration"),
}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--out", default=DEFAULT_OUT)
    ap.add_argument("--only", default=",".join(SAMPLES))
    ap.add_argument("--cascade-duration", type=float, default=None,
                    help="seconds of the cascade to run (default: its scenario's whole stroke)")
    ap.add_argument("--r4-duration", type=float, default=0.03)
    ap.add_argument("--gpu", action="store_true", help="let Warp use the GPU (it must be free)")
    ap.add_argument("--force", action="store_true")
    a = ap.parse_args(argv)
    if not a.gpu:
        os.environ["INVOLVE_CPU"] = "1"
    sys.path.insert(0, INVOLVE)
    from involve.run import run
    for key in a.only.split(","):
        make, dur_key = SAMPLES[key]
        folder = os.path.join(a.out, key)
        if os.path.exists(os.path.join(folder, "trajectory.npz")) and not a.force:
            print(f"{key}: exists, skipped")
            continue
        sc = make(folder)
        dur = getattr(a, dur_key) if dur_key else None
        t0 = time.time()
        print(f"{key}: running {sc.path} for {dur if dur is not None else sc.scenario.duration:g} s", flush=True)
        try:
            res = run(sc, folder, duration=dur, title=f"UI sample: {key}", quiet=False)
        except Exception as e:      # the runner wrote what it had before re-raising
            print(f"{key}: ABORTED {type(e).__name__}: {e}", flush=True)
            continue
        print(f"{key}: {'REFUSED' if res['refused'] else str(res['frames']) + ' frames'}, "
              f"{len(res['events'])} events, {time.time() - t0:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
