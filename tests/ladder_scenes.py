"""Every scene the test ladder (levels 0-3) builds, generated without
running it: the scene generators called with the arguments the ladder's
tests call them with (tests/test_level0.py .. test_level3.py), each into
its own folder, meshes and scene JSON written there.

Used by tests/test_tools.py (rung P.2) for two things that need no solver:

- the meshers moved into involve/meshing.py must give byte-identical STLs:
  the same calls are made through the generators as they stood before the
  move (`python3 ladder_scenes.py <scenes dir> <out dir>` in a subprocess,
  the scenes dir taken from git) and as they stand now, and the files
  compared;
- check.path_invalid must be silent on every one of them.

The drum calls (rungs 2.4, 2.5) drop `critical` and `touch`: those only
bisect for a fleet the answer reports (more lays at other fairlead
places), and change neither the meshes nor the route written.  Rung 1.6's
refined runs are generated at half the generator's own spacing and
substep, read from its first call, as the tests read them."""

import os
import sys


def calls():
    """[(name, level, function, kwargs)] - one per scene the ladder builds."""
    out = [("0_1_catenary", 0, "catenary", {}), ("0_2_pendulum", 0, "pendulum", {}),
           ("0_3_tumble", 0, "tumble", {}),
           ("0_4_incline_16.37", 0, "incline", {"theta_deg": 16.37, "mu": 0.3}),
           ("0_4_incline_17.03", 0, "incline", {"theta_deg": 17.03, "mu": 0.3}),
           ("0_4_incline_30", 0, "incline", {"theta_deg": 30.0, "mu": 0.3, "duration": 0.5}),
           ("0_5_hanging_mass", 0, "hanging_mass", {})]
    out += [("1_1_pulley", 1, "pulley", {})]
    out += [(f"1_2_capstan_{w:.0f}_{mu:.2f}", 1, "capstan", {"wrap_deg": w, "mu": mu})
            for w in (90.0, 180.0, 540.0) for mu in (0.05, 0.10, 0.30)]
    out += [(f"1_3_hole_{b:.0f}_{mu:.2f}", 1, "hole", {"bend_deg": b, "mu": mu})
            for b in (30.0, 60.0) for mu in (0.10, 0.30)]
    out += [(f"1_4_lip_{mu:.2f}", 1, "lip", {"mu": mu}) for mu in (0.10, 0.30)]
    out += [(f"1_5_knot_{h:.1f}", 1, "knot", {"hole_d": h}) for h in (1.2, 1.5, 1.8, 3.0)]
    out += [("1_6_capstan_half", 1, "capstan", {"wrap_deg": 180.0, "mu": 0.10, "_half": True}),
            ("1_6_lip_full", 1, "lip", {"mu": 0.10, "run": 0.5}),
            ("1_6_lip_half", 1, "lip", {"mu": 0.10, "run": 0.5, "_half": True}),
            ("1_7_determinism", 1, "determinism", {})]
    out += [("2_1_atwood", 2, "atwood", {}), ("2_2_atwood_light", 2, "atwood_light", {}),
            ("2_3_hang_steel", 2, "hang", {}),
            ("2_3_hang_light", 2, "hang", {"mass_density": 2700.0, "radius_out": 6e-3, "substep": 3e-4}),
            ("2_3_guard_built", 2, "hang", {"mass_density": 2000.0, "radius_out": 6e-3, "substep": 5e-4,
                                            "check_coupling": False}),
            ("2_4_drum", 2, "drum", {}),
            ("2_4_fleet_sweep", 2, "drum", {"sweep_to_deg": 38.0}),
            ("2_5_climb_short", 2, "drum", {"cut_turns": 3, "substep": 5e-5}),
            ("2_5_climb_hand", 2, "drum", {"hand": -1, "fleet_deg": 6.0, "sweep_to_deg": 38.0}),
            ("2_6_stick_slip", 2, "stick_slip", {})]
    out += [(f"2_7_tackle_{mu:.1f}", 2, "tackle", {"mu": mu}) for mu in (0.0, 0.1)]
    out += [(f"2_8_collar_{lay}_{mu:.1f}", 2, "collar_tackle", {"mu": mu, "lean": 10e-3 if lay == "lean" else None})
            for lay, mu in (("centred", 0.0), ("centred", 0.1), ("lean", 0.0), ("lean", 0.1))]
    out += [("3_1_axial", 3, "sliding_tube", {"phi_deg": 0.0, "mu": 0.3})]
    out += [(f"3_1_tilted_{p:.0f}_{mu:.1f}_{c * 1e6:.0f}", 3, "sliding_tube",
             {"phi_deg": p, "mu": mu, "clearance": c})
            for p, mu, c in ((30.0, 0.1, 0.05e-3), (30.0, 0.3, 0.05e-3), (60.0, 0.1, 0.05e-3),
                             (60.0, 0.3, 0.05e-3), (60.0, 0.3, 0.1e-3))]
    import math
    out += [(f"3_1_static_{f:.2f}", 3, "sliding_tube",
             {"phi_deg": 90.0 - f * math.degrees(math.atan(0.3)), "mu": 0.3, "duration": 0.1})
            for f in (0.98, 1.02)]
    out += [(f"3_2_play_{c * 1e6:.0f}_{s:+.0f}", 3, "free_tube", {"clearance": c, "side": s, "mu": 0.1})
            for c in (0.05e-3, 0.2e-3) for s in (-1.0, 1.0)]
    out += [(f"3_3_tilt_{s * 1e3:.0f}", 3, "tilt_tube", {"span": s}) for s in (20e-3, 40e-3)]
    out += [("3_4_collar_seat", 3, "collar_seat", {}), ("3_5_telescope", 3, "telescope", {})]
    out += [(f"3_6_jam_{case}", 3, "jam_tube", {"_clearance": case}) for case in ("fit", "sub_target", "interference")]
    return out


