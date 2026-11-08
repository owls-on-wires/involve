"""The runner: a scene file in, a trajectory folder out (rung P.2).

    python3 -m involve.run scene.json --out DIR [--duration S] [--no-check]

1. load the scene (scene.Scene.load: the format version is checked);
2. check it before it starts (check.path_invalid, on the CPU): any event
   and the run REFUSES TO START - events.csv and summary.md are written,
   naming each invalid cable and body, and no trajectory (exit status 2);
3. solve: the solver is built (Warp, on the GPU when there is one) and run
   for the scenario's duration (or --duration), with the monitors
   (monitors.Monitors) checked on every output frame - the scenario's
   output_rate, rounded to whole substeps - and each frame recorded;
4. write DIR/trajectory.npz (trajectory.py, versioned), DIR/events.csv and
   DIR/summary.md (monitors.write_events_csv / write_summary).

A scene with a `tendons` section (format version 3, solver.mode "tendon",
rung T.1) runs in the tendon mode instead of step 3: tendon.run_tendon,
route-level cords on the scene's joints, the route events checked at every
output frame; it writes tendon.npz beside the same files.

A run the solver aborts (CouplingUnstable, a non-finite state) still writes
what it has - the frames so far, the events, and the error in the summary -
and then re-raises (exit status 1).

The monitors are checked at the output rate, not every substep: an
edge-triggered event is seen at the first frame its condition holds in, so
a scene that needs an event timed finer than that sets a higher rate.
"""

import argparse
import os
import sys
import time

from .check import design_events, path_invalid, start_checks, write_refusal  # noqa: F401
from .monitors import write_events_csv, write_summary
from .scene import Scene


def run(scene, out, check=True, duration=None, title=None, quiet=True):
    """Run `scene` (a Scene, or the path of its JSON) into the folder
    `out`.  Returns {"refused", "events", "trajectory" (path or None),
    "frames", "substeps", "wall"}."""
    sc = Scene.load(scene) if isinstance(scene, (str, os.PathLike)) else scene
    os.makedirs(out, exist_ok=True)
    name = title or f"Involve run: {os.path.basename(sc.path) if sc.path else 'scene'}"
    ev_path, sum_path = os.path.join(out, "events.csv"), os.path.join(out, "summary.md")
    t0 = time.time()
    rep = None
    if check:
        events, _, rep = start_checks(sc, report=True)
        if rep is not None:
            # the design check's own record beside summary.md (rung G.1)
            rep.write(os.path.join(out, "design.md"), title=f"Design check: {name}")
        if events:
            write_refusal(events, out, title=name, notes=[f"scene: {sc.path}"] + (rep.notes() if rep else []))
            return {"refused": True, "events": events, "trajectory": None, "frames": 0, "substeps": 0,
                    "wall": time.time() - t0}
    if sc.tendons is not None:
        # rung T.1: a scene with tendons runs in the tendon mode (tendon.py,
        # NumPy on the CPU) - the route-level model; the particle solver is
        # not built
        from .tendon import run_tendon
        return run_tendon(sc, out, duration=duration, title=title, quiet=quiet, rep=rep, t0=t0)
    from .monitors import Monitors
    from .solver import Solver
    from .trajectory import Trajectory
    # Checked above (or not, --no-check): the solver's own check (rung P.4,
    # the same check.path_invalid) is not made a second time.
    sol = Solver(sc, check_paths=False)
    mon = Monitors(sol)
    T = float(duration if duration is not None else sc.scenario.duration)
    adaptive = sol.adaptive is not None
    if adaptive:
        # rung P.7: a frame at every interval's end, where the solver puts
        # the time exactly; the substeps between are the solver's choice
        every = None
        n = int(round(T / sol.interval))
        traj = Trajectory.from_solver(sol, output_rate=sc.scenario.output_rate, duration=T, every=None,
                                      adaptive=sol.adaptive)
    else:
        every = max(1, int(round(1.0 / (sc.scenario.output_rate * sol.dt))))
        n = int(round(T / sol.dt))
        traj = Trajectory.from_solver(sol, output_rate=1.0 / (every * sol.dt), duration=T, every=every)
    # the design check's warnings, notes and acknowledged refusals are the
    # run's events at t = 0 (rung G.1)
    mon.events.extend(design_events(rep))
    st = sol.state()
    mon.check(st)
    traj.add(st)
    err = None
    k = 0
    try:
        if adaptive:
            for f in range(1, n + 1):
                sol.substep()
                k += 1
                while not sol.at_interval_end:
                    sol.substep()
                    k += 1
                st = sol.state()
                mon.check(st)
                traj.add(st)
                if not quiet and f % 100 == 0:
                    print(f"t = {st['t']:.4f} s, substep {sol.dt:.3e} s, {len(mon.events)} events", flush=True)
        else:
            for k in range(1, n + 1):
                sol.substep()
                if k % every == 0 or k == n:
                    st = sol.state()
                    mon.check(st)
                    traj.add(st)
                    if not quiet and (k // every) % 100 == 0:
                        print(f"t = {st['t']:.4f} s, {len(mon.events)} events", flush=True)
    except Exception as e:        # written, then re-raised
        err = e
    tr_path = traj.save(os.path.join(out, "trajectory.npz"))
    wall = time.time() - t0
    write_events_csv(mon.events, ev_path)
    if adaptive:
        dts = [d for _, d, _, _ in sol.interval_dts] or [sol.dt]
        how = (f"duration {T:g} s in {k} substeps chosen per interval (omega dt {sol.adaptive:g}, ceiling "
               f"{sol.dt_max:g} s; {min(dts):.3e} - {max(dts):.3e} s), {len(traj)} frames")
    else:
        how = f"duration {T:g} s in {k} substeps of {sol.dt:g} s, {len(traj)} frames every {every} substeps"
    notes = [f"scene: {sc.path}", how, f"wall time {wall:.1f} s"] + (rep.notes() if rep else [])
    if err is not None:
        notes.append(f"ABORTED at t = {sol.time:.6f} s: {type(err).__name__}: {err}")
    notes += mon.report()          # what the silent monitors measured, and every pin's tension (rung P.3)
    write_summary(mon.events, sum_path, title=name, notes=notes)
    if err is not None:
        raise err
    return {"refused": False, "events": list(mon.events), "trajectory": tr_path, "frames": len(traj),
            "substeps": k, "wall": wall}


def main(argv=None):
    ap = argparse.ArgumentParser(prog="python3 -m involve.run", description=__doc__.split("\n\n")[0])
    ap.add_argument("scene")
    ap.add_argument("--out", required=True)
    ap.add_argument("--duration", type=float, default=None, help="run this long instead of the scenario's")
    ap.add_argument("--no-check", action="store_true", help="skip path_invalid (the run starts regardless)")
    a = ap.parse_args(argv)
    res = run(a.scene, a.out, check=not a.no_check, duration=a.duration, quiet=False)
    if res["refused"]:
        for e in res["events"]:
            print(f"{e.monitor}: {e.cable} / {e.body}: {e.detail}", file=sys.stderr)
        print(f"refused to start; see {os.path.join(a.out, 'summary.md')}", file=sys.stderr)
        return 2
    print(f"{res['frames']} frames, {len(res['events'])} events, {res['wall']:.1f} s -> {res['trajectory']}")
    return 0



if __name__ == "__main__":
    sys.exit(main())
