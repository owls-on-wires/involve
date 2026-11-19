# Examples

Five small scenes, each one file (`.iscene`: the scene and its meshes),
and beside each its run (`.isim`: the scene and what the run wrote), so
the folder holds scenes and simulations. A run opens in the viewer without
running anything:

```
involve view examples/NAME.isim
```

Run a scene yourself with `involve run examples/NAME.iscene --force`: it
writes `examples/NAME.isim` beside it, replacing the shipped run with the
same run (the same bytes but for its wall time; without `--force` the run
is refused, exit 74, since the file is there, and `--out DIR` writes
elsewhere).

The runs are Involve's own output, written by one command,
`tools/run_examples.sh` in Involve's repository (it runs `involve run
NAME.iscene` in this folder for each scene), never by hand. A test there
fails when a run is not what the binary writes from its scene, ignoring
only the fields that name the writing binary or time the run:
`involve.json`'s `"involve"`, summary.md's wall time and route-check CPU,
trajectory.npz's meta `"involve"`; so a run moves only in a named change
by that command.

| File | Size | What it is | What a run shows |
|---|---|---|---|
| `capstan.iscene` | 1.2 KB | a cord over a fixed round post (r 10 mm, mu 0.3, 180 deg) between two masses on slides, 0.26 kg and 0.1 kg: the heavier is 1.01 x e^(mu theta) times the lighter, just past what friction holds | the heavier side sinks and the cord slips round the post, its tension 2.54 N on one side and about 1 N on the other: 51 frames, no events |
| `hang.iscene` | 1.0 KB | a 0.2 kg mass on a slide, hanging on a cord from a fixed point | the cord stretching to carry it: 61 frames, no events |
| `drum.iscene` | 47.8 KB | a drum paying a cord out along a helix of pitch 1.2 mm | the cord leaving the drum along its pitch: 91 frames, no events |
| `stop.iscene` | 1.6 KB | a slide falling onto a stop (two face guides, two small meshes) | the slide comes to rest on the stop: 41 frames, no events; `involve check` passes its start checks, and the design check warns of one implausible density |
| `faults.iscene` | 2.2 KB | a scene built to make every monitor fire | 41 frames and 6 events (a joint past its stop, a cord through a wall, a cord over its strength twice, a fold, an unwrap), listed in `summary.md` and in the viewer, on its track and in the View's Events; "Frame" under the view (or F) brings the chosen one into view, since each is a speck at the home view |

`involve unpack examples/NAME.iscene -o DIR` gives the scene as a
`scene.json` (with `involve.json`, the container's own manifest) and, for
a scene that has them (`stop`, `faults`), its meshes under `meshes/`: the
starting point for a scene of your own;
`docs/scene-format.md` is the format. `involve pack DIR -o NAME.iscene
--name NAME` makes the one file again; an example unpacked and packed
unchanged is the same bytes as the one shipped:

```
involve unpack examples/faults.iscene -o faults
involve pack faults -o faults.iscene --name faults
```
