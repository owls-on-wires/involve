"""The belt class's fixtures (rung AB.5, 1.18.0): one belt over two
pulleys on fixed centres, Small (a hinge, its motor at duty 1) and Large
(held by an angle drive), its stall torque a step either side of each of
the class's two thresholds, derived here from the capstan limit at rest
(AB.0-derive section 7):

    tau = r1 dT,  dT = 2 T0 (e - 1) / (e + 1),  e = e^(mu theta1),
    theta1 = pi - 2 asin((r2 - r1) / C)

(two pulleys, equal spans: L_t = L / 2).  REFUSE past tau, WARN past
tau / safety_factor, none under it; and both pulleys toothed, none at
ten times tau (a timing belt never slips).

    python3 -I tests/design/belt/make.py

writes the scenes beside it and `fixtures.json`; no test runs it.
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
R1, R2, C, MU, T0, SF = 0.01, 0.025, 0.08, 0.3, 10.0, 2.0
STEP = 1e-4  # each fixture a step of 1e-4 of tau either side of its threshold


def limit():
    th1 = math.pi - 2 * math.asin((R2 - R1) / C)
    e = math.exp(MU * th1)
    return R1 * 2 * T0 * (e - 1) / (e + 1)


def scene(stall, teeth=False):
    wrap = lambda body, r: dict(type="wrap", body=body, point=[0, 0, 0], axis=[0, 1, 0], radius=r,
                                **({"teeth": True} if teeth else {}))
    return {
        "involve_scene": 3,
        "friction": [["belt", "rubber", MU]],
        "bodies": [
            {"name": "Frame", "kind": "fixed"},
            {"name": "Small", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.05, "material": "rubber",
             "inertia": [[1e-5, 0, 0], [0, 2e-5, 0], [0, 0, 1e-5]]},
            {"name": "Large", "kind": "driven", "position": [C, 0, 0], "axis": [0, 1, 0], "mass": 0.05,
             "material": "rubber", "inertia": [[2.5e-5, 0, 0], [0, 5e-5, 0], [0, 0, 2.5e-5]]},
        ],
        "drives": [{"body": "Small", "type": "motor", "stall_torque": stall, "noload_speed": 20},
                   {"body": "Large", "type": "angle", "angle": [[0, 0], [0.1, 0]]}],
        "scenario": {"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 1000},
        "solver": {"mode": "tendon"},
        "tendons": {
            "cables": [{"name": "belt", "closed": True, "EA": 2000, "diameter": 0.001,
                        "material": "belt", "damping": 0.002, "pretension": T0,
                        "safety_factor": SF,
                        "nodes": [wrap("Small", R1), wrap("Large", R2)]}],
            "settings": {"step": 0.0001},
        },
    }


def main():
    tau = limit()
    cases = [
        ("past", tau * (1 + STEP), False, "REFUSE", "the stall torque 1e-4 over the capstan limit at rest"),
        ("near", tau * (1 - STEP), False, "WARN", "1e-4 under the limit, over the limit / safety_factor"),
        ("within", tau / SF * (1 - STEP), False, "none", "1e-4 under the limit / safety_factor"),
        ("toothed", tau * 10, True, "none", "both pulleys toothed: ten times the limit, no slip"),
    ]
    out = []
    for name, stall, teeth, want, why in cases:
        d = os.path.join(HERE, name)
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "scene.json"), "w") as f:
            json.dump(scene(round(stall, 12), teeth), f, indent=1)
            f.write("\n")
        out.append({"scene": f"belt/{name}/scene.json", "class": "belt", "want": want, "why": why})
    with open(os.path.join(HERE, "fixtures.json"), "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    print(f"tau = {tau!r} N m; {len(out)} fixtures")


main()
