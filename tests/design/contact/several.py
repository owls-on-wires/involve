"""Write the clean twins of the design check's WARNs before the fallback (rung AJ.7, 1.23.1).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/contact/several.py

No test runs it or any Python; the files it writes are committed. Each warned
scene is a triage minimal (issues/triage-2026-12-12, the GitHub issue named)
committed as its report packed it, its meshes under its `meshes/`; this script
reads each and writes its clean twin beside it with the one change the triage
ran (each clean twin is the triage's workaround or its control):

- law/holding_jam (#19's minimal: a wheel under a step load on a ratchet law
  with mu 0.15, its holding face past the jam angle) -> law/holding_jam_mu0,
  the law's mu 0 (#19's minimal-mu0, which runs);
- contact/friction_faces (#21's minimal: a free disc seated in a two-face cup
  on a driven arm, mu 0.5 on both faces) -> contact/friction_face_one, the
  wall's mu 0 (the triage: cup_wall at mu 0 runs);
- contact/coplanar_four (#23's minimal: a free tote on four coplanar pads on
  a driven tray) -> contact/coplanar_three, its first three contacts (the
  triage: contacts[0:3] runs);
- contact/handover (#29's minimal: a can rolling from a shelf onto a coplanar
  plate) -> contact/handover_tilted, the plate's face turned TILT rad about
  the line across its u at U_CROSS along the shelf's u from the shelf's
  point, inside both faces' extents, so the plate rises past the shelf
  beyond it (the triage's workaround: 1e-4 rad, crossing at u = -0.2 mm,
  ran).

Every number is the triage's; the edits are the only change, which
crates/design/src/contacts.rs's tests hold.  Since rung AN.7 (2.0.0) it
reads and writes the scene format's version 19 (the laws and the contacts
at the top level), each twin as Involve's writer writes it (indented by
one, no newline at the end): the bytes `involve migrate` made in rung AN.6
of the layout it wrote before.
"""

import json
import math
import os
import shutil

HERE = os.path.dirname(os.path.abspath(__file__))
DESIGN = os.path.normpath(os.path.join(HERE, ".."))

# the handover's workaround (#29's probes, attempt 3): the tilt and where the planes cross
TILT = 1e-4
U_CROSS = -2e-4


def read(rel):
    with open(os.path.join(DESIGN, rel, "scene.json")) as f:
        return json.load(f)


def write(rel, scene, meshes_from):
    d = os.path.join(DESIGN, rel)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(scene, f, indent=1)
    src = os.path.join(DESIGN, meshes_from, "meshes")
    dst = os.path.join(d, "meshes")
    if os.path.isdir(dst):
        shutil.rmtree(dst)
    shutil.copytree(src, dst)


def law_mu0():
    sc = read("law/holding_jam")
    sc["laws"][0]["mu"] = 0.0
    write("law/holding_jam_mu0", sc, "law/holding_jam")


def one_face():
    sc = read("contact/friction_faces")
    for c in sc["contacts"]:
        if c["name"] == "cup_wall":
            c["mu"] = 0.0
    write("contact/friction_face_one", sc, "contact/friction_faces")


def three_pads():
    sc = read("contact/coplanar_four")
    sc["contacts"] = sc["contacts"][:3]
    write("contact/coplanar_three", sc, "contact/coplanar_four")


def body(sc, name):
    return next(b for b in sc["bodies"] if b["name"] == name)


def guide(b, name):
    return next(g for g in b["guides"] if g["name"] == name)


def tilted():
    sc = read("contact/handover")
    shelf = guide(body(sc, "Frame"), "shelf")
    plate_body = body(sc, "Plate")
    plate = guide(plate_body, "plate")
    # neither body is turned at rest (no quaternion), so a guide's frame is the world's
    # translated by its body's position
    pos = plate_body.get("position", [0, 0, 0])
    fpos = body(sc, "Frame").get("position", [0, 0, 0])
    n, u = shelf["normal"], shelf["u"]
    cross_at = [fpos[i] + shelf["point"][i] + U_CROSS * u[i] for i in range(3)]
    c, s = math.cos(TILT), math.sin(TILT)
    # turn n toward -u and u toward n: beyond the crossing (larger u) the plate's plane rises
    # over the shelf's by TILT per metre
    n2 = [c * n[i] - s * u[i] for i in range(3)]
    u2 = [c * u[i] + s * n[i] for i in range(3)]
    o = [pos[i] + plate["point"][i] - cross_at[i] for i in range(3)]
    # o in the (u, n) plane of the turn: its parts along u and n turn, its part across stays
    on, ou = sum(o[i] * n[i] for i in range(3)), sum(o[i] * u[i] for i in range(3))
    rest = [o[i] - on * n[i] - ou * u[i] for i in range(3)]
    o2 = [rest[i] + ou * u2[i] + on * n2[i] for i in range(3)]
    plate["normal"] = n2
    plate["u"] = u2
    plate["point"] = [cross_at[i] + o2[i] - pos[i] for i in range(3)]
    write("contact/handover_tilted", sc, "contact/handover")


if __name__ == "__main__":
    law_mu0()
    one_face()
    three_pads()
    tilted()
