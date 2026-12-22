<p align="center">
  <img src=".github/involve-logo.gif" width="128" height="128" alt="Involve's logo: an I whose stem is a coil spring">
</p>

<h1 align="center">Involve</h1>

<p align="center"><b>A physics simulator for mechanisms.</b></p>

<p align="center">
  <a href="https://github.com/owls-on-wires/involve/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/owls-on-wires/involve/ci.yml?branch=main&style=flat-square&label=ci" alt="CI"></a>
  <a href="https://github.com/owls-on-wires/involve/releases/latest"><img src="https://img.shields.io/github/v/release/owls-on-wires/involve?style=flat-square&color=2ea44f" alt="Latest release"></a>
  <a href="#download"><img src="https://img.shields.io/badge/Rust-static_binary-dea584?style=flat-square&logo=rust&logoColor=white" alt="Written in Rust, ships as a static binary"></a>
  <a href="docs/README.md"><img src="https://img.shields.io/badge/docs-shipped_with_every_release-2ea44f?style=flat-square" alt="Documentation"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=flat-square" alt="Apache 2.0"></a>
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#index">Index</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

Involve helps agents design mechanical mechanisms by allowing them to simulate designs in a virtual environment. It acts as a "verifier" in an agentic loop, where an agent can form a design, simulate it, read the results and make adjustments accordingly.

