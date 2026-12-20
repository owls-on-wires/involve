# Involve

**Design verification for agents.**

![The Involve viewer on a telescoping mechanism: the parts list, the 3-D view with the cord wound on its drum, and the drum's reaction moment plotted over the run](.github/involve-demo.png)

Involve is a physics simulator that your agent can use to verify mechanism designs. It supports the following types of components:

- Rigid bodies
- Slides, hinges and lead screws
- Cables, pulleys and drums
- Springs
- Gears and belts
- Cams, latches and ratchets
- Contacts and friction
- Stops
- Motors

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

`SHA256SUMS` on the release page covers every file.

The x86-64 binaries need a CPU from 2013 or later (AVX2 and FMA); on an older one the binary says so and prints the build command for it.

## The Flow

```mermaid
flowchart LR
    subgraph parts["1. Parts"]
        direction TB
        a["frame.stl"]
        b["lever.stl"]
    end
    subgraph scene["2. Scene"]
        s["scene.json<br/>bodies, joints, cables,<br/>springs, motors, stops"]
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

**2. Scene.** One JSON file. This one is a lever on a hinge, driven by a motor, lifting a weight on a cord, with a stop where the lever's tip meets a pad on the frame. The frame and the lever are STL parts; each names its file and the guide on it that the stop uses:

```json
{
  "involve_scene": 3,
  "mesh_deflection": 1e-6,

  "bodies": [
    {
      "name": "Frame",
      "kind": "fixed",
      "mesh": "frame.stl",
      "guides": [
        {
          "kind": "face",
          "name": "pad",
          "point": [0.175, 0, 0.1086603],
          "normal": [0, 0, -1],
          "u": [1, 0, 0],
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
      "axis": [0, 1, 0],
      "mass": 0.5,
      "com": [0.1, 0, 0],
      "inertia": [[3.3e-5, 0, 0], [0, 0.00168, 0], [0, 0, 0.00168]],
      "guides": [
        {
          "kind": "face",
          "name": "tip",
          "point": [0.2, 0, 0.01],
          "normal": [0, 0, 1],
          "u": [1, 0, 0],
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
      "position": [0.173205, 0, -0.1],
      "axis": [0, 0, -1],
      "mass": 0.2
    }
  ],

  "drives": [
    {
      "body": "Lever",
      "type": "motor",
      "stall_torque": 1.5,
      "noload_speed": 6,
      "duty": [[0, -1], [1, -1]]
    }
  ],

  "scenario": {
    "duration": 1.0,
    "output_rate": 100,
    "stops": [
      {"body_a": "Frame", "face_a": "pad", "body_b": "Lever", "face_b": "tip"}
    ]
  },

  "solver": {"mode": "tendon"},

  "tendons": {
    "cables": [
      {
        "name": "cord",
        "EA": 2000,
        "diameter": 0.001,
        "damping": 0.004,
        "nodes": [
          {"type": "end", "body": "Lever", "point": [0.2, 0, 0]},
          {"type": "end", "body": "Weight", "point": [0, 0, 0]}
        ]
      }
    ]
  }
}
```

`involve guides` fits a part's faces, cylinders, bores and edges from its STL, so the guide entries are generated, not typed. `involve schema` prints the whole format as a JSON Schema, and a scene that breaks a rule is refused with the field named.

**3. Run.**

```sh
involve run scene.json
```

```
101 frames, 0 events, 10000 steps (0 halved, 14699 Newton iterations, 0 least-norm directions, 2 split), 0.05 s -> 4-lever/4-lever.isim
```

The run writes one `.isim` file: the scene as it ran, every frame, every event and a summary.

**4. Results.**

```sh
involve view 4-lever.isim                              # the viewer, in your browser
involve export 4-lever.isim --table tension -o t.csv   # any table as CSV
```

## Quick start

The binary explains itself: `involve help`, `involve help run`, `involve schema`, `involve limits`. The documentation ships with every release and lives in [docs/](docs/README.md):

| Read | For |
|---|---|
| [docs/building-scenes.md](docs/building-scenes.md) | the tutorial, from the smallest scene to a drum and a design check |
| [docs/examples/](docs/examples/) | the tutorial's scenes, each a folder with its meshes |
| [docs/scene-format.md](docs/scene-format.md) | the scene file, field by field, with every bound |
| [docs/mechanisms.md](docs/mechanisms.md) | what Involve models, by mechanism, with the cases that prove it |
| [docs/cli.md](docs/cli.md) | every command and flag |
| [docs/outputs.md](docs/outputs.md) | the files a run writes and what each column means |
| [docs/viewer.md](docs/viewer.md) | the viewer in the browser |
| [docs/model.md](docs/model.md) | what each part of a scene does when it runs, with its proofs |

## The repository

| Folder | What it holds |
|---|---|
| `crates/` | the Rust workspace: the scene format, the geometry, the model and its step, the checks, the outputs, the viewer's server, the containers, the command line, the binary, the golden digests' writer |
| `ui/` | the viewer, the web app the binary serves |
| `clients/` | the VS Code extension (`clients/vscode/`) |
| `docs/` | the documentation and the tutorial's scenes (`docs/examples/`), shipped as the docs asset |
| `tests/` | what the tests read: the ladder's cases, the design check's fixtures, the golden runs and the smoke subset (`tests/README.md`) |
| `fuzz/` | the fuzz targets and their corpus (`fuzz/README.md`) |
| `tools/` | the release, packing, reference-set, fuzzing and profiling scripts |
| `nix/` | the static Linux release toolchains |
| `vendor/` | crates patched in place (`vendor/README.md`) |

`CONTRIBUTING.md`'s "Layout" names every entry, crate by crate.

## Bug reports and feature requests

Both go through GitHub Issues. `ISSUES.md` says what a report holds (the command, its output, the smallest scene that shows it) and what a feature request needs, with the labels and what happens after.

## License

Involve is released under the Apache License 2.0 (`LICENSE`, `NOTICE`).

Created by Chandler Freeman.

Mail to <involve@mnty.sh>.
