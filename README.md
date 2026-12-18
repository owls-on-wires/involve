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

Involve is a single static binary. Each release also carries the documentation (`involve-<version>-docs.tar.gz`) and the examples with their runs (`involve-<version>-examples.tar.gz`).

**Linux** (x86-64; for arm64 use `aarch64-unknown-linux-gnu`)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-x86_64-unknown-linux-gnu
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
chmod +x involve-1.26.0-x86_64-unknown-linux-gnu && mv involve-1.26.0-x86_64-unknown-linux-gnu involve
tar -xzf involve-1.26.0-docs.tar.gz
./involve version
```

**macOS** (Apple silicon)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-aarch64-apple-darwin
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
chmod +x involve-1.26.0-aarch64-apple-darwin && mv involve-1.26.0-aarch64-apple-darwin involve
tar -xzf involve-1.26.0-docs.tar.gz
./involve version
```

**Windows** (PowerShell)

```powershell
curl.exe -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-x86_64-pc-windows-msvc.exe
curl.exe -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
Move-Item involve-1.26.0-x86_64-pc-windows-msvc.exe involve.exe
tar -xzf involve-1.26.0-docs.tar.gz
.\involve.exe version
```

`SHA256SUMS` on the release page covers every file.

The x86-64 binaries need a CPU from 2013 or later (AVX2 and FMA); on an older one the binary says so and prints the build command for it.

## The Flow

```mermaid
flowchart LR
    subgraph parts["1. Parts"]
        direction TB
        a["drum.stl"]
        b["lever.stl"]
        c["pawl.stl"]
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
    c --> s
    s --> r
    r --> o1
    r --> o2
    r --> o3
```

**1. Parts.** STL files, exported from any CAD program.

**2. Scene.** One JSON file. This one hangs a weight from a hook on a cord:

```json
{
  "involve_scene": 3,
  "bodies": [
    {"name": "Hook", "kind": "fixed"},
    {"name": "Weight", "kind": "slide", "position": [0, 0, -0.4],
     "axis": [0, 0, -1], "mass": 0.5}
  ],
  "scenario": {"duration": 0.5, "output_rate": 100},
  "solver": {"mode": "tendon"},
  "tendons": {
    "cables": [
      {"name": "cord", "EA": 2000, "diameter": 0.001, "damping": 0.004,
       "nodes": [
         {"type": "end", "body": "Hook", "point": [0, 0, 0]},
         {"type": "end", "body": "Weight", "point": [0, 0, 0]}
       ]}
    ]
  }
}
```

A body with a mesh names its STL file and gets its guides fitted from it. `involve schema` prints the whole format as a JSON Schema, and a scene that breaks a rule is refused with the field named.

**3. Run.**

```sh
involve run scene.json
```

```
51 frames, 0 events, 5000 steps (0 halved, 9998 Newton iterations, 0 least-norm directions), 0.03 s -> 1-hang/1-hang.isim
```

The run writes one `.isim` file: the scene as it ran, every frame, every event and a summary.

**4. Results.**

```sh
involve view 1-hang.isim                              # the viewer, in your browser
involve export 1-hang.isim --table tension -o t.csv   # any table as CSV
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

## Limitations

- Parts are rigid: no bending, fluids or heat
- Meshes come from your CAD program as STL; Involve builds no geometry
- The solver runs on the CPU, not a GPU
- The viewer serves your own files on your own machine: no account, no network, no telemetry

## Bug reports and feature requests

Both go through GitHub Issues. `ISSUES.md` says what a report holds (the command, its output, the smallest scene that shows it) and what a feature request needs, with the labels and what happens after.

## License

Involve is released under the Apache License 2.0 (`LICENSE`, `NOTICE`).

Created by Chandler Freeman <involve@mnty.sh> (https://github.com/owls-on-wires).