![The Involve viewer on a tendon-driven gripper: the parts list at the left, the 3-D view of two fingers closing on a ball as a crank winds their tendons over a gear pair and a spool, and the run's events on the track below](.github/involve-demo.gif)

| | |
|---|---|
| **Simulate a mechanism from its CAD parts** | STL parts from any CAD program, placed on hinges, slides, lead screws, ball and universal joints, or left free. Motors, angle tables and gravity move them; cords, springs, gears and contacts carry the motion between them. The mechanism runs before anything is printed. |
| **Find out whether it works** | Does the latch catch, does the gripper close on the ball, does the lever reach its stop, does the motor stall under the load. The run writes the moment a cord runs out or is overloaded, a drum unwinds, a belt slips, a stop is struck, a motor stalls or a gear takes up its backlash, each as an event with its time and its numbers. |
| **Measure the forces** | The tension in every cord over time, the force each joint carries, the push at every contact and stop, a motor's torque and speed, the friction's work, and an energy balance that says where the input went. Any table exports as CSV with `involve export`. |
| **Catch design faults before the run** | `involve check --design` judges the scene at rest and over its stroke without stepping it: two parts' meshes interfering, a pin missing its bore, a bumper pressed at rest, a rack set off its pinion, a self-locking worm driven from the wrong side, a mass that does not match its mesh. Each finding names the part, the pose and the fix. |
| **Take the geometry from the mesh** | `involve guides frame.stl` fits the faces, cylinders, bores and edges a scene needs from the part's mesh and writes them as scene entries. A guide the mesh does not carry is refused by name. Nothing is typed from a drawing. |
| **Model what a maker prints** | Rigid bodies; hinges, slides, lead screws, ball, cylindrical and universal joints; cords over pulleys, through fairleads and onto drums; helical, torsion, leaf and strut springs; gears, racks, worms, bevels and belts; cams, ratchets and latches as laws between joints; contacts with friction; stops and bumpers; motors, angle tables and velocity drives; magnets and air dampers; chains and closed loops. [docs/mechanisms.md](docs/mechanisms.md) lists each with the case that proves it. |
| **Watch the run** | `involve view` opens a run in the browser: 3-D playback with every part drawn as its mesh, springs and gears as the parts they are, the cords coloured by tension, every event on a timeline, a plot of any quantity, and a click on a part to read its numbers. Offline, from the one binary. |
| **Drive it from an agent** | `involve schema` prints the scene format as a JSON Schema, `involve limits` every bound and default. A scene that breaks a rule is refused with the field named, the bound and the fix; every failure has an exit status. `involve pack` makes a scene and its meshes one `.iscene`, `involve run` one `.isim`. The docs ship in the release folder. |
| **Trust the numbers** | Each mechanism is held to cases with known answers: a static equilibrium, a closed-form period, an energy balance. Every section of [docs/model.md](docs/model.md) ends with the test that proves it. A run on x86-64 Linux gives the same bytes every time; a scene written for an earlier release runs and means the same, or `involve migrate` rewrites it and says what it changed. |
| **Edit in VS Code** | The extension opens an `.isim` or `.iscene` in the viewer inside the editor and validates a `scene.json` against the schema as it is typed. |

## Download

[![Linux x86-64](https://img.shields.io/badge/Linux-x86__64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest/download/involve-linux-x86_64.tar.gz)
[![Linux arm64](https://img.shields.io/badge/Linux-arm64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest/download/involve-linux-arm64.tar.gz)
[![macOS](https://img.shields.io/badge/macOS-Apple_silicon-2ea44f?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest/download/involve-macos-arm64.tar.gz)
[![Windows](https://img.shields.io/badge/Windows-x86__64-2ea44f?style=for-the-badge&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest/download/involve-windows-x86_64.zip)

**Linux** (x86-64; on arm64 the archive is `involve-linux-arm64.tar.gz`)

```sh
curl -LO https://github.com/owls-on-wires/involve/releases/latest/download/involve-linux-x86_64.tar.gz
tar -xzf involve-linux-x86_64.tar.gz
involve-*/involve version
```

**macOS** (Apple silicon)

```sh
curl -LO https://github.com/owls-on-wires/involve/releases/latest/download/involve-macos-arm64.tar.gz
tar -xzf involve-macos-arm64.tar.gz
involve-*/involve version
```

**Windows** (PowerShell)

```powershell
curl.exe -LO https://github.com/owls-on-wires/involve/releases/latest/download/involve-windows-x86_64.zip
Expand-Archive involve-windows-x86_64.zip .
& (Resolve-Path .\involve-*\involve.exe) version
```

Each archive unpacks to one folder, `involve-<version>/`, holding the binary, this README, the documentation as `docs/` and the examples as `examples/`. [docs/install.md](docs/install.md) says the rest: what the folder holds, the platforms, the CPU the x86-64 binaries need, the checksums, putting `involve` on the PATH and building from source.

## Usage

```mermaid
flowchart LR
    subgraph parts["1. Parts"]
        direction TB
        a["frame.stl"]
        b["lever.stl"]
    end
    subgraph scene["2. Scene"]
        s["scene.json<br/>bodies, joints, cords,<br/>springs, motors, stops"]
    end
    subgraph run["3. Run"]
        r["involve run scene.json"]
    end
    subgraph out["4. Results"]
        direction TB
        o1["3-D playback"]
        o2["tensions and events"]
        o3["plots and CSV"]
    end
    a --> s
    b --> s
    s --> r
    r --> o1
    r --> o2
    r --> o3
```

**1. Parts.** STL files, exported from any CAD program.

**2. Scene.** One JSON file. This one is a lever on a hinge, driven by a motor, lifting a weight on a cord, with a stop where the lever's tip meets a pad on the frame. The frame and the lever are STL parts; each names its file and the guide on it that the stop uses. The guide entries come from `involve guides frame.stl`, not from typing. The file's top level lists the `bodies`, the `drives`, the `cords` and the `stops`, and its `scenario` the gravity, the duration and the frames a second; `involve migrate` rewrites a scene written for a release before 2.0.0 in this form ([docs/migrating.md](docs/migrating.md) names where each field went).

<details>
<summary>scene.json, the whole file</summary>

`docs/examples/4-lever/scene.json`, step 4 of the tutorial (`docs/building-scenes.md`):

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Frame",
   "kind": "fixed",
   "mesh": "frame.stl",
   "material": "default",
   "position": [
    0.0,
    0.0,
    0.0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "guides": [
    {
     "kind": "face",
     "name": "pad",
     "point": [
      0.175,
      0,
      0.1086603
     ],
     "normal": [
      0,
      0,
      -1
     ],
     "u": [
      1,
      0,
      0
     ],
     "u0": -0.025,
     "u1": 0.025,
     "v0": -0.015,
     "v1": 0.015
    }
   ]
  },
  {
   "name": "Lever",
   "kind": "hinge",
   "mesh": "lever.stl",
   "material": "default",
   "position": [
    0.0,
    0.0,
    0.0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.5,
   "com": [
    0.1,
    0,
    0
   ],
   "inertia": [
    [
     3.3e-05,
     0,
     0
    ],
    [
     0,
     0.00168,
     0
    ],
    [
     0,
     0,
     0.00168
    ]
   ],
   "axis": [
    0,
    1,
    0
   ],
   "guides": [
    {
     "kind": "face",
     "name": "tip",
     "point": [
      0.2,
      0,
      0.01
     ],
     "normal": [
      0,
      0,
      1
     ],
     "u": [
      1,
      0,
      0
     ],
     "u0": -0.02,
     "u1": 0,
     "v0": -0.01,
     "v1": 0.01
    }
   ]
  },
  {
   "name": "Weight",
   "kind": "slide",
   "material": "default",
   "position": [
    0.173205,
    0,
    -0.1
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.2,
   "axis": [
    0,
    0,
    -1
   ]
  }
 ],
 "drives": [
  {
   "body": "Lever",
   "type": "motor",
   "stall_torque": 1.5,
   "noload_speed": 6,
   "duty": [
    [
     0,
     -1
    ],
    [
     1,
     -1
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "cord",
   "EA": 2000,
   "diameter": 0.001,
   "damping": 0.004,
   "nodes": [
    {
     "type": "end",
     "body": "Lever",
     "point": [
      0.2,
      0,
      0
     ]
    },
    {
     "type": "end",
     "body": "Weight",
     "point": [
      0,
      0,
      0
     ]
    }
   ]
  }
 ],
 "stops": [
  {
   "body_a": "Frame",
   "face_a": "pad",
   "body_b": "Lever",
   "face_b": "tip"
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 1.0,
  "output_rate": 100
 },
 "mesh_deflection": 1e-06
}
```

</details>

**3. Run.**

```sh
$ involve run scene.json
design check not enforced: the scene does not set design_check (involve run --design, or check --design, runs it)
101 frames, 0 events, 10000 steps (0 halved, 14699 Newton iterations, 0 least-norm directions, 2 split), 0.06 s -> 4-lever.isim
```

One `.isim` file: the scene as it ran, every frame, every event and a summary.

**4. Results.**

```sh
involve view 4-lever.isim                              # the viewer, in your browser
involve export 4-lever.isim --table tension -o t.csv   # any table as CSV
```

## Index

Everything the repository and the release archives hold, for a reader or
an agent that needs the whole picture:

| Read | For |
|---|---|
| `involve help`, `involve help run`, `involve schema`, `involve limits` | the commands, each command's flags, the scene format as a JSON Schema, and every bound |
| [docs/install.md](docs/install.md) | the download: each platform's archive, what its folder holds, the CPU, the checksums, the PATH, building from source |
| [docs/building-scenes.md](docs/building-scenes.md) | the tutorial, from the smallest scene to a drum and a design check |
| [docs/examples/](docs/examples/) | the tutorial's scenes, each a folder with its meshes; packed into the release's `examples/` |
| [docs/scene-format.md](docs/scene-format.md) | the scene file, field by field, with every bound |
| [docs/mechanisms.md](docs/mechanisms.md) | what Involve models, by mechanism, with the cases that prove it |
| [docs/cli.md](docs/cli.md) | every command and flag |
| [docs/outputs.md](docs/outputs.md) | the files a run writes and what each column means |
| [docs/viewer.md](docs/viewer.md) | the viewer in the browser |
| [docs/model.md](docs/model.md) | what each part of a scene does when it runs, with its proofs |
| [clients/vscode/](clients/vscode/) | the VS Code extension |
| [CHANGELOG.md](CHANGELOG.md) | every release, newest first; each section is that release's notes |
| [ISSUES.md](ISSUES.md) | what a bug report and a feature request hold, the labels, and what happens after one is filed |
| [CONTRIBUTING.md](CONTRIBUTING.md) | that pull requests are not accepted, and where a report goes instead |
| [LICENSE](LICENSE), [NOTICE](NOTICE) | Apache License 2.0 |

## Feedback

Bug reports, feature requests and questions go through
[GitHub Issues](https://github.com/owls-on-wires/involve/issues).
[ISSUES.md](ISSUES.md) says what a report holds (the command, its output,
the smallest scene that shows it), what a feature request needs, the
labels, and what happens after one is filed. Anything else, mail to
<involve@mnty.sh>.

## License

Involve is released under the Apache License 2.0 (`LICENSE`, `NOTICE`).

<p align="center"><sub>Created by <a href="https://github.com/owls-on-wires">Chandler Freeman</a> · <a href="mailto:involve@mnty.sh">involve@mnty.sh</a></sub></p>
