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

Involve is a physics simulator for verifying a mechanism's design before it is printed or machined. It is built to run inside an agent's loop: the agent writes a scene, runs it, reads the result and changes the design.

![The Involve viewer on a tendon-driven gripper: the parts list at the left, the 3-D view of two fingers closing on a ball as a crank winds their tendons over a gear pair and a spool, and the run's events on the track below](.github/involve-demo.gif)

| | |
|---|---|
| **Models** | Rigid bodies; slides, hinges and lead screws; cords, pulleys and drums; springs; gears and belts; cams, latches and ratchets; contacts and friction; stops; motors. |
| **Guides from STL** | `involve guides` fits a part's faces, cylinders, bores and edges from its mesh and writes them as scene entries. The geometry is generated, not typed. |
| **Checks before it runs** | `involve check` judges a scene without running it: the start checks and the design check. A scene that breaks a rule is refused with the field named, the bound and the fix. |
| **One file in, one file out** | `involve pack` makes a scene and its meshes one `.iscene`; `involve run` writes one `.isim` with every frame, every event and a summary. `involve export` writes any table of it as CSV. |
| **Proven** | Each mechanism is documented with the cases that prove it: a static equilibrium, a closed-form period, an energy balance. Every section of [docs/model.md](docs/model.md) ends with the test that holds it. |
| **Stable** | A scene written for an earlier release runs and means the same, or `involve migrate` rewrites it into the current form and says what it changed. A run on x86-64 Linux gives the same bytes every time; the other platforms are held to tolerances. |
| **VS Code extension** | Opens an `.isim` or `.iscene` in the viewer inside the editor, and validates a `scene.json` against the schema as it is typed. |
| **Built for agents** | `involve schema` prints the scene format as a JSON Schema, `involve limits` every bound and default, `involve help` every command. The docs ship with every release and every failure has an exit status. |
| **Built for humans** | `involve view` opens the run in your browser: the parts list, 3-D playback, the cords coloured by tension, every event on a timeline. A tutorial takes you from the smallest scene to a design check. |

## Download

[![Linux x86-64](https://img.shields.io/badge/Linux-x86__64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![Linux arm64](https://img.shields.io/badge/Linux-arm64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-Apple_silicon-2ea44f?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x86__64-2ea44f?style=for-the-badge&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)

Involve is a single static binary. Each release also carries the documentation (`involve-<version>-docs.tar.gz`) and the examples, each a scene in one file to run and view (`involve-<version>-examples.tar.gz`, its README `docs/examples.md`).

**Linux** (x86-64; for arm64 use `aarch64-unknown-linux-gnu`)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.27.0-x86_64-unknown-linux-gnu
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.27.0-docs.tar.gz
chmod +x involve-1.27.0-x86_64-unknown-linux-gnu && mv involve-1.27.0-x86_64-unknown-linux-gnu involve
tar -xzf involve-1.27.0-docs.tar.gz
./involve version
```

**macOS** (Apple silicon)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.27.0-aarch64-apple-darwin
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.27.0-docs.tar.gz
chmod +x involve-1.27.0-aarch64-apple-darwin && mv involve-1.27.0-aarch64-apple-darwin involve
tar -xzf involve-1.27.0-docs.tar.gz
./involve version
```

**Windows** (PowerShell)

```powershell
curl.exe -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.27.0-x86_64-pc-windows-msvc.exe
curl.exe -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.27.0-docs.tar.gz
Move-Item involve-1.27.0-x86_64-pc-windows-msvc.exe involve.exe
tar -xzf involve-1.27.0-docs.tar.gz
.\involve.exe version
```

`SHA256SUMS` on the release page covers every file. The x86-64 binaries need a CPU from 2013 or later (AVX2 and FMA); on an older one the binary says so and prints the build command for it.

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
| [docs/building-scenes.md](docs/building-scenes.md) | the tutorial, from the smallest scene to a drum and a design check |
| [docs/examples/](docs/examples/) | the tutorial's scenes, each a folder with its meshes; packed as `involve-<version>-examples.tar.gz` |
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