def generate(out_root, only=None):
    """Write every scene of calls() under out_root/<name>/ with the scene
    generators importable now (level0 .. level3 on sys.path).  Returns
    {name: path of the scene JSON}."""
    import level0
    import level1
    import level2
    import level3
    from involve.scene import SolverSettings
    mods = {0: level0, 1: level1, 2: level2, 3: level3}
    paths = {}
    for name, lv, fn, kw in calls():
        if only is not None and name not in only:
            continue
        folder = os.path.join(out_root, name)
        os.makedirs(folder, exist_ok=True)
        kw = dict(kw)
        f = getattr(mods[lv], fn)
        if kw.pop("_half", False):
            # half the generator's own resolution, as rung 1.6 reads it: from
            # the scene the generator builds at its defaults
            base, _ = f(os.path.join(out_root, name + "_base"), **kw)
            kw["spacing"] = base.solver.spacing / 2
            kw["substep"] = base.solver.substep / 2
        if "_clearance" in kw:
            target = SolverSettings().penetration_target
            kw["clearance"] = {"fit": 0.05e-3, "sub_target": 0.5 * target,
                               "interference": -0.5 * target}[kw.pop("_clearance")]
        if lv == 0:
            sc, _ = f(**kw)
            if fn == "incline":
                level0.write_incline_meshes(folder)
            path = os.path.join(folder, f"{fn}.json")
            sc.save(path)
        else:
            sc, _ = f(folder, **kw)
            path = sc.path if sc.path else sc.save(os.path.join(folder, f"{fn}.json"))
        paths[name] = path
    return paths


if __name__ == "__main__":
    # python3 ladder_scenes.py <scenes dir> <out dir>: generate with the
    # scene generators in <scenes dir> (and the involve package beside this
    # file's parent), for the before/after mesh comparison.
    scenes_dir, out = sys.argv[1], sys.argv[2]
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    sys.path.insert(0, root)
    sys.path.insert(0, scenes_dir)
    generate(out)
