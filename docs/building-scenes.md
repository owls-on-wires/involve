# Building scenes

A tutorial in eight steps, from a weight on a cord to a scene with a
mesh, a guide and the design check. Each step is a complete scene in
`examples/` (this folder's `examples/<n>-<name>/scene.json`) that you
can check, run and look at, with the numbers its run gives and how to
predict them by hand. Then how to write a scene that reads as the
mechanism's parts, with a checklist before it is packed; recipes for the
mechanisms makers ask for, one of them (a counterweight) a whole example
of its own; how to read a scene and its run back; and the questions that
take a sketch to a scene's fields.

`scene-format.md` lists every field; `model.md` says what each does when
the scene runs. This page applies them: where it says why a number comes
out as it does, the rule is `model.md`'s. Every scene below is the file
it names, and a test in Involve's fast tier checks it, runs it and holds
each number this page states to the run's outputs, within the tolerance
the page gives (each example's `claims.json` holds the same numbers and
the words they are stated in).

## What every scene needs

A scene that `involve run` can run has:

- `"involve_scene": 19`;
- `bodies`, at least one. A body without a `kind` is `fixed`;
- `cords`, each with `name`, `EA` (N), `diameter` (m) and `nodes`: an
  `end` or a `drum` first and last, `via` or `wrap` nodes between. Every node names its
  `body`, and its `point` is in that body's frame. A scene may have no
  cord: `cords` empty or left out reads when the scene has a drive or
  another element (a joint entry, a spring, a coupling, a pin, a slot, a
  law, a force law, a stop, a contact or a load), so a driven arm with
  nothing attached is a scene (`tests/cases/cordless_driven_arm`) and
  needs no stay. Bodies alone, nothing driving, joining or loading them,
  are refused by name, exit 65, by `check`, `run` and `pack` alike (`pack
  --no-check` too), whose reader stops it before the model and the start
  checks see it (`cords: expected a cord, a drive or another element (a
  scene of bodies alone has nothing to run); found []; adjust: ...`). A
  run with no cord writes its
  cord tables empty and says so in summary.md (`outputs.md`).

Everything else has a default (`scene-format.md` gives each). Units are
SI (m, kg, s, N, rad); gravity points down, along -z, unless
`scenario.gravity` says otherwise; the run lasts `scenario.duration` and
writes `scenario.output_rate` frames a second. Each step below leaves out
what it does not need.

Every joint's coordinate `q` is zero where the scene draws the body.
That is the rule to keep in mind when you place bodies: write each body
where it is at the start, and its `q` counts from there.

## Checking and running a step

A scene's assets are one folder: the scene file and the meshes it names
(each step below is one, `docs/examples/<n>-<name>/`). From the folder
that holds `docs/` (any folder works; the paths are then yours), pack it,
run it, look at it and read a number out of it:

```
involve pack docs/examples/1-hang -o hang.iscene
involve run hang.iscene
involve view hang.isim
involve export hang.isim --table tension -o hang.csv
```

`involve pack` reads the scene and every mesh it names, makes the start
checks and the design check and prints their report on stderr (the lines
`involve check` prints), then writes `hang.iscene`, one file holding the
scene and its meshes: the file to keep, send or report a fault with. A
start-check event refuses the pack (exit status 2, no file); the design
check's findings refuse it only when the check is enforced (`--design`,
or the scene's `design_check: true`, step 7). `involve run hang.iscene`
writes `hang.isim` beside it: the scene as it ran and the four files
`outputs.md` describes, `trajectory.npz`, `tendon.npz`, `events.csv`,
`summary.md`. `involve view` opens the run in the browser.
`involve export` writes one table of the run as CSV (here each cord
segment's tension, a row a frame), which a spreadsheet opens.

While you write a scene, the loose folder is its authoring form: check
it and run it as it is, and unpack a packed file back into one.

```
involve check docs/examples/1-hang/scene.json
involve run docs/examples/1-hang/scene.json --out hang-run
involve unpack hang.isim -o hang
```

`involve check` makes the start checks and prints the design check's
findings; it changes nothing. `involve run --out DIR` writes the four
files loose into a new folder, and beside them `DIR/1-hang.isim` holding
the scene as run and the same four files (`--no-pack`: the four files
alone). Without `--out`, a loose scene runs into one `.isim` in its
folder, named as `involve pack` names it
(`docs/examples/1-hang/scene.json` into
`docs/examples/1-hang/1-hang.isim`), and a second run is refused until
that file is moved or `--force` is given. `involve unpack` writes every
member of an `.iscene` or `.isim` into a new folder, byte for byte: the
`scene.json` to edit, its meshes and, from an `.isim`, the run's files.

Each step states its numbers as quantities of the run's outputs, in a
short notation that the examples' `claims.json` files use too, and that
`involve export` reads (`--table tension --columns cord:0` is the column
`tension[cord:0]`; `--frames 50` the frame 50):

- `tension[cord:0]@last` is `tendon.npz`'s array `tension`, its column
  named `cord:0` (the names are in `tendon.npz`'s `meta`: `segments` for
  `tension`, `dofs` for `q`, `v` and `drive`, `inner_nodes` for `s` and
  `slide`, `nodes` for `theta`, `drums` for `wound`, `stops` for
  `stop_gap` and `stop_force`, `friction` for `friction`), at the last
  frame. `@first` is the first frame, `@t=0.4` the frame at 0.4 s.
- `angle[Lever]`, `X[Fore.x]` and `x[cord:0.y]` are `trajectory.npz`'s:
  a body's hinge angle, the x of a body's centre of mass in the world,
  the y of a cord's first point as drawn (`x[cord:K.y]` is its point K).
- `max(q[Weight])` is the largest value over every frame.

`involve export` writes any of these tables as CSV, no other program
needed (`cli.md`, `involve export`); any program that reads NumPy's
`.npz` files reads them too. `outputs.md` gives every array's shape and
unit.

## Step 1: a weight on a cord

The sketch: a 0.5 kg weight hangs from a hook on a cord 0.4 m long. How
far does the cord stretch, and what does it carry?

The fields: a `fixed` body for the hook; a `slide` body for the weight,
its `axis` straight down so that `q` is how far it has dropped (a slide
cannot swing, which is what a weight on a plumb cord does); its `mass`.
One cord from an `end` on the hook to an `end` on the weight, each
`point` at its body's origin. `EA` is the cord's stiffness (N: the
tension it would carry at a strain of 1); `damping` (s) lets it settle,
whether the cord stays taut, goes slack for a moment, or is laid with
`slack` and catches a load (steps 2 and 3, the counterweight recipe);
without it a cord rings.

`examples/1-hang/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Hook",
   "kind": "fixed",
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
   ]
  },
  {
   "name": "Weight",
   "kind": "slide",
   "material": "default",
   "position": [
    0,
    0,
    -0.4
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.5,
   "axis": [
    0,
    0,
    -1
   ]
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
     "body": "Hook",
     "point": [
      0,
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
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 0.5,
  "output_rate": 100
 }
}
```

The cord is laid at rest: its rest length is its length as drawn, 0.4 m,
so at the start it is just taut and carries nothing (`model.md`,
"Cords"). The weight falls until the cord's stretch carries it. At rest
the tension is the weight, and the stretch is the tension over the
stiffness, tension = `EA` x strain:

- At rest the cord carries the weight, m g = 0.5 x 9.81 = 4.905 N,
  within 0.001 N (`tension[cord:0]@last`),
- and the weight hangs m g L / EA = 4.905 x 0.4 / 2000 = 0.000981 m
  below where it was drawn, within 0.000001 m (`q[Weight]@last`).

The weight is dropped onto a cord that carries nothing yet, so it
overshoots and rings. The cord is a spring of k = EA / L = 5000 N/m
under 0.5 kg, ringing at w = sqrt(k / m) = 100 rad/s; its `damping` c
gives a damping ratio z = c w / 2 = 0.004 x 100 / 2 = 0.2, and a damped
spring released from rest overshoots its rest point by e^(-pi z /
sqrt(1 - z^2)) = 0.5266 of the way. On the way it drops past that to
1.5266 x 0.000981 = 0.001498 m, within 0.00005 m (`max(q[Weight])`).
The run gives a little less: the step is implicit and takes a little of
every swing's energy (`model.md`, "The step"); halve
`solver.step` and the run comes nearer the hand's number.

## Step 2: a slide on an incline, with friction

The sketch: a 0.5 kg block on a 30 degree slope, mu 0.2 between the
block and the slope, pulled up the slope by a cord over a pulley at the
top to a 0.4 kg weight hanging free. Does the block go up, and how fast?

The fields: the block is a `slide` whose `axis` is up the slope, (cos
30, 0, sin 30) = (0.866025, 0, 0.5); the hanging weight a `slide`
straight down. The slope's friction is the block's joint's, given in
`joints` as `{"body": "Block", "mu": 0.2}`: with no `parent`
the coefficient acts against the world (`model.md`, "Friction at a
joint"). The friction table plays no part here; the pulley has no
friction because no pair in the table names the cord's material and the
pulley's (both "default"). The pulley is a `wrap` on a fixed body: a
circle of `radius` 0.02 m (the cord's centre line) about `axis` (0, 1,
0).

`examples/2-incline/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Pulley",
   "kind": "fixed",
   "material": "default",
   "position": [
    0.35641,
    0,
    0.182679
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ]
  },
  {
   "name": "Block",
   "kind": "slide",
   "material": "default",
   "position": [
    0,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.5,
   "axis": [
    0.866025,
    0,
    0.5
   ]
  },
  {
   "name": "Weight",
   "kind": "slide",
   "material": "default",
   "position": [
    0.37641,
    0,
    -0.117321
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.4,
   "axis": [
    0,
    0,
    -1
   ]
  }
 ],
 "cords": [
  {
   "name": "cord",
   "EA": 5000,
   "diameter": 0.001,
   "damping": 0.004,
   "nodes": [
    {
     "type": "end",
     "body": "Block",
     "point": [
      0,
      0,
      0
     ]
    },
    {
     "type": "wrap",
     "body": "Pulley",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.02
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
 "joints": [
  {
   "body": "Block",
   "mu": 0.2
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 0.8,
  "output_rate": 100
 }
}
```

Check it and run it:

```
involve check docs/examples/2-incline/scene.json
involve run docs/examples/2-incline/scene.json --out incline-run
```

Where the pulley sits: the cord must leave the block along the slope,
or its pull would press the block into the slope or lift it off, and
change the friction. A wrap's spans meet its circle on tangents, so the
circle must touch the line up the slope through the block's `end`. With
u = (0.866025, 0, 0.5) up the slope and n = (-0.5, 0, 0.866025) out of
it, the pulley's centre is 0.4 m up the line and one radius below it:
0.4 u - 0.02 n = (0.35641, 0, 0.182679). The weight hangs from the
pulley's far side, x = 0.35641 + 0.02 = 0.37641, 0.3 m below its
centre. The cord turns positively about the wrap's `axis` from the
route's first node to its last (`model.md`, "wrap"): about +y that takes
it from the block over the top of the pulley and down to the weight. Its
turn there, `theta`, is 90 + 30 = 120 degrees.

Check the side before trusting the numbers: a wrap on the wrong side is
not an error the run can see. Written about (0, -1, 0), the wrap takes
the cord round the pulley's far side, crossing itself, and the run
cannot see it: `involve run` finishes with no event. The design check
does: `involve check --design` WARNs in its `wrap_angle` class, the
wrap's arc 253.35 deg against the 120.00 deg its neighbours' bend
implies, and names the axis's sign as the fix (run in a copy of the
example's folder, the axis reversed):

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 0 refuse, 1 warn, 0 noted (17 poses)
  level   class       region          t (s)  reason
  WARN    wrap_angle  cord/node 1    0.0000  the wrap's arc is 253.35 deg, 133.35 deg more than the 120.00 deg its neighbours' bend implies (past 1.00 deg): the cord goes round the far side and crosses itself between its tangent points
          -> reverse the sign of the wrap's axis: the cord turns positively about it, so its sign picks the side
  note: stroke: rest and 16 poses over 0 - 0.8 s; drives: none (every joint held at rest)
```

A WARN does not stop a run, so read the check's report. Its `theta`
gives it away too. On the side drawn, the wrap's
`theta` at the first frame is the turn drawn, 120 degrees = 2.0944 rad
within 0.0001 rad
(`theta[cord:1:wrap:Pulley]@first`); round the far side it comes out
larger (`model.md`, "wrap"). `involve view` shows it too: the cord is
drawn as the run lays it, crossed over the pulley.

The hand calculation: the weight pulls m2 g = 3.924 N; the slope takes
m1 g sin 30 = 2.4525 N; the friction is at most mu times the normal
force m1 g cos 30 = 4.2479 N, 0.8496 N, against the motion (the cord,
along the slope, adds nothing across it). So the pair moves, the block
up, at a = g (m2 - m1 sin 30 - mu m1 cos 30) / (m1 + m2) = 0.6910 m/s^2.
The cord is laid at rest, so the first moments of the run go into
stretching it; after that the motion is steady, so the run is read late:

- the block's acceleration up the slope, read from its speed between
  0.4 s and 0.8 s, is 0.6910 m/s^2, within 0.001 m/s^2 (`(v[Block]@last
  - v[Block]@t=0.4) / 0.4`).
- The cord carries m2 (g - a) = 0.4 x (9.81 - 0.6910) = 3.6476 N,
  within 0.001 N (`tension[cord:0]@last`), and
- the slide's friction is -mu m1 g cos 30 = -0.8496 N, within 0.0001 N
  (`friction[Block|]@last`: the row `Block|` is the block against the
  world, negative against a positive motion).

A slack cord over the pulley. With `"slack": 0.02` added to the cord,
the weight falls free and the block slides back down the slope until
the cord comes taut on one side of the pulley first; with its `damping`
the cord catches the pair, and the motion settles to the one the cord
laid at rest gives: the block's acceleration up the slope from 0.4 s,
0.6910 m/s^2 within 0.001 m/s^2, and the cord's m2 (g - a) = 3.6476 N,
within 0.001 N. With the same `slack` and no `damping`, the cord catches
the pair and the run goes to its end, exit 0, but the pair bounces on
the cord to the end of the run. A damped cord caught one segment first
over a `via` or a `wrap` pulls cord over the node from the slack side
until both sides carry the load (`model.md`, "Cords"); a cord laid
taut, as in every other step here, keeps its `damping` the same way.

## Step 3: a cord over a post (the capstan law)

The sketch: two posts, each with a cord over it and a weight on each
side, 0.2 kg on the left (the load) and 0.1 kg on the right (the tail).
One post is rough (mu 0.3 with the cord), the other smooth (mu 0.1).
Which holds?

The fields: each post is a `fixed` body with a `material`; the friction
table `friction` gives each pair of materials its coefficient. A `wrap`
node's friction is the table's for the cord's `material` and the node's
(its body's when the node gives none). The weights are `slide` bodies
straight down, the wrap's radius (0.01 m) either side of the post's
axis, so the cords hang straight and wrap exactly half a turn, theta =
pi.

Each cord is laid at the tensions it will carry, a `pretension` list
with one tension for each segment in route order, the load's side first
(`model.md`, "Cords"): the holding cord at its two weights, [1.962,
0.981] N, and the slipping cord at the tensions it slips at, [1.5946,
1.1647] N (worked out below). So the run starts in the state the hand
calculation describes, with no drop onto the cords first.

`examples/3-capstan/scene.json`:

```json
{
 "involve_scene": 19,
 "friction": [
  [
   "cord",
   "rough",
   0.3
  ],
  [
   "cord",
   "smooth",
   0.1
  ]
 ],
 "bodies": [
  {
   "name": "Rough",
   "kind": "fixed",
   "material": "rough",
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
   ]
  },
  {
   "name": "Smooth",
   "kind": "fixed",
   "material": "smooth",
   "position": [
    0.2,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ]
  },
  {
   "name": "LoadA",
   "kind": "slide",
   "material": "default",
   "position": [
    -0.01,
    0,
    -0.2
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
  },
  {
   "name": "TailA",
   "kind": "slide",
   "material": "default",
   "position": [
    0.01,
    0,
    -0.2
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "axis": [
    0,
    0,
    -1
   ]
  },
  {
   "name": "LoadB",
   "kind": "slide",
   "material": "default",
   "position": [
    0.19,
    0,
    -0.2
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
  },
  {
   "name": "TailB",
   "kind": "slide",
   "material": "default",
   "position": [
    0.21,
    0,
    -0.2
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "axis": [
    0,
    0,
    -1
   ]
  }
 ],
 "cords": [
  {
   "name": "holds",
   "EA": 2000,
   "diameter": 0.001,
   "material": "cord",
   "damping": 0.004,
   "pretension": [
    1.962,
    0.981
   ],
   "nodes": [
    {
     "type": "end",
     "body": "LoadA",
     "point": [
      0,
      0,
      0
     ]
    },
    {
     "type": "wrap",
     "body": "Rough",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.01
    },
    {
     "type": "end",
     "body": "TailA",
     "point": [
      0,
      0,
      0
     ]
    }
   ]
  },
  {
   "name": "slips",
   "EA": 2000,
   "diameter": 0.001,
   "material": "cord",
   "damping": 0.004,
   "pretension": [
    1.5946,
    1.1647
   ],
   "nodes": [
    {
     "type": "end",
     "body": "LoadB",
     "point": [
      0,
      0,
      0
     ]
    },
    {
     "type": "wrap",
     "body": "Smooth",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.01
    },
    {
     "type": "end",
     "body": "TailB",
     "point": [
      0,
      0,
      0
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 0.3,
  "output_rate": 100
 }
}
```

Check it and run it:

```
involve check docs/examples/3-capstan/scene.json
involve run docs/examples/3-capstan/scene.json --out capstan-run
```

The capstan law (`model.md`, "Friction at a node"): a wrap holds while
each side's tension is at most e^(mu theta) times the other's; past
that the cord slides toward the higher tension, and the higher is
e^(mu theta) times the lower. Here the load side needs twice the tail
side. On the rough post e^(0.3 pi) = 2.566, more than 2: it holds. On
the smooth post e^(0.1 pi) = 1.36911, less than 2: it slips.

- On the rough post nothing slides: the cord's `slide` there stays 0,
  within 0.000000001 m (`slide[holds:1]@last`),
- and each side carries its own weight, the load's 0.2 x 9.81 = 1.962 N
  within 0.0001 N (`tension[holds:0]@last`) and the tail's 0.981 N
  within 0.0001 N (`tension[holds:1]@last`).
- On the smooth post the load side carries e^(mu theta) = 1.36911 times
  the tail side, within 0.00001 (`tension[slips:0]@last /
  tension[slips:1]@last`); the wrap's `theta` is pi, 3.14159 within
  0.00001 rad (`theta[slips:1:wrap:Smooth]@last`).

With M the load and m the tail, M g - T1 = M a, T2 - m g = m a and T1 =
e T2 (e = e^(mu theta)). For a cord that does not stretch the load falls
at a = g (M - m e) / (M + m e) = 1.8370 m/s^2, and the cord carries T2 =
m (g + a) = 1.1647 N on the tail's side and T1 = e T2 = 1.5946 N on the
load's: the slipping cord's `pretension`.

That formula is the limit of a cord that does not stretch. The model's
cord stretches by e1 = T1 / `EA` = 0.000797 on the load's side and e2 =
T2 / `EA` = 0.000582 on the tail's, and cord sliding over the post
keeps its strain, so the load moves k = (1 + e1) / (1 + e2) = 1.000215
times as fast as the tail (`model.md`, "Friction at a node"). With k
the tail rises at a2 = g (M - m e) / (M k + m e) and the load falls at
k a2, and the formula's 1.8370 lies between the two:

- the load falls at k a2 = 1.83716 m/s^2, read from its speed between
  0.15 s and 0.3 s, within 0.00001 m/s^2 (`(v[LoadB]@last -
  v[LoadB]@t=0.15) / 0.15`),
- and the tail rises at a2 = 1.83677 m/s^2, within 0.00001 m/s^2
  (`(v[TailB]@t=0.15 - v[TailB]@last) / 0.15`: its axis is down, so
  rising is negative).

On the smooth post the cord runs toward the load, the route's first
node, so its `slide` grows positive (`model.md`, "Nodes"). The wrap's
`axis` decides which way round the post the cord goes: written (0, -1,
0), the cords would pass under the posts, crossed, with nothing to say
so but `theta` (step 2 says how to check).

Laid at rest instead, without a `pretension`, each weight drops onto its
cord at the start and the cord rings until its `damping` settles it. A
capstan with room to spare does not notice; one held near its limit
slips while the cord takes up the drop. With the load on the rough post
made 0.24 kg (2.4 times the tail, 0.94 of e^(0.3 pi)) and its cord laid
at its two tensions, [2.3544, 0.981] N, nothing slides: `slide` stays 0
within 0.000000001 m. The same load with its cord laid at rest slides
0.000116 m, within 0.000005 m, before it holds. So lay a capstan near its
limit at its tensions, or allow for that slip.

Run for longer, the slipping tail is drawn up to its post. Its slide
passes beside the post, grazing it, so the tail goes on up past the
post's level and the cord pulls it back. With `--duration 8` the run
takes its 8 s, exit 0, with no event: the tail, drawn up past the post's
level, falls back, the damped cord catches it, and by 1 s it rests in
the crook of the post: at the last frame the tail's segment is 0.0111 m
long, within 0.0002 m, and the load hangs at rest on its cord, 0.2 x
9.81 = 1.962 N within 0.0001 N. Without the slipping cord's `damping`,
with `--duration 8` the run takes its 8 s, the tail rising and falling
past its post. With the tail's slide
moved under the post (its `position` x 0.205, inside the post's radius)
and `--duration 8`, the tail runs into the post and the run stops at t =
0.4579 s, exit 1, with "cord slips's segment 1 ran out at node 1 (the
wrap on Smooth)" and the event `route_run_out` (`model.md`, "A segment
that runs out").

## Step 4: a hinge with a drive and a stop

The sketch: a lever 200 mm long and 20 mm square, 0.5 kg, on a pin at
its near end, lifted by a motor until its far corner meets a pad above
it, 30 degrees up. A 0.2 kg weight hangs from its tip on a cord. What
does the pad carry?

The fields: the lever is a `hinge` about (0, 1, 0) through its
`position` (here the origin, on the pin). A hinge needs something to
move: its `mass` at a `com` off the axis, and an `inertia` (about the
centre of mass, in the body's frame; for a bar m (a^2 + b^2) / 12 about
each axis across it). The drive is a `motor`: `stall_torque` (N m) at
standstill and full duty, `noload_speed` (rad/s), a `duty` table whose
sign is the way it turns. A hinge about +y turns +x toward -z as `q`
grows (`model.md`, "Bodies and their joints"), so lifting the lever is
negative `q`, and the duty is -1.

A stop is two `face` guides, one on each body, named in
`stops`. The solver takes face a as a whole plane and face b as
its `point` alone (`model.md`, "Stops"), so face a goes on the fixed
part, or the larger of the two (here the frame's pad), and face b on the
moving one, its point where it touches (the lever's top far corner). A
stop above a cord must sit beside the cord's line, not on it, or the
cord runs through its mesh (the counterweight recipe shows one). Guides
lie on their body's mesh (the start checks hold them to it), so this
step has two small meshes, `frame.stl` and `lever.stl`, beside the
scene, made by `examples/4-lever/make_meshes.py` (Python, standard
library only), and the scene gives `mesh_deflection`, the deflection the
meshes were made at (the boxes are exact, so any small value; step 8
says more about meshes and guides).

`examples/4-lever/scene.json`:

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

Check it and run it:

```
involve check docs/examples/4-lever/scene.json
involve run docs/examples/4-lever/scene.json --out lever-run
```

The stop (`model.md`, "Stops"): its gap is face a's normal dotted with
face b's point less face a's. Face a is the pad's underside at height
0.2 sin 30 + 0.01 cos 30 = 0.1086603 m, its normal down; face b's point
is the lever's top far corner, (0.2, 0, 0.01) in the lever's frame. The
gap is 0.1086603 - 0.01 = 0.0986603 m at the start and closes when the
corner reaches the pad, at 30 degrees up. The two normals must face each
other at the scene's pose (down and up: they do).

At rest against the pad, every moment about the pin balances. Measured
along `q` (down positive), with the lever at 30 degrees:

- the lever's weight, 0.5 x 9.81 at 0.1 cos 30 = 0.0866025 m from the
  pin: 0.424785 N m;
- the cord, 0.2 x 9.81 = 1.962 N at the tip, 0.2 cos 30 = 0.173205 m
  out: 0.339828 N m (the weight's slide is at that x, so at rest the
  cord hangs straight);
- the pad's force F, down on the corner, 0.2 cos 30 - 0.01 sin 30 =
  0.168205 m out: 0.168205 F;
- the motor, stalled (its speed zero), gives `stall_torque` times the
  duty: -1.5 N m.

So F = (1.5 - 0.424785 - 0.339828) / 0.168205.

- The lever stops at -30 degrees, -0.523599 rad within 0.00001 rad
  (`angle[Lever]@last`);
- the motor, stalled, gives its stall torque, `drive` -1.5 N m within
  0.000001 N m (`drive[Lever]@last`; for a motor alone `drive` is the
  motor's torque);
- the cord carries the weight, 0.2 x 9.81 = 1.962 N within 0.001 N
  (`tension[cord:0]@last`);
- and the stop carries F = 0.735386 / 0.168205 = 4.3720 N, within 0.001
  N (`stop_force[Frame.pad|Lever.tip]@last`).

The stop takes no energy back: the lever stops dead on the pad, and what
it had shows in summary.md's energy `balance` (`model.md`, "The energy
balance").

A motor alone prescribes no angle: the mechanism and the motor's line
decide the motion, and only the run finds it. So `involve check` holds a
motor-only joint at rest for the stroke check, and its note says so.
Run in the example's folder:

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 0 refuse, 0 warn, 0 noted (17 poses) - not enforced: the scene does not set design_check (involve run --design, or check --design, enforces it)
  note: stroke: rest and 16 poses over 0 - 1 s; drives: Lever (motor); a motor alone prescribes no angle, so Lever held at rest
```

Every pose of that stroke is the scene's own: the cord, the stop's gap
and the clearances are judged with the lever down, never on its way up.
To have the check follow the lift, give it the stroke you expect as an
`angle` table (`q` in rad at each time, linear between rows) in a copy
of the scene that you check, not in the one you run: a joint with both
an `angle` table and a `motor` follows the table to its last time and
only then the motor (`model.md`, "Drives"), so in the scene you run the
table, not the motor, would give the motion. Here the copy's drive is
`{"body": "Lever", "type": "angle", "angle": [[0, 0], [1, -0.523599]]}`,
the lift to the pad over the run's second. With the motor's drive
replaced by that `angle` table, `involve check` follows the lever up to
the pad: its note names the drive `Lever (angle)` and holds no joint at
rest, and the stop's gap closes at the stroke's end with no finding:

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 0 refuse, 0 warn, 0 noted (17 poses) - not enforced: the scene does not set design_check (involve run --design, or check --design, enforces it)
  note: stroke: rest and 16 poses over 0 - 1 s; drives: Lever (angle)
```

The table need not be the run's motion to the millisecond: the check
judges poses, not speeds, so the path the joint takes is what matters.

## Step 5: a drum winding a cord

The sketch: a drum 20 mm across (to the cord's centre), its groove
advancing 2 mm a turn, turned two turns to wind up a 0.3 kg weight on a
cord, then held.

The fields: the drum is a `driven` body (a hinge whose motion a drive
gives), about (0, 1, 0); its drive an `angle` table, `q` against time,
linear between rows and held after the last. An `angle` table gives the
motion, so the drum needs no `inertia`. The cord's first node is a
`drum`: `radius` 0.01 m, `pitch` 0.002 m, and `wound`, the angle wound
on at the start, 4 pi (two turns). Its `ref` is left out, so angles about
the drum's axis are measured from world x. `pretension` 2.943 N, the
weight's m g, lays the cord already carrying the weight, so the run
starts at rest.

`examples/5-drum/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Drum",
   "kind": "driven",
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
   "mass": 0.05,
   "axis": [
    0,
    1,
    0
   ]
  },
  {
   "name": "Weight",
   "kind": "slide",
   "material": "default",
   "position": [
    0.01,
    0.006,
    -0.25
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.3,
   "axis": [
    0,
    0,
    -1
   ]
  }
 ],
 "drives": [
  {
   "body": "Drum",
   "type": "angle",
   "angle": [
    [
     0,
     0
    ],
    [
     1.0,
     -12.566371
    ],
    [
     1.5,
     -12.566371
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
   "pretension": 2.943,
   "nodes": [
    {
     "type": "drum",
     "body": "Drum",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.01,
     "pitch": 0.002,
     "wound": 12.566371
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
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 1.5,
  "output_rate": 100
 }
}
```

Check it and run it:

```
involve check docs/examples/5-drum/scene.json
involve run docs/examples/5-drum/scene.json --out drum-run
```

Where the cord leaves the drum (`model.md`, "drum"): it runs positively
about the axis from the anchor to the take-off, and the take-off is the
tangent point toward the next node, on the turn nearest `anchor` +
`wound`. A cord hanging down from a drum turning about +y leaves on its
+x side, so the weight hangs at x = 0.01, under the take-off. The
take-off walks a `pitch` along the axis each turn: two turns wound puts
it at y = 0.004, and two more at 0.008. The weight hangs at y = 0.006,
under the middle of that walk.

Turning the drum negatively winds cord in. The table turns it -4 pi
(two turns) in the first second. The length on the drum is the angle
times the winding's helix radius, hypot(`radius`, `pitch` / 2 pi) =
hypot(0.01, 0.000318) = 0.0100051 m.

- The drum winds on 4 pi x 0.0100051 = 0.125727 m of cord, within
  0.000001 m (`wound[cord:0]@last - wound[cord:0]@first`);
- the weight rises as much: its `q` ends at -0.125727 m, within 0.00005
  m (`q[Weight]@last`; its axis is down, so rising is negative);
- the take-off walks two pitches along the drum's axis, 2 x 0.002 =
  0.004 m within 0.000001 m (`x[cord:0.y]@last - x[cord:0.y]@first`);
- and at rest the cord carries the weight, 0.3 x 9.81 = 2.943 N within
  0.001 N (`tension[cord:0]@last`).

The tolerances are the cord's lean: it hangs 0.002 m off plumb along the
axis at the start and the end, which changes its length by under
0.00002 m and its tension by 0.0004 N. The drum's table starts and stops
at full speed, so the weight is jerked: the cord goes slack for a moment:
its least tension is 0 N, within 0.000001 N (`min(tension[cord:0])`),
and it rings until its `damping` settles it.

## Step 6: a two-link chain

The sketch: an arm, an upper arm 0.3 m long (0.4 kg) on a shoulder at
the origin and a forearm 0.25 m long (0.25 kg) on an elbow at its end,
both drawn level along +x. Drives raise the upper arm 30 degrees and
fold the forearm down 60 degrees on it, then hold. A 0.2 kg load hangs
from the forearm's tip on a cord. What do the drives hold?

The fields: the forearm's `parent` is the upper arm, so its joint is on
the upper arm and moves with it (`model.md`, "Parents and chains"). Its
`position` and `axis` are still written in the world at the scene's
pose: the elbow at (0.3, 0, 0). Both are `driven` by `angle` tables, and
the forearm's table is its angle on the upper arm, not in the world. A
point mass at each link's middle (`com`) is enough for the moments; with
both joints given by tables neither needs an `inertia`.

`examples/6-arm/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Upper",
   "kind": "driven",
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
   "mass": 0.4,
   "com": [
    0.15,
    0,
    0
   ],
   "axis": [
    0,
    1,
    0
   ]
  },
  {
   "name": "Fore",
   "kind": "driven",
   "material": "default",
   "position": [
    0.3,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.25,
   "com": [
    0.125,
    0,
    0
   ],
   "axis": [
    0,
    1,
    0
   ],
   "parent": "Upper"
  },
  {
   "name": "Load",
   "kind": "slide",
   "material": "default",
   "position": [
    0.476314,
    0,
    -0.2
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
   "body": "Upper",
   "type": "angle",
   "angle": [
    [
     0,
     0
    ],
    [
     0.5,
     -0.523599
    ],
    [
     1.5,
     -0.523599
    ]
   ],
   "stall_fraction": 0.05
  },
  {
   "body": "Fore",
   "type": "angle",
   "angle": [
    [
     0,
     0
    ],
    [
     0.5,
     1.047198
    ],
    [
     1.5,
     1.047198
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
     "body": "Fore",
     "point": [
      0.25,
      0,
      0
     ]
    },
    {
     "type": "end",
     "body": "Load",
     "point": [
      0,
      0,
      0
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 1.5,
  "output_rate": 100
 }
}
```

Check it and run it:

```
involve check docs/examples/6-arm/scene.json
involve run docs/examples/6-arm/scene.json --out arm-run
```

Where everything ends: the upper arm at -30 degrees (up), the elbow at
(0.3 cos 30, 0, 0.3 sin 30) = (0.25981, 0, 0.15). The forearm at +60
degrees on it, -30 + 60 = 30 degrees below level in the world, so its
centre of mass is 0.125 cos 30 = 0.10825 m further out and 0.125 sin 30
= 0.0625 m lower, and its tip at (0.47631, 0, 0.025). The load's slide
is at x = 0.476314, under the tip, so the cord ends plumb.

- The forearm's `angle` is its own, 1.047198 rad (60 degrees on the
  upper arm) within 0.000001 rad (`angle[Fore]@last`);
- its centre of mass is at x = 0.25981 + 0.10825 = 0.36806 m within
  0.00001 m (`X[Fore.x]@last`; trajectory positions are in the world)
- and z = 0.15 - 0.0625 = 0.0875 m within 0.00001 m (`X[Fore.z]@last`).

The drives hold the weights' moments, with the opposite sign (`model.md`,
"Drives"). About the elbow: the forearm, 0.25 x 9.81 x 0.10825 = 0.26549
N m, and the load, 1.962 x 0.21651 = 0.42479 N m. About the shoulder,
everything the shoulder carries: the upper arm, 0.4 x 9.81 x 0.15 cos 30
= 0.50974 N m, the forearm, 0.25 x 9.81 x 0.36806 = 0.90267 N m, and the
load, 1.962 x 0.47631 = 0.93453 N m.

- The elbow's drive holds -0.69028 N m, within 0.0001 N m
  (`drive[Fore]@last`),
- the shoulder's -2.34694 N m, within 0.0001 N m (`drive[Upper]@last`).

Read a drive at the last frame, or any frame after the first. The first
frame is the scene as laid, before any step is solved, and every
force the step solves for reads 0 there (`outputs.md`): the shoulder's
drive at the first frame is 0 within 0.000000001 N m
(`drive[Upper]@first`), though the arm's weight is on it from the start.
The second frame, at 0.01 s, is the first solved one.

## Step 7: a scene the design check refuses, and `acknowledged`

The sketch: a hand pulls a cord down at 0.1 m/s over a small sheave,
4 mm to the cord's centre, lifting a 0.5 kg weight on the other side.
The cord's maker says not to bend it tighter than 6 mm.

The fields: the hand is a `slide` with a `velocity` drive (its `q`
grows at 0.1 m/s from zero); the cord gives `min_bend_radius` 0.006 m;
the scene sets `"design_check": true`, so `involve run` enforces the
design check (`model.md`, "The design check"). Without the entry in
`acknowledged`, `involve check scene.json`, run in a copy of the
example's folder with the entry taken out, prints this, the whole of it
(the last line on stderr, the rest on stdout):

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 1 refuse, 0 warn, 0 noted (17 poses)
  level   class        region          t (s)  reason
  REFUSE  bend_radius  lift/node 1    0.0000  the wrap bends the cord's centre line at radius 4.000 mm, under 6.000 mm (its min_bend_radius)
          -> raise the wrap's radius to 6.000 mm
  note: stroke: rest and 16 poses over 0 - 1 s; drives: Hand (velocity)
refused to start: the design check found 1 REFUSE finding(s)
```

The table has a row for each finding: its level, its class, the region
(here the cord `lift` at its node 1, the sheave), the time in the stroke
where it is worst, the reason, and on the next line the adjustment that
would clear it. The note says which poses were judged: the scene at rest
and 16 more along the drives' stroke over the run.

Without the `acknowledged` entry, `involve check` exits 2 with the
finding as a REFUSE, and `involve run` refuses to start: it writes only
`events.csv` and `summary.md`, the finding in each. The fix the check
names is a bigger sheave. If the design is meant (a test rig whose cord
is thrown away after each run), accept the finding instead: an entry in
`acknowledged` whose `region` is a shell pattern on the finding's
`class:region` turns it into a note that never refuses, shown with its
`reason`.

`examples/7-design-check/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Sheave",
   "kind": "fixed",
   "material": "default",
   "position": [
    0,
    0,
    0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ]
  },
  {
   "name": "Hand",
   "kind": "slide",
   "material": "default",
   "position": [
    -0.004,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "axis": [
    0,
    0,
    -1
   ]
  },
  {
   "name": "Weight",
   "kind": "slide",
   "material": "default",
   "position": [
    0.004,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.5,
   "axis": [
    0,
    0,
    -1
   ]
  }
 ],
 "drives": [
  {
   "body": "Hand",
   "type": "velocity",
   "velocity": 0.1,
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "lift",
   "EA": 2000,
   "diameter": 0.001,
   "damping": 0.004,
   "pretension": 4.905,
   "min_bend_radius": 0.006,
   "nodes": [
    {
     "type": "end",
     "body": "Hand",
     "point": [
      0,
      0,
      0
     ]
    },
    {
     "type": "wrap",
     "body": "Sheave",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.004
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
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 1.0,
  "output_rate": 100
 },
 "design_check": true,
 "acknowledged": [
  {
   "region": "bend_radius:lift/node 1",
   "reason": "a test rig: the cord is replaced after each run"
  }
 ]
}
```

Check it and run it:

```
involve check docs/examples/7-design-check/scene.json
involve run docs/examples/7-design-check/scene.json --out design-run
```

With it, `involve check` reports `0 refuse, 0 warn, 1 noted` and exits
0, and `involve run` runs. The `pretension` (the weight, 4.905 N) lays
the cord carrying the weight, and the sheave has no friction, so:

- the weight rises at the hand's speed, 0.1 m/s for 1 s: its `q` ends at
  -0.1 m within 0.0001 m (`q[Weight]@last`);
- the cord carries the weight, 0.5 x 9.81 = 4.905 N within 0.001 N
  (`tension[lift:1]@last`);
- the hand's drive pulls (0.5 - 0.1) x 9.81 = 3.924 N, within 0.001 N
  (`drive[Hand]@last`: the force the drive adds along `q` to keep the
  rate, which is the cord's pull up less the hand's own weight down).

## Step 8: a scene with a mesh and a guide

The sketch: step 3's smooth post, made a real part: a steel bar 30 mm
across, and the cord taken once more round it. Step 3's 0.2 kg load
slipped over a 0.1 kg tail at mu 0.1; with a whole turn more, does it
hold?

The fields: the post's `mesh`, `post.stl`, is in its body's frame and
in metres; `examples/8-mesh/make_post.py` (Python, standard library
only) writes it as a prism of 128 flat sides. A guide describes the
surface exactly where a cord or a stop meets it: here a `cylinder` about
the bar's axis, a band along it. Its numbers are not read off a drawing
and typed: `involve guides` fits them from the mesh, from the folder
that holds `docs/`:

```
involve guides docs/examples/8-mesh/post.stl
```

On standard output it prints a ready `guides[]` entry for each patch of
the mesh it fitted:

```
[
  {"kind": "cylinder", "name": "cylinder-1", "point": [-1.378634319417862e-19, -0.014999999664723873, 2.0587606034280394e-19], "axis": [1.001714578968223e-61, 1.0, 1.2164048078536867e-43], "ref": [1.0, -1.001714578968223e-61, -1.218490429954078e-104], "radius": 0.015000000043951193, "z0": 0.0, "z1": 0.029999999329447746},
  {"kind": "face", "name": "face-2", "point": [3.29034063954013e-19, -0.014999999664723873, 6.029227540609848e-19], "normal": [0.0, -1.0, 0.0], "ref": [1.0, 0.0, 0.0], "radius_in": 0.0, "radius_out": 0.015000000043951208},
  {"kind": "face", "name": "face-3", "point": [-3.29034063954013e-19, 0.014999999664723873, -4.4116299077633044e-20], "normal": [0.0, 1.0, 0.0], "ref": [1.0, 0.0, 0.0], "radius_in": 0.0, "radius_out": 0.015000000043951207},
  {"kind": "edge", "name": "edge-4", "point": [-3.29034063954013e-19, -0.014999999664723873, 6.029227540609848e-19], "axis": [1.001714578968223e-61, 1.0, 1.2164048078536867e-43], "ref": [1.0, -1.001714578968223e-61, -1.218490429954078e-104], "radius_major": 0.015000000043951208, "radius_minor": 0.0},
  {"kind": "edge", "name": "edge-5", "point": [-3.29034063954013e-19, 0.014999999664723873, 6.029227540609848e-19], "axis": [1.001714578968223e-61, 1.0, 1.2164048078536867e-43], "ref": [1.0, -1.001714578968223e-61, -1.218490429954078e-104], "radius_major": 0.015000000043951208, "radius_minor": 0.0}
]
```

and on standard error the `mesh_deflection` it inferred, one line a
patch (its kind, the facets it holds, or for an edge the mesh's edges,
and its residual, how far they stand off it), and,
since the whole part is one cylinder, the `shape` a body drawn without
its mesh would take:

```
mesh_deflection 4.517722160989757e-6 m (inferred: the largest curved patch's chordal sagitta)
cylinder-1: cylinder, 256 facets, residual 4.375e-10 m
face-2: face, 128 facets, residual 0.000e0 m
face-3: face, 128 facets, residual 0.000e0 m
edge-4: edge, 128 edges, residual 4.375e-10 m
edge-5: edge, 128 edges, residual 4.375e-10 m
shape: the whole mesh is one cylinder closed by two discs of its radius; a body drawn without it takes "shape": {"type": "cylinder", "radius": 0.015000000043951193, "length": 0.029999999329447746, "offset": {"position": [0.0, 0.0, 0.0], "quaternion": [-0.7071067811865476, 0.0, 0.0, 0.7071067811865476]}}
```

`cylinder-1` is the bar: `radius` 0.015 about `axis` (0, 1, 0) (the
components of the order of 1e-19 and less are the float's rounding, and
read as 0). Its `point` is the bar's end, y = -0.015, and its band runs
from `z0` 0 to `z1` 0.03 along the axis from there: the whole bar, which
is what the facets present give. `face-2` and `face-3` are the bar's two
ends, `edge-4` and `edge-5` the sharp rims where they meet its side; the
cord meets none of them, so none is pasted. The cord meets the bar in
its middle, so the cylinder is trimmed to the band it needs there, 0.01
wide: z 0.01 to 0.02 from the bar's end, which measured from the bar's
middle (the `point` moved along the axis to the origin, and rounded to
0) is `z0` -0.005 to `z1` 0.005. Named `bar`, that is the scene's guide.
Finding the band was the fitter's work; trimming it is the reader's.

The start checks hold every guide to its body's mesh, within a
tolerance scaled by `mesh_deflection`, the chordal deflection the mesh
was made at (`model.md`, "The start checks", gives the rule).
`involve guides` inferred it from the sides' own sagitta, 4.518e-6 m,
which is 0.015 (1 - cos(pi / 128)), the value the script prints for its
128 sides in Python's form, `4.518e-06`, and the scene says 5e-6. The
wrap's `radius` is the cord's centre line, the bar's radius and half the
cord's diameter, 0.0155 m, and its `turns` 1 adds a whole turn to the
friction (and a circumference to the cord's length).

`examples/8-mesh/scene.json`:

```json
{
 "involve_scene": 19,
 "friction": [
  [
   "cord",
   "steel",
   0.1
  ]
 ],
 "bodies": [
  {
   "name": "Post",
   "kind": "fixed",
   "mesh": "post.stl",
   "material": "steel",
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
     "kind": "cylinder",
     "name": "bar",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.015,
     "z0": -0.005,
     "z1": 0.005
    }
   ]
  },
  {
   "name": "Load",
   "kind": "slide",
   "material": "default",
   "position": [
    -0.0155,
    0,
    -0.2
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
  },
  {
   "name": "Tail",
   "kind": "slide",
   "material": "default",
   "position": [
    0.0155,
    0,
    -0.2
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "axis": [
    0,
    0,
    -1
   ]
  }
 ],
 "cords": [
  {
   "name": "rope",
   "EA": 2000,
   "diameter": 0.001,
   "material": "cord",
   "damping": 0.004,
   "nodes": [
    {
     "type": "end",
     "body": "Load",
     "point": [
      0,
      0,
      0
     ]
    },
    {
     "type": "wrap",
     "body": "Post",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.0155,
     "turns": 1
    },
    {
     "type": "end",
     "body": "Tail",
     "point": [
      0,
      0,
      0
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 0.3,
  "output_rate": 100
 },
 "mesh_deflection": 5e-06
}
```

Check it with the design check enforced, then run it so:

```
involve check docs/examples/8-mesh/scene.json --design
involve run docs/examples/8-mesh/scene.json --design --out mesh-run
```

The check passes with no finding: the guide lies on the mesh, and the
cord's spans touch the bar only where they meet the wrap, which is the
node's own contact. Change the guide's `radius` to 0.016 (a millimetre
off the bar) and `involve check` exits 2 with a `guide_off_mesh` event,
which names the guide and how far off it is. The line after the event's
names the fix, the cylinder `involve guides` fits on the mesh there:

```
guide `bar` is 1.0e-3 m off its mesh; the cylinder fitted there has radius 0.015 about (0, 1, 0)
```

and the line after it is that cylinder as a guide named `bar`, to paste
over the one refused and trim as above.

With theta = pi + 2 pi = 3 pi, e^(mu theta) = e^(0.1 x 3 pi) = 2.566,
more than the 2 the load needs:

- The wrap's `theta` is a half turn and a whole one, 3 pi = 9.42478 rad
  within 0.00001 rad (`theta[rope:1:wrap:Post]@last`);
- nothing slides: `slide` stays 0 within 0.000000001 m
  (`slide[rope:1]@last`);
- each side carries its own weight, 1.962 N within 0.0001 N
  (`tension[rope:0]@last`) and 0.981 N within 0.0001 N
  (`tension[rope:1]@last`).

`involve view mesh-run` draws the bar from its mesh; a body without a
mesh is not drawn, which is why the earlier steps show only their cords.

## The scene as the parts

The steps above build scenes that run. A scene a maker shares should
also look like the mechanism it is, and the viewer draws only what the
scene says: each body's mesh, and a symbol for each element the scene
has no mesh for. This section says how to write a scene that reads as
its parts, and which checks hold it. `scene-format.md`, "What the viewer
draws", says what each display field draws; `viewer.md`, "What the scene
controls", gives each element's default and the switch that changes it.

### The fixed body is the housing

The scene's `fixed` body is the part everything else is mounted in: the
housing, the frame or the base plate, and its `mesh` is that part as it
is made. It is not a box drawn round the mechanism, nor a body made only
to hold one end of a cord or a spring. A point fixed to the world is a
point on the housing's mesh, and so is a spring's or a force law's end
there, a stop's face and a contact's guide. A scene needs no cord
(`cords` may be empty or left out), so no stay is laid to hold anything
up. In `examples/17-latch/` the `Frame` is the fixed body and carries
`frame.stl`, the block the hook's back is shut against, and the `seat`
face the hook's stop meets is a guide of that block. In
`examples/24-trigger/` the `Frame` is a whole receiver: its walls, floor
and breech block, the pivot pins the levers turn on, and the lugs its
stops and springs bear on, all one mesh its folder's `make.py` writes
("A trigger group, whole", below, walks this section's checklist on it).

### A part's mesh is the part

A moving body's `mesh` is the part, in the body's frame and in metres,
with the frame's origin where its joint is. Its `mass` and `inertia` are
the solid's: the mesh's volume times its material's density, and the
inertia about its centre of mass (`com`). `involve guides` fits the
mesh's surfaces (the guides a cord, a stop or a contact meets, and its
`mesh_deflection`) and, where the whole mesh is one cylinder or one box,
the `shape` it is; it prints no mass. The script that writes the mesh
does: `examples/17-latch/make_meshes.py` prints each moving part's mass,
centre of mass and inertia at the density it names, and the scene
carries what it prints. Its lid is an aluminium plate
(`ALUMINIUM = 2700.0`) 0.1 m long, 0.06 m wide and 0.003 m thick; its
mass is 0.0486 kg and its inertia's diagonal 1.462e-05, 4.054e-05 and
5.508e-05 kg m^2, the `Lid`'s `mass` and `inertia` in the scene. The
design check holds the two to the mesh: a mass over the mesh's volume
under 50 or over 25000 kg/m^3 is a WARN (`body Lid/density`: a mesh
drawn in millimetres, or a mass in grams), and so is an inertia whose
radius of gyration, sqrt(Imax / m), passes the mesh's farthest point
from its centre of mass.

### A spring is the real spring

A spring's `stiffness` is the solver's; its sizes and its `form` are the
viewer's. Give the real spring's sizes, and take the stiffness from them
by the coil formulas (Shigley's), with d the wire (`wire_diameter`), D
the mean coil diameter (`diameter`, the outer one, less the wire), n the
active `turns`, G the wire's shear modulus and E its Young's modulus:

- a helical spring between two points, pulled or pushed along its line:
  `k = G d^4 / (8 D^3 n)`, in N/m;
- a helical torsion spring about a joint (a joint spring, `form`
  `"helical"`), wound by the joint's turn: `k = E d^4 / (64 D n)`, in
  N m/rad;
- a flat spiral about a joint (a clock spring, `form` `"spiral"`), a
  strip b wide, t thick and L long: `k = E b t^3 / (12 L)`, in N m/rad.

Worked from the examples: "A return spring, whole" (`examples/10-spring/`)
asks for 200 N/m. In steel wire, G 79.3 GPa, 0.8 mm across, on a coil
10 mm across its middle (10.8 mm outside), that is n = G d^4 / (8 D^3 k)
= 20.3 active turns, so the real spring is `"diameter": 0.0108`,
`"wire_diameter": 0.0008`, `"turns": 20.3`. Its solid height, (20.3 + 2
end coils) x 0.8 mm = 17.8 mm, is under its `min_length`, 35 mm, and its
wire under half its diameter, so the design check passes the scene with
the three sizes as it passes it without them. The lid's torsion spring
(`examples/22-lid/`, 0.01 N m/rad) in steel wire, E 207 GPa, 0.5 mm
across, on a coil 6 mm across its middle, is n = E d^4 / (64 D k) = 3.37
turns.

`form` says what the viewer draws the spring as: `"helical"` (a coil, the
default; a joint spring's coil along its axis for a drawn `length` that
does not change its turns), `"spiral"` (a clock spring, flat in the plane
normal to the joint's axis, at its `diameter` and `turns`), `"leaf"` (a
blade of `length` and `width`, its thickness the wire) or `"strut"` (a
gas strut: a barrel of `diameter` and `length` and a `rod`, the coil
hidden). A joint spring with no stiffness, a damping alone, is drawn as
a damper, a barrel and a rod, or not at all with `"draw": false`. A size
left out is the viewer's rule's, and its read-out says so.

### Symbols on the parts' faces

What the scene has no mesh for is drawn as a symbol at the points the
scene gives, so each point belongs on the face of the part it acts at: a
stop's two faces on the lug and the pad, a contact's guides on the faces
that touch, a law's `point` where the follower meets the cam, a force
law's ends on the magnet's and the plate's faces, a spring's ends on its
seats. `involve guides` names a mesh's faces (`face-2`, `cylinder-1`)
and gives each one's point and its normal (a cylinder's axis), so a
symbol is placed on a fitted face, not on a typed point. Where a part's mesh already shows an
element, its symbol is off by default: a stop's blocks, a wrap's sheave,
a drum's barrel, a law's profile and a coupling's circles are not drawn
on a body with a mesh or a shape.

The design check notes a point that floats, as a NOTED row (never a
warning or a refusal):

- a law with no `point`: "the profile is drawn from the follower's
  origin; give `point`";
- a force law's end outside every mesh of its body: "its point_a is
  outside every mesh of" its body, with the distance and the nearest
  point on the mesh;
- a cord every node of which is on a fixed body and outside every mesh:
  "every node is on a fixed body and outside every mesh: the cord pulls
  nothing and touches no part".

### One clean cycle

`scenario.duration` is one cycle of the mechanism: from the lay to where
it ends, the drive's table to its last row or a released part to where
it comes to rest, not several cycles and not a long wait after. The
viewer plays the run as it is, so a run of one cycle reads as the
mechanism working once, and its events (a stop met, a law closing) are
that cycle's. In `examples/17-latch/` the hook's motor's `duty` table
holds, ramps and opens the lid to its last row at 1.5 s, and the
scene's `duration` is 1.5 s.

### Before you pack

Before `involve pack`, run `involve check` and look at the scene in
`involve view`:

- every body is drawn: it has a `mesh`, or a `shape` where it has none
  (`involve guides` gives the shape of a mesh that is one cylinder or
  one box);
- no point floats: no NOTED row of the three above;
- no part passes into another: no `interference` WARN (two bodies'
  meshes overlapping at rest or at a pose of the stroke, with the pair,
  the pose and the depth), unless the two are meant to touch and a
  contact, stop, law, pin or slot names the pair;
- each spring has its real sizes and `form`, and the stiffness its coil
  formula gives;
- the symbols you meant are on: `"draw": true` on a sheave or a barrel
  your part's mesh does not show, or on a stop whose blocks you want;
- the ones you did not mean are off: `"draw": false` on an element the
  parts already show;
- `duration` is one cycle.

## Recipes

Each recipe names the steps that build its parts and, where this
folder has one, the example that builds it in full.

- **A pulley block.** A load on a `slide`, hung on a cord that runs from
  an `end` on a head beam down round a `wrap` on the moving block, up
  round a `wrap` on the head, and so on to a `drum` or an `end` where it
  is hauled (steps 2, 3 and 5). Each wrap's `axis` is chosen so the cord
  turns positively from the route's first node to its last at each
  sheave; the moving sheaves are `wrap` nodes on the load's body. With
  no friction every fall carries the load's weight over the number of
  falls, and the load rises the hauled length over the number of falls.
- **A counterweight.** Two `slide` bodies on one cord over a `wrap` on a
  fixed sheave (step 2's pulley, step 3's two weights), with stops
  (step 4) for the end of travel. The pair accelerates at g (Mc - Mw) /
  (Mc + Mw), and at rest on a stop the stop carries the weights'
  difference. "A counterweight, whole" below builds one with a buffer
  and a top stop (`examples/9-counterweight/`).
- **A winch.** Step 5's drum, turned by step 4's `motor` instead of a
  table: the drum is then a `hinge` with an `inertia` (a motor does not
  give the motion, so the drum needs something to move), and a
  `joints` entry can add a `noback` (a brake while the duty is
  0) and a `duty_cap`. The load rises the cord wound on, and while it
  climbs steadily the motor runs where its torque-speed line meets the
  load's torque, the load's weight times the drum's radius.
  A motor-only drum is held at rest for the stroke check, as step 4's
  lever is (the note `involve check` prints there, `a motor alone
  prescribes no angle, so ... held at rest`, naming the drum), so the
  winding is judged as laid, not as the lift winds it on. To have the check judge the drum's capacity and its take-off
  over the lift, check a copy whose drum's drive is an `angle` table of
  the turn you expect (the lift over the drum's radius, in rad, negative
  or positive as the cord winds on), as step 4 shows, and run the scene
  with the motor.
- **A capstan.** Steps 3 and 8: a `wrap` with friction from the
  friction table, its `turns` for whole turns. It holds while the load
  is under e^(mu theta) times the tail and slips at that ratio past it.
- **A return spring.** A `slide` carriage pulled out by a cord against
  a spring in `springs` that brings it back (step 2's slide,
  step 7's driven hand): the spring's force along the line between its
  two ends is k (L - L0) + c dL/dt, pulling when stretched and pushing
  when compressed, laid at a `preload` or a `rest_length`, and its
  travel, `min_length` to `max_length`, is judged by the design check
  and the run. "A return spring, whole" below builds one
  (`examples/10-spring/`).
- **A twisted-string actuator.** A motor on a `hinge` twists a pair of
  strings whose far ends hold a load on a `slide` along the motor's
  axis (step 4's motor, step 1's weight): each string is a cord whose
  first `end` node, on the motor, carries a `twist` (`model.md`,
  "Twisted segments"), its `radius` the string's and its `axis` the
  motor's. The strings' helix shortens as the motor turns, by L -
  sqrt(L^2 - (r theta)^2) for stiff strings, and the motor holds F r^2
  theta / S against the load F. "A twisted string, whole" below builds
  one (`examples/11-twisted-string/`).
- **A twisted sleeve.** A fabric sleeve bonded round a ring at one end
  and closed over a tip at the other, twisted round what it covers:
  one cord of two `end` nodes, the ring's carrying the `twist` with the
  turns laid and the fabric's radius, the cord's `EA` the fabric's and
  its `pretension` the stretch it is laid at. The run gives its pull,
  the ring's torque and where it goes slack; the design check holds its
  stretch to a `max_stretch`. "A twisted sleeve, whole" below builds
  one (`examples/12-sheath/`).
- **A sleeve on its core.** The twisted sleeve laid on what it covers:
  a fixed body with a `cylinder` guide (and a mesh the guide lies on),
  the sleeve's route the ring's `end`, `runner` nodes on the guide, and
  the tip's `end`, each node carrying the turns of the segment it
  starts (`model.md`, "Runners"). The run says where the fabric bunches
  and what it presses on the core with, and a runner or a segment that
  `bears_on` a cord's via inside adds that pressure's friction to the
  via. "A sleeve on its core, whole" below builds one
  (`examples/13-sheath-core/`).
- **A gearbox.** A motor on a `hinge` (step 4's motor) driving shafts
  that are `hinge` bodies, each mesh between two of them an entry of
  `couplings` with the pitch radii it is drawn with and its
  `efficiency`; a rack, or a rope on a drum that does not stretch, is a
  coupling from a hinge to a `slide` at the pitch radius. At a steady
  speed the output torque is the motor's times the efficiencies over the
  reduction, and the motor runs where its line meets that torque. "A
  gearbox, whole" below builds one (`examples/14-gearbox/`).
- **A linkage.** A loop of parts: a four-bar, a crank and slider, a
  toggle clamp, a parallelogram. Each part is a body on its own chain
  (step 6's `parent`s), and one entry of `pins` closes the loop,
  joining a point of one part to a point of another; a pin riding in a
  slot is an entry of `slots`. The run writes each pin's
  reaction, and a loop at a dead point is the `loop_singular` event and
  the design check's `singular` finding. "A linkage, whole" below builds
  a crank-rocker (`examples/15-linkage/`).
- **A lead screw.** A `screw` body: it travels along its `axis` and
  turns about it, a turn a `pitch`, its `hand` the turn's sign. A
  `motor` on it lifts what it carries; its `joints` entry is its
  thread, a `mu` on the thread's mean `radius`. Raising a load W takes
  W r tan(lambda + phi), lambda the lead angle and phi the friction
  angle, and a thread whose lead angle is under its friction angle holds
  its load with the motor off. A torsion spring (a lid held open, a
  clothes-peg, a living hinge's web) is a `springs` entry that
  names a hinge's `joint`. "A lead screw, whole" below builds both
  (`examples/16-lead-screw/`).
- **A latch.** A hook on a `hinge` catching a part's edge under its
  tooth, a spring holding it shut on a stop (step 4's stop, a joint
  spring as the lead screw's lid has): the tooth and the edge are two
  guides of their parts, named as a pair in `contacts` with the
  friction between them (`model.md`, "Contacts"). The hook holds without
  effort when the push it takes closes it: its pivot beside the part's
  edge, on the side away from the part. Opening it takes the friction
  along the tooth times the pivot's height over it, the push's closing
  moment, and the spring's preload. A detent, a snap-fit and a pin in a
  slot are pairs of the same kinds. "A latch, whole" below builds one
  (`examples/17-latch/`).
- **A cam, a ratchet, a detent wheel.** A part on a `hinge` (or a
  `slide`) whose turn moves another's, one way: the follower rests on
  the cam and may leave it, the pawl rides the wheel's teeth and drops
  off each. Neither shape is drawn as a mesh: each is its table, the
  follower's coordinate against the cam's, one entry of `laws`
  (`model.md`, "Laws between joints"). Its `profile` is the rows a
  maker draws the part from (a cam's lift each few degrees, a tooth's
  foot, crest and foot again), its `sense` the side the follower stays
  on, `">="` for one pressed onto its cam, `period` a turn for a cam or
  the pitch for a wheel's teeth, `interp` `"spline"` where the follower
  must ride smoothly (a lift-off speed is a spline's), linear for a
  tooth's corners. The follower's return (a spring, its weight) keeps it
  on: it leaves the cam where the profile asks more acceleration of it
  than the return gives, at the nose at w* = sqrt(F / (m |f''|)). A
  ratchet holds what turns its wheel back through its tooth's face; a
  pawl's weight or spring keeps it down. A grooved cam is two laws, one
  each way. "A cam, whole" below builds a cam and a ratchet on one shaft
  (`examples/18-cam/`).
- **An arm.** Step 6's chain of `hinge` or `driven` bodies on `parent`s,
  lifted by cords from drums (step 5) over `wrap` pulleys coaxial with
  the joints: a cord over a pulley of radius r at a joint changes length
  by r times the joint's turn.
  An arm turned by motors at its joints is a chain of `hinge` bodies,
  each with its `motor`: where each motor's stall torque meets the
  weights' moment it carries, the arm holds. Each joint's
  `joints` entry gives its `pin`, the pin it turns on: its
  `radius` and `mu` give the joint's friction, `mu` x the radius x the
  pin's load (the joint's reaction, every body beyond the joint and its
  motion), and its `break_load` and `safety_factor` the load the design
  check holds it to. "An arm, whole" below builds a two-link printed arm
  lifting a load (`examples/19-arm/`).
- **A belt.** A cord with `closed` true over two or more `wrap` pulleys,
  each on a `hinge`: it has no ends, every node is a pulley, and it is
  laid at a `pretension` (or a `slack`; `"slack": 0` lays it at its
  route's length). Each wrap's axis gives the sense the belt runs round
  it, all the same way for a belt round the outside of its pulleys. The
  pulleys turn at the inverse ratio of their radii while the belt
  grips, and it slips on the pulley with the smaller mu theta once its
  tight side is e^(mu theta) times its slack side. A tensioner is a
  free `wrap` pulley on a `hinge` whose `parent` is a `slide`, pulled
  out by a spring: on the slack side it holds that side's tension at
  its pull, whatever the load. A timing belt's pulley is a `wrap` with
  `teeth` true, which never slips. "A belt, whole" below drives a
  turntable through a round belt until it slips (`examples/20-belt/`).
- **A gimbal.** A part turned two ways about one point is a `universal`
  body: its `point`, its `axis_a` and its `axis_b`, square to each other,
  and its two coordinates, `a` and `b`, the turns about them (`model.md`,
  "Bodies and their joints"). It turns about `axis_a` first and then
  about `axis_b` as that turn carried it, so the order of the axes is
  the order of the turns. Each coordinate takes its own `angle` table,
  named by the drive's `on`. A ball socket is a `ball` (three
  coordinates, its turn's rotation vector, no angle table), a shaft that
  turns and slides in its bearing a `cylindrical` joint (`turn` and
  `travel`), and a part that is simply loose a `free` body. Each needs
  its `mass` and `inertia`. "A gimbal, whole" below holds a camera level
  on a two-axis gimbal while the deck under it rolls and pitches
  (`examples/21-gimbal/`).
- **A magnet, a damper, a bumper.** A force between a point of a body
  and a point of another, or of the world, by a law of their distance
  and its rate, is a `forces` entry with its `kind`: a `magnet`
  pulls with its `F0` (its pull with the points together) and its `g0`
  (the gap at which the pull is a quarter of that), or by a `table` of
  pull against gap; a `damper` resists the rate at its `damping` and
  holds nothing still; a `bumper` (a rubber foot, a pad) pushes only
  while shorter than its `rest_length`, at its `stiffness` and its
  `damping`, and never pulls. A seat that is a bumper is a force, not a
  stop: the lid lands on it and settles. "A lid, whole" below lets a lid
  close on its torsion spring against a damper and a pad, where a magnet
  holds it until a finger pulls it open (`examples/22-lid/`).

### A counterweight, whole

The sketch: a 1.5 kg car and a 1.2 kg counterweight on parallel
vertical slides, one cord from the car's top up over a sheave 20 mm in
radius (to the cord's centre) and down to the counterweight's top. The
car starts 50 mm above a buffer; a bracket 90 mm above the
counterweight's top is its top stop. Where does it come to rest, and
what do the cord and the stops carry?

The fields: the sheave is a `fixed` body with a `wrap` about (0, 1, 0),
the car's slide 0.02 m to its -x side and the counterweight's 0.02 m to
its +x side, so the cord hangs straight on both sides and turns about
+y from the car over the top to the counterweight. The car's `axis` is
down (its `q` is how far it has dropped), the counterweight's up. Each
stop is two `face` guides (step 4): face a, the plane, on the fixed part
(the buffer's top, the bracket's underside), and face b, a point, on the
moving one (the middle of the car's underside, a point on the
counterweight's top) (`model.md`, "Stops"). The bracket sits beside the
cord's line, at y = 0.01, not on it: over the counterweight at y = 0
the cord would run up through it and the run would report
`route_through_body`, so face b's point is on that side of the
counterweight's top, (0, 0.01, 0.04). The four meshes are boxes, made by
`examples/9-counterweight/make_meshes.py`.

The cord is laid at the tension it carries while the pair moves, 2 Mc
Mw g / (Mc + Mw) = 2 x 1.5 x 1.2 x 9.81 / 2.7 = 13.08 N, so the motion
starts at once, and it keeps its `damping`. When the car lands, the
counterweight runs on and its side of the cord goes slack; the cord
catches it again as it falls back, and the pair settles (`model.md`,
"Cords").

`examples/9-counterweight/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Sheave",
   "kind": "fixed",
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
   ]
  },
  {
   "name": "Car",
   "kind": "slide",
   "mesh": "car.stl",
   "material": "default",
   "position": [
    -0.02,
    0,
    -0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 1.5,
   "axis": [
    0,
    0,
    -1
   ],
   "guides": [
    {
     "kind": "face",
     "name": "bottom",
     "point": [
      0,
      0,
      -0.04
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
     "u0": -0.015,
     "u1": 0.015,
     "v0": -0.015,
     "v1": 0.015
    }
   ]
  },
  {
   "name": "Counterweight",
   "kind": "slide",
   "mesh": "counterweight.stl",
   "material": "default",
   "position": [
    0.02,
    0,
    -0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 1.2,
   "axis": [
    0,
    0,
    1
   ],
   "guides": [
    {
     "kind": "face",
     "name": "top",
     "point": [
      0,
      0.01,
      0.04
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
     "u0": -0.015,
     "u1": 0.015,
     "v0": -0.005,
     "v1": 0.005
    }
   ]
  },
  {
   "name": "Buffer",
   "kind": "fixed",
   "mesh": "buffer.stl",
   "material": "default",
   "position": [
    -0.02,
    0,
    -0.39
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
     "name": "top",
     "point": [
      0,
      0,
      0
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
     "u0": -0.015,
     "u1": 0.015,
     "v0": -0.015,
     "v1": 0.015
    }
   ]
  },
  {
   "name": "Bracket",
   "kind": "fixed",
   "mesh": "bracket.stl",
   "material": "default",
   "position": [
    0.02,
    0.01,
    -0.17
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
     "name": "under",
     "point": [
      0,
      0,
      0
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
     "u0": -0.015,
     "u1": 0.015,
     "v0": -0.005,
     "v1": 0.005
    }
   ]
  }
 ],
 "cords": [
  {
   "name": "cord",
   "EA": 4000,
   "diameter": 0.002,
   "damping": 0.004,
   "pretension": 13.08,
   "nodes": [
    {
     "type": "end",
     "body": "Car",
     "point": [
      0,
      0,
      0.04
     ]
    },
    {
     "type": "wrap",
     "body": "Sheave",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.02
    },
    {
     "type": "end",
     "body": "Counterweight",
     "point": [
      0,
      0,
      0.04
     ]
    }
   ]
  }
 ],
 "stops": [
  {
   "body_a": "Buffer",
   "face_a": "top",
   "body_b": "Car",
   "face_b": "bottom"
  },
  {
   "body_a": "Bracket",
   "face_a": "under",
   "body_b": "Counterweight",
   "face_b": "top"
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 3.0,
  "output_rate": 100
 },
 "mesh_deflection": 1e-06
}
```

Check it and run it:

```
involve check docs/examples/9-counterweight/scene.json
involve run docs/examples/9-counterweight/scene.json --out counterweight-run
```

The pair accelerates at a = g (Mc - Mw) / (Mc + Mw) = 9.81 x 0.3 / 2.7
= 1.09 m/s^2, so the car lands after sqrt(2 x 0.05 / a) = 0.3029 s,
moving at a t = 0.3302 m/s.

- At 0.3 s, just before it lands, the car has dropped a t^2 / 2 =
  0.04905 m, within 0.00005 m (`q[Car]@t=0.3`);
- by 0.31 s it is on its buffer, 0.05 m down within 0.000001 m
  (`q[Car]@t=0.31`).
- The counterweight runs on past its 50 mm by v^2 / 2 g = 0.0056 m, so
  the bracket's least gap is 0.09 - 0.05 - 0.0056 = 0.0344 m, within
  0.0001 m, and the top stop is never reached
  (`min(stop_gap[Bracket.under|Counterweight.top])`).
- At rest the cord carries the counterweight, 1.2 x 9.81 = 11.772 N
  within 0.0001 N (`tension[cord:0]@last`),
- the buffer carries the difference, (1.5 - 1.2) x 9.81 = 2.943 N
  within 0.0001 N (`stop_force[Buffer.top|Car.bottom]@last`),
- and it has settled: over its last half second the tension moves by 0
  within 0.00001 N (`max(tension[cord:0] from 2.5) - min(tension[cord:0]
  from 2.5)`).

Take the cord's `damping` out and the run still finishes, but the cord
rings: over its last half second its tension still swings through 0.256
N, within 0.001 N, so the numbers at rest can be read only as averages.
Only the step's own damping settles it, and a larger step damps more: at
a step of 0.001 s (`"solver": {"step": 0.001}`) and a
`duration` of 20 s, from 19.5 s its tension moves by 0 within 0.00001
N, and it carries 11.772 N within 0.0001 N.

A long run without `damping` rings for as long as it runs. With the
bracket lowered 50 mm, to 40 mm above the counterweight's top (its
`position` z -0.22), the counterweight reaches it first and the car
hangs; without `damping` and with a `duration` of 20 s the run takes its
20 s at the default step, 200000 steps: at the last frame the car hangs
on the cord, 1.5 x 9.81 = 14.715 N within 0.03 N, and from 19.5 s its
tension still swings through 0.0429 N, within 0.001 N. At a step of
0.001 s, which damps more, it settles: the car hanging on the cord, 1.5
x 9.81 = 14.715 N within 0.0001 N.

### A return spring, whole

The sketch: a 50 g carriage on a level slide, held back by a return
spring of 200 N/m with a 1 N s/m damper, laid 40 mm long at a 2 N
preload, so its rest length is 0.04 - 2 / 200 = 0.03 m; a hand pulls
the carriage out through a short cord at 0.02 m/s for 1 s. The spring
is sold with a travel of 35 mm to 70 mm (its coils touch at 35 mm, it
yields past 70 mm).

The fields: the spring is an entry of `springs` (`model.md`,
"Springs"), its first end the carriage's origin and its second the
frame's; `preload` lays it at its force, and the cord's `pretension`
holds the carriage there at the start. `min_length` and `max_length` are
its travel: the model does not hold the spring to them, the design check
refuses a spring laid or posed beyond them and a run says when it
leaves them (`spring_travel`). A scene with a spring is version 4 of
the format (`scene-format.md`). The run writes the spring's force and
length in `tendon.npz`, `spring_force` and `spring_length`, a column a
spring (`outputs.md`).

`examples/10-spring/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Frame",
   "kind": "fixed",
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
   ]
  },
  {
   "name": "Carriage",
   "kind": "slide",
   "material": "default",
   "position": [
    0.04,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.05,
   "axis": [
    1,
    0,
    0
   ]
  },
  {
   "name": "Hand",
   "kind": "slide",
   "material": "default",
   "position": [
    0.1,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "axis": [
    1,
    0,
    0
   ]
  }
 ],
 "drives": [
  {
   "body": "Hand",
   "type": "velocity",
   "velocity": 0.02,
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "pull",
   "EA": 2000,
   "diameter": 0.001,
   "damping": 0.004,
   "pretension": 2,
   "nodes": [
    {
     "type": "end",
     "body": "Carriage",
     "point": [
      0,
      0,
      0
     ]
    },
    {
     "type": "end",
     "body": "Hand",
     "point": [
      0,
      0,
      0
     ]
    }
   ]
  }
 ],
 "springs": [
  {
   "name": "return",
   "body_a": "Carriage",
   "point_a": [
    0,
    0,
    0
   ],
   "body_b": "Frame",
   "point_b": [
    0,
    0,
    0
   ],
   "stiffness": 200,
   "damping": 1,
   "preload": 2,
   "min_length": 0.035,
   "max_length": 0.07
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
 "design_check": true
}
```

Check it and run it:

```
involve check docs/examples/10-spring/scene.json
involve run docs/examples/10-spring/scene.json --out spring-run
```

The check passes with no finding, and the run gives no event:

- At the lay the spring is 0.04 m long, `spring_length` 0.04 m within
  0.000000001 m (`spring_length[return]@first`), and pulls with its
  preload, `spring_force` 2 N within 0.000000001 N, which the cord's
  pretension holds (`spring_force[return]@first`);
- The carriage follows the hand at v / (1 + k Lc / EA) = 0.02 / (1 + 200
  x 0.0599401 / 2000) = 0.0198808 m/s within 0.000001 m/s, the cord
  stretching as its tension grows (`v[Carriage]@last`, Lc the cord's
  rest length 0.06 / (1 + 2 / 2000));
- so after 1 s the spring is 0.04 + 0.0198808 = 0.0598808 m long, within
  0.000001 m (`spring_length[return]@last`);
- Its force less k (L - L0) = 200 x (L - 0.03) is its damper's c dL/dt =
  1 x 0.0198808 = 0.0198808 N, within 0.00001 N;
- and the cord carries the spring's force, the carriage at a steady
  speed: `tension` less `spring_force` is 0 within 0.000001 N.

With a `max_length` of 0.05 m, the check passes (the stroke poses the
hand alone, and the spring is laid within its travel), and the run says
when the spring passes it: one `spring_travel` event, at the first frame
after (0.05 - 0.04) / 0.0198808 = 0.503 s: its frame at 0.5 s is short
of it, `spring_length` 0.0499403 m within 0.000001 m, and the event's,
at 0.51 s, past it, 0.0501391 m within 0.000001 m. Its row in
`events.csv` names the spring, its length then and its travel.

With a `min_length` of 0.045 m, longer than the spring is laid, `involve
check` exits 2 with a `spring` REFUSE, and `involve run` refuses to
start. `involve check scene.json`, run in a copy of the
example's folder with the `min_length` changed, prints this, the whole
of it (the last line on stderr, the rest on stdout):

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 1 refuse, 0 warn, 0 noted (17 poses)
  level   class   region            t (s)  reason
  REFUSE  spring  spring return    0.0000  spring return is 40.000 mm long at rest, shorter than its travel's min_length 45.000 mm (the model does not hold a spring to its travel: a run would go past what the part allows)
          -> lay the spring within its travel, 45.000 mm to 70.000 mm, or give a travel that reaches 40.000 mm
  note: stroke: rest and 16 poses over 0 - 1 s; drives: Hand (velocity)
refused to start: the design check found 1 REFUSE finding(s)
```

### A twisted string, whole

The sketch: a small DC motor, its stall torque 5 mN m and its no-load
speed 1000 rad/s, its shaft pointing down, twists a pair of strings 1 mm
across whose far ends hold a 1 kg load on a vertical slide 300 mm
below. A twisted-string actuator: no gearbox, the strings are the
reduction. Each string's centre runs on a helix of the string's radius,
r = 0.5 mm, about the pair's axis, so each is a cord tied at its own
side of the shaft and of the load, its first node carrying a `twist`
of that radius about the motor's axis. They are laid untwisted (no
`turns`), each at the pretension that carries half the load, m g / 2 =
4.905 N, so the load starts at rest; with an `EA` of 2000 N each, the
rest length the pretension leaves is L0 = 0.3 / (1 + 4.905 / 2000) =
0.2992661 m. The example is `examples/11-twisted-string/`.

The fields: the motor is a `hinge` with an `inertia` (its rotor's: a
motor does not give the motion, so the body needs something to turn)
and a `motor` drive with no `duty` table (full duty from the start).
Each string is a cord of two `end` nodes, the motor's carrying the
`twist`: its `radius`, its `axis` in the motor's frame and no `point`
(the axis through the motor's origin), while the node's own `point` is
where the string is tied, off the axis. A scene with a `twist` is
version 6 of the format (`scene-format.md`). The run writes each
string's twist angle and helix length in `tendon.npz`, `twist_angle`
and `twist_length` (`outputs.md`). The strings' `damping` and the
motor's torque line settle the run.

`examples/11-twisted-string/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Motor",
   "kind": "hinge",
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
   "mass": 0.02,
   "inertia": [
    [
     2e-07,
     0,
     0
    ],
    [
     0,
     2e-07,
     0
    ],
    [
     0,
     0,
     2e-07
    ]
   ],
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Load",
   "kind": "slide",
   "material": "default",
   "position": [
    0,
    0,
    -0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 1,
   "axis": [
    0,
    0,
    -1
   ]
  }
 ],
 "drives": [
  {
   "body": "Motor",
   "type": "motor",
   "stall_torque": 0.005,
   "noload_speed": 1000,
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "a",
   "EA": 2000,
   "diameter": 0.001,
   "damping": 0.01,
   "pretension": 4.905,
   "nodes": [
    {
     "type": "end",
     "body": "Motor",
     "point": [
      0.0005,
      0,
      0
     ],
     "twist": {
      "radius": 0.0005,
      "axis": [
       0,
       0,
       1
      ]
     }
    },
    {
     "type": "end",
     "body": "Load",
     "point": [
      0.0005,
      0,
      0
     ]
    }
   ]
  },
  {
   "name": "b",
   "EA": 2000,
   "diameter": 0.001,
   "damping": 0.01,
   "pretension": 4.905,
   "nodes": [
    {
     "type": "end",
     "body": "Motor",
     "point": [
      -0.0005,
      0,
      0
     ],
     "twist": {
      "radius": 0.0005,
      "axis": [
       0,
       0,
       1
      ]
     }
    },
    {
     "type": "end",
     "body": "Load",
     "point": [
      -0.0005,
      0,
      0
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 4,
  "output_rate": 100
 },
 "solver": {
  "step": 0.0001
 }
}
```

Check it and run it:

```
involve check docs/examples/11-twisted-string/scene.json
involve run docs/examples/11-twisted-string/scene.json --out twisted-run
```

The check passes with no finding, and the run gives no event. The
motor spins up, twists the pair, lifts the load and slows as the
strings' torque grows, until it stalls with the load held still: there
its torque is its stall torque tau, and each string's pull along the
axis, T S / P (S the reach between the strings' ends along the axis,
P the helix), carries half the load. The pair's torque on the motor,
2 T r^2 theta / P, is then the actuator's torque law, tau = m g r^2
theta / S, so k = r theta / S = tau / (m g r) = 0.005 / (9.81 x 0.0005)
= 1.019368, each helix is P = S sqrt(1 + k^2), the strings stretch to
P = L0 (1 + T / EA) and S = P / sqrt(1 + k^2) = 0.2103078 m:

- The motor stalls with the pair twisted theta = k S / r = 1.019368 x
  0.2103078 / 0.0005 = 428.762 rad (68.24 turns), `angle` within 0.001
  rad (`angle[Motor]@last`),
- and the load lifted by L - S = 0.3 - 0.2103078 = 0.0896922 m, within
  0.0000001 m (`q[Load]@first - q[Load]@last`: the slide's axis points
  down).
- A stiff pair twisted as far would lift it L - sqrt(L^2 - (r theta)^2)
  = 0.3 - sqrt(0.09 - (0.0005 x 428.762)^2) = 0.0901410 m: the lift is
  that within 0.0005 m, the strings' stretch as their tension grows from
  4.905 N to 7.00421 N, L0 (7.00421 - 4.905) / EA x P / S = 0.000449 m.
- Each string carries m g sqrt(1 + k^2) / 2 = 7.00421 N, `tension`
  within 0.00001 N (`tension[a:0]@last`).
- The motor gives its whole stall torque, `motor_torque` 0.005 N m
  within 0.000000001 N m (`motor_torque[Motor]@last`),
- and that is the actuator's torque law, tau = m g r^2 theta / S:
  `motor_torque` times S over theta is m g r^2 = 9.81 x 0.0005^2 =
  0.0000024525 N m within 0.000000000001 N m.

A heavier load or a stronger motor moves the stall along the same law:
the twist at the stall grows with tau / (m g r), and the lift with it,
toward the whole reach as the helix lies flat. The model holds the
twist's radius at the string's whatever the twist: a real pair's
strands bed into each other and, twisted far, coil on themselves, which
the model does not.

### A twisted sleeve, whole

The sketch: a stretch-fabric sleeve covers a telescoping blade. Its open
end is bonded round a ring on the hilt that turns, its closed end sits
over the blade's tip. Stowed, the tip is 168 mm from the ring and the
fabric is twisted 10.8 turns round the stack inside the hilt; extending,
the ring turns back 10.8 turns while the tip runs out 881.6 mm, both
linear in the stroke, so the fabric is untwisted when the blade is out.
The fabric is 820 mm long relaxed and stretched 1.15 stowed and 1.28
out. Its twist radius, the cylinder the fibre lies on, comes from the
stowed stretch: r = sqrt((1.15 x 820)^2 - 168^2) / (2 pi x 10.8) mm,
r = 13.67 mm, written to the scene's 7 digits, 0.0136743 m. The example
is `examples/12-sheath/`, the stroke the twisted segment was built for
(1.9.0).

The fields: the ring is a `hinge` and the tip a `slide`, each given its
motion by an `angle` table from 0 to 1 s, so the stroke's share u is
the time; a body whose motion a table gives needs no `mass`
(`model.md`, "Bodies and their joints"), and the sleeve's run is its
kinematics and its law. The sleeve is one cord of two `end` nodes, both
tied at r across the axis, the ring's carrying the `twist`: 10.8
`turns`, the `radius`, the `axis` z and a `max_stretch` of 1.3 that the
design check holds the fabric to. Its `EA` is the fabric's, 15 N, and
its `pretension`, 2.25 N, lays it at the stowed stretch, 1 + 2.25 / 15.
`"design_check": true` makes the run enforce the check.

`examples/12-sheath/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Ring",
   "kind": "hinge",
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
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Tip",
   "kind": "slide",
   "material": "default",
   "position": [
    0,
    0,
    0.168
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "axis": [
    0,
    0,
    1
   ]
  }
 ],
 "drives": [
  {
   "body": "Ring",
   "type": "angle",
   "angle": [
    [
     0,
     0
    ],
    [
     1,
     -67.8584013
    ]
   ],
   "stall_fraction": 0.05
  },
  {
   "body": "Tip",
   "type": "angle",
   "angle": [
    [
     0,
     0
    ],
    [
     1,
     0.8816
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "sleeve",
   "EA": 15,
   "diameter": 0.0004,
   "pretension": 2.25,
   "nodes": [
    {
     "type": "end",
     "body": "Ring",
     "point": [
      0.0136743,
      0,
      0
     ],
     "twist": {
      "radius": 0.0136743,
      "turns": 10.8,
      "axis": [
       0,
       0,
       1
      ],
      "max_stretch": 1.3
     }
    },
    {
     "type": "end",
     "body": "Tip",
     "point": [
      0.0136743,
      0,
      0
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 1,
  "output_rate": 100
 },
 "solver": {
  "step": 0.0005
 },
 "design_check": true
}
```

Check it and run it:

```
involve check docs/examples/12-sheath/scene.json
involve run docs/examples/12-sheath/scene.json --out sheath-run
```

The check passes with no finding and notes where the poses it judges
find the sleeve slack; the run gives one `twist_slack` event, on the
ring, when the sleeve goes slack. With the reach S = S0 + a u and the
twist theta = 2 pi n0 + b u both linear in u (a = 0.8816 m, b =
-67.8584013 rad), the helix's square P(u)^2 = S^2 + (r theta)^2 is a
quadratic in u, under L0^2 between its two roots: the sleeve is slack
from 0.196 to 0.674 of the stroke, 59.1 mm deep at 0.435, and taut at
both ends.

- Stowed, the fibre's helix is sqrt(S0^2 + (2 pi r n0)^2) =
  sqrt(0.168^2 + (2 pi x 0.0136743 x 10.8)^2) = 0.943 m, `twist_length`
  within 0.000002 m (`twist_length[sleeve:0]@first`),
- and the pretension's stretch, 1 + 2.25 / 15 = 1.15, lays the fabric's
  relaxed length at 0.943 / 1.15 = 0.82 m, `rest` within 0.000002 m
  (`rest[sleeve:0]@first`).
- The sleeve goes slack at u1 = 0.1964 of the stroke, where the helix
  falls under the rest length (`first_below`, between frames), within
  0.0001 (`first_below(twist_length[sleeve:0], rest[sleeve:0]@first)`),
- and comes taut again at u2 = 0.6739, within 0.0001
  (`last_below(twist_length[sleeve:0], rest[sleeve:0]@first)`).
- It is slackest at u* = 0.4352 (`at_min`), within 0.0001
  (`at_min(twist_length[sleeve:0])`),
- by L0 - P(u*) = 0.05907 m of fabric, within 0.00005 m (`rest[sleeve:0]@first
  - min(twist_length[sleeve:0])`).
- Fully out and untwisted, the helix is the reach, 0.168 + 0.8816 =
  1.0496 m, a stretch of 1.28, and the sleeve pulls EA (1.28 - 1) = 4.2
  N, `tension` within 0.0001 N (`tension[sleeve:0]@last`).

While it is slack the sleeve pulls nothing and the ring turns free of
it; stowed, the ring's drive holds the twist's torque, T r^2 theta / P =
2.25 x 0.0136743^2 x 67.8584 / 0.943 = 0.0303 N m. Where the slack
fabric gathers is not this run's: one segment between two ends gives
the slack length, not its place, and the viewer draws it as folds over
the segment's span. Laid on its core over runners, the same sleeve says
where it bunches ("A sleeve on its core, whole", below).

With a `max_stretch` of 1.25, under the 1.28 the stroke reaches,
`involve check` exits 2 with a `twist` REFUSE at the stroke's end, and
`involve run` refuses to start. `involve check scene.json`, run in a
copy of the example's folder with the `max_stretch` changed, prints
this, the whole of it (the last line on stderr, the rest on stdout):

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 1 refuse, 0 warn, 0 noted (17 poses)
  level   class  region               t (s)  reason
  REFUSE  twist  sleeve/segment 0    1.0000  cable sleeve's twisted segment is stretched 1.2800 at t = 1.0000 s of the stroke (its helix 1049.600 mm over its rest length 820.002 mm), past its max_stretch 1.25 (the model does not hold a cord to its stretch: a run would go past what the fabric or string allows)
          -> a rest length of at least 839.680 mm (less pretension, or slack, at the lay), fewer turns or less reach there, or a max_stretch of at least 1.2800
  note: stroke: rest and 16 poses over 0 - 1 s; drives: Ring (angle), Tip (angle)
  note: twist sleeve/segment 0 is slack at 7 of the 17 poses judged, t = 0.2500 to 0.6250 s: its helix shorter than its rest length 820.002 mm, by up to 59.069 mm at t = 0.4375 s (the fabric or string bunches there; a run's twist_slack event says when)
refused to start: the design check found 1 REFUSE finding(s)
```

### A sleeve on its core, whole

The sketch: the sheath of "A twisted sleeve, whole", now lying on the
stack it covers. Its fabric presses on the stack and is held there by
friction. The blade strings run through the stack under it, at a via
100 mm from the ring. The question a builder asks is where the fabric
bunches when the ring untwists it faster than the tip draws it out: at
the ring, or at the mouth. The example is `examples/13-sheath-core/`.
It is the stroke's first 0.3, where `12-sheath`'s single segment first
goes slack (0.3 s, the ring turned back 0.3 x 67.8584013 rad and the
tip drawn out 0.3 x 0.8816 m).

The fields:

- **The stack.** `Stack` is a `fixed` body whose mesh, `core.stl`, is a
  round bar of the fabric's radius (`make_core.py` writes it). Its
  `cylinder` guide `band` runs along the axis from the ring to where
  the tip is at the last pose.
- **The sleeve.** One cord over 32 twisted segments: the ring's `end`,
  31 `runner` nodes on `band` laid every 5.25 mm, and the tip's `end`.
  The ring's `end` carries the `twist` with the fabric's `radius` and
  `axis`; each node carries its segment's `turns`, 10.8 / 32 = 0.3375.
- **The friction.** The table's `fabric` on `stack` gives the runners
  their mu, and `thread` on `stack` gives the via its own.
- **The strings.** Runner 19 `bears_on` the strings' via (node 1), so
  its pressure is added to the via's holding bound.
- **The runner count.** 32 is a resolution, chosen as a mesh's is:
  the coarsest count whose bunch the next refinement leaves within the
  claim's 2 mm. The example's `README.md` has the table at 4, 8, 16, 32
  and 64.
- **`route_check`.** It is off, because the helix's chords cut the
  bar's flat facets by a fraction of a millimetre.

`examples/13-sheath-core/scene.json`:

```json
{
 "involve_scene": 19,
 "friction": [
  [
   "fabric",
   "stack",
   0.3
  ],
  [
   "thread",
   "stack",
   0.3
  ]
 ],
 "bodies": [
  {
   "name": "Stack",
   "kind": "fixed",
   "mesh": "core.stl",
   "material": "stack",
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
     "kind": "cylinder",
     "name": "band",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      0,
      1
     ],
     "radius": 0.0136743,
     "z0": 0,
     "z1": 0.43248
    }
   ]
  },
  {
   "name": "Ring",
   "kind": "hinge",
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
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Tip",
   "kind": "slide",
   "material": "default",
   "position": [
    0,
    0,
    0.168
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Weight",
   "kind": "slide",
   "material": "default",
   "position": [
    0.1,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.5,
   "axis": [
    1,
    0,
    -1
   ]
  },
  {
   "name": "Counter",
   "kind": "slide",
   "material": "default",
   "position": [
    -0.3,
    0,
    -0.2
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.2,
   "axis": [
    -1,
    0,
    -1
   ]
  }
 ],
 "drives": [
  {
   "body": "Ring",
   "type": "angle",
   "angle": [
    [
     0,
     0
    ],
    [
     0.3,
     -20.3575204
    ]
   ],
   "stall_fraction": 0.05
  },
  {
   "body": "Tip",
   "type": "angle",
   "angle": [
    [
     0,
     0
    ],
    [
     0.3,
     0.26448
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "sleeve",
   "EA": 15,
   "diameter": 0.0004,
   "material": "fabric",
   "pretension": 2.25,
   "nodes": [
    {
     "type": "end",
     "body": "Ring",
     "point": [
      0.0136743,
      0,
      0
     ],
     "twist": {
      "radius": 0.0136743,
      "axis": [
       0,
       0,
       1
      ],
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.00525
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.0105
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.01575
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.021
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.02625
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.0315
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.03675
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.042
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.04725
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.0525
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.05775
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.063
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.06825
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.0735
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.07875
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.084
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.08925
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.0945
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.09975
     ],
     "twist": {
      "turns": 0.3375
     },
     "bears_on": [
      {
       "cable": "strings",
       "node": 1
      }
     ]
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.105
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.11025
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.1155
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.12075
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.126
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.13125
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.1365
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.14175
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.147
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.15225
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.1575
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "runner",
     "body": "Stack",
     "guide": "band",
     "point": [
      0.0136743,
      0,
      0.16275
     ],
     "twist": {
      "turns": 0.3375
     }
    },
    {
     "type": "end",
     "body": "Tip",
     "point": [
      0.0136743,
      0,
      0
     ]
    }
   ]
  },
  {
   "name": "strings",
   "EA": 2000,
   "diameter": 0.001,
   "material": "thread",
   "pretension": [
    2.7089002,
    1.6909725
   ],
   "nodes": [
    {
     "type": "end",
     "body": "Weight",
     "point": [
      0,
      0,
      0
     ]
    },
    {
     "type": "via",
     "body": "Stack",
     "point": [
      0,
      0,
      0.1
     ]
    },
    {
     "type": "end",
     "body": "Counter",
     "point": [
      0,
      0,
      0
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 0.3,
  "output_rate": 200
 },
 "solver": {
  "step": 0.0005,
  "route_check": false
 },
 "mesh_deflection": 2e-06,
 "design_check": true
}
```

Check it and run it:

```
involve check docs/examples/13-sheath-core/scene.json
involve run docs/examples/13-sheath-core/scene.json --out sheath-core-run
```

The check passes with no finding. It notes each runner's pressure as
laid and the friction the sleeve adds to the via. The run gives one
`twist_slack` event, on the ring's segment.

- At rest each runner presses on the stack by the pressure of the half segment either side of it, T0 r phi^2 / P = 2.25 x 0.0136743 x 2.120575^2 / 0.0294688 = 4.69497 N, `runner_normal` within 0.00001 N (`runner_normal[sleeve:19:Stack:band]@first`),
- so runner 19, which bears on the strings' via, adds mu N = 0.3 x 4.69497 = 1.40849 N to the via's holding bound, within 0.00001 N (`0.3 * runner_normal[sleeve:19:Stack:band]@first`).
- The fabric bunches at the ring: by the last pose the ring's own segment, laid at a rest length of 0.025625 m, has a helix 0.01502 m shorter than that, within 0.00001 m (`rest[sleeve:0]@first - twist_length[sleeve:0]@last`),
- and the bunch lies between the ring at z = 0 and runner 1, which has not moved from its lay at 0.00525 m: its middle, half runner 1's `runner_z`, is at 0.002625 m within 0.002 m, the tolerance the runner count was chosen to (`runner_z[sleeve:1:Stack:band]@last / 2`).
- The tip's end of the sleeve is drawn out along the stack: runner 31, laid at 0.16275 m, is at 0.41409 m by the last pose, within 0.00001 m (`runner_z[sleeve:31:Stack:band]@last`).
- The sleeve's tension falls toward the ring by the capstan, so the runners near the ring press on the stack by next to nothing: by the last pose runner 19's pressure adds only 0.0004 N to the via, within 0.00001 N (`0.3 * runner_normal[sleeve:19:Stack:band]@last`),
- and the strings, held at rest by the sleeve's pressure, have slipped through the via by 0.03677 m (`slide`), within 0.00001 m (`slide[strings:1]@last`).

So **the sheath bunches at the ring, not at the mouth.** The friction
holds the fabric to the stack and lets the ring's untwisting spread
only as far as the capstan allows. The sleeve's tension falls toward
the ring, and the ring's own segment goes slack. Runners 1 to 10 stay
where they were laid, and the tip draws the rest of the sleeve out
along the stack.
The same unloading takes the sleeve's pressure off the via, so the
strings the sleeve held at rest slip once it has passed.

`involve check` notes the friction the sleeve adds to the strings' via at rest and at each pose it judges, with the runners as laid (the check does not solve; the run's `runner_normal` is the solved pressure). `involve check scene.json` prints this line among its
notes:

```
  note: friction strings/node 1 (via on Stack): the pressure of sleeve/node 19 adds mu N = 1.4085 N to its holding bound at rest, up to 1.4085 N at t = 0.0000 s (mu 0.3; at the 17 poses judged: 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085, 1.4085 N)
```

### A gearbox, whole

The sketch: a small DC motor, 0.02 N m at stall and 1000 rad/s with no
load, drives a two-stage spur reduction. Each stage is a 5 mm pinion on
a 20 mm gear, so the motor turns 16 times for one turn of the drum
(G = 4 x 4), and each mesh passes 0.9 of the power it carries. The
drum, 10 mm in radius, lifts a 1 kg load on a vertical slide.

The fields: each mesh is an entry of `couplings` (`model.md`,
"Couplings"), `body_a` the shaft that drives it and `body_b` the one it
drives, with the two pitch radii it is drawn with, `pitch_radius_a` and
`pitch_radius_b`, from which the ratio is derived (-0.25: gears meshing
outside turn opposite ways), and its `efficiency`. The shafts are
`hinge` bodies with an `inertia`, laid 25 mm apart, the sum of the pitch
radii; the layshaft carries both the first stage's gear and the second
stage's pinion, one body with a pitch circle in each coupling. The rope
the drum winds is a third coupling, from the drum to the load's slide at
the drum's radius (`pitch_radius_a` alone, a rack's form): a rope that
does not stretch lifts its load the drum's radius a radian, as a rack
does. A cord on a `drum` node would wind it too, with its stretch, and
a stiff cord's ring would be in every reading here. A slack `stay`
joined two fixed bodies and carried nothing: a scene needed a cord
before 2.0.0, and `involve migrate` dropped this one's, with the bodies
only it named ("What every scene needs"). A scene with a coupling is version 8 of the format
(`scene-format.md`). The run writes each coupling's torque or force,
its backlash's coordinate and its loss, `coupling_force`, `coupling_d`
and `coupling_loss`, a column a coupling (`outputs.md`).

`examples/14-gearbox/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Motor",
   "kind": "hinge",
   "material": "default",
   "position": [
    0,
    0,
    0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.02,
   "inertia": [
    [
     2e-07,
     0,
     0
    ],
    [
     0,
     2e-07,
     0
    ],
    [
     0,
     0,
     2e-07
    ]
   ],
   "axis": [
    1,
    0,
    0
   ]
  },
  {
   "name": "Layshaft",
   "kind": "hinge",
   "material": "default",
   "position": [
    0,
    0.025,
    0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.02,
   "inertia": [
    [
     4e-06,
     0,
     0
    ],
    [
     0,
     3e-06,
     0
    ],
    [
     0,
     0,
     3e-06
    ]
   ],
   "axis": [
    1,
    0,
    0
   ]
  },
  {
   "name": "Drum",
   "kind": "hinge",
   "material": "default",
   "position": [
    0,
    0.05,
    0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.05,
   "inertia": [
    [
     1.6e-05,
     0,
     0
    ],
    [
     0,
     1e-05,
     0
    ],
    [
     0,
     0,
     1e-05
    ]
   ],
   "axis": [
    1,
    0,
    0
   ]
  },
  {
   "name": "Load",
   "kind": "slide",
   "material": "default",
   "position": [
    0,
    0.06,
    0.2
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 1,
   "axis": [
    0,
    0,
    1
   ]
  }
 ],
 "drives": [
  {
   "body": "Motor",
   "type": "motor",
   "stall_torque": 0.02,
   "noload_speed": 1000,
   "stall_fraction": 0.05
  }
 ],
 "couplings": [
  {
   "name": "first",
   "body_a": "Motor",
   "body_b": "Layshaft",
   "pitch_radius_a": 0.005,
   "pitch_radius_b": 0.02,
   "efficiency": 0.9
  },
  {
   "name": "second",
   "body_a": "Layshaft",
   "body_b": "Drum",
   "pitch_radius_a": 0.005,
   "pitch_radius_b": 0.02,
   "efficiency": 0.9
  },
  {
   "name": "rope",
   "body_a": "Drum",
   "body_b": "Load",
   "pitch_radius_a": 0.01
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 1,
  "output_rate": 100
 }
}
```

Check it and run it:

```
involve check docs/examples/14-gearbox/scene.json
involve run docs/examples/14-gearbox/scene.json --out gearbox-run
```

The check passes with no finding, and the run gives no event. The motor
starts from rest and comes up to its operating point in a few tenths of
a second; by the last frame, at 1 s:

- The drum's torque is the load's weight at the drum's radius, m g r_d = 1 x 9.81 x 0.01 = 0.0981 N m: the second stage's `coupling_force`, the gearbox's output torque, within 0.00000001 N m (`coupling_force[second]@last`);
- The motor works at m g r_d / (G eta_1 eta_2) = 0.0981 / (16 x 0.81) = 0.00756944 N m, `motor_torque` within 0.00000001 N m (`motor_torque[Motor]@last`),
- where its line meets that torque, at w_0 (1 - T_m / T_s) = 1000 x (1 - 0.00756944 / 0.02) = 621.5278 rad/s within 0.0001 rad/s (`v[Motor]@last`);
- so the load rises at r_d w_m / G = 0.01 x 621.5278 / 16 = 0.3884549 m/s, within 0.0000001 m/s (`v[Load]@last`).
- The meshes take (1 / (eta_1 eta_2) - 1) m g v = (1 / 0.81 - 1) x 9.81 x 0.3884549 = 0.893878 W, the energy record's `slide` over the last tenth of a second, within 0.000001 W (`(energy[slide]@last - energy[slide]@t=0.9) / 0.1`),
- and the load gets eta_1 eta_2 = 0.81 of the motor's power, m g v / (T_m w_m), within 0.000001 (`1 * 9.81 * v[Load]@last / (motor_torque[Motor]@last * v[Motor]@last)`).

`examples/14-gearbox/README.md` derives each of these from the scene,
and says why the last frame is the steady state to the tolerances
given.

With a motor of 0.001 N m stall torque, too weak to hold the load, and the second stage at an efficiency of 0.45, under one half, the second stage locks and the load hangs: still, `v` 0 within 0.000000001 m/s (`v[Load]@last`), and where it was laid, `q` 0 within 0.000000001 m (`q[Load]@last`).
Driven back from the drum, a stage at 0.9 passes 2 - 1 / 0.9 = 0.888889
of the power, so with both stages at 0.9 the gearbox would bring
0.0981 x 0.888889^2 / 16 = 0.00484444 N m back to the motor, more than
its 0.001 N m stall: the load would run the motor backwards. At 0.45,
2 - 1 / 0.45 is below zero: the second stage cannot be driven back at
all, whatever the load, and holds the drum.

With the drum 1 mm further from the layshaft, the second stage's pitch circles no longer meet, and `involve check` and `involve run` refuse the scene (exit 65), naming the coupling and the distance.

### A linkage, whole

The sketch: a four-bar linkage lying flat on a table. A crank 30 mm
long, turned by a small gearmotor (10 N m at stall, 3 rad/s with no
load), drives a coupler 90 mm long, whose far end is pinned to the tip
of a rocker 60 mm long on its own pivot 100 mm from the crank's. A
constant 5 N pushes the rocker's tip back towards the crank. The crank
is the shortest link and the shortest and the longest together are
shorter than the other two (30 + 100 < 90 + 60), so the crank turns all
the way round and the rocker swings back and forth.

The fields: each link is a `hinge` body with its `mass`, `com` and
`inertia`, every axis z, the way gravity points, so the linkage's weight
rests on its hinges. The crank turns on the world and carries the
coupler (the coupler's `parent` is the crank, its `position` the
crank's tip); the rocker turns on the world at its own pivot. The
bodies are a tree, a parent each, and the loop is closed by one entry
of `pins` (`model.md`, "Closed loops"): its `name`, the
`body_a` and `body_b` it joins, the point of each in its own body's
frame, `point_a` and `point_b`, and the `axis` the two turn about there.
Which joint of the loop is the pin is your choice; here the coupler's
far end on the rocker. The scene is drawn closed: at the scene's pose
the two points are one, to within 1e-06 m (`scene_bounds.PIN_GAP.high`
in `involve limits`), where a circle of the coupler's length about the
crank's tip meets a circle of the rocker's about its pivot; the reader
refuses a pin drawn open and moves no body to close it. The motor is a
`drives` entry of type `motor` on the crank, and the load a
`loads` entry at the pin's point on the rocker. A slack `stay`
joined two fixed bodies and carried nothing: a scene needed a cord
before 2.0.0, and `involve migrate` dropped this one's, with the bodies
only it named ("What every scene needs"). A scene with a pin is version 9 of the format
(`scene-format.md`). The run writes the pin's force on its `body_a` in
the world, `pin_force`, and its two components across its axis,
`pin_reaction` (`outputs.md`).

`examples/15-linkage/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Crank",
   "kind": "hinge",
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
   "mass": 0.01,
   "com": [
    0.015,
    0,
    0
   ],
   "inertia": [
    [
     1e-06,
     0,
     0
    ],
    [
     0,
     1e-06,
     0
    ],
    [
     0,
     0,
     1e-06
    ]
   ],
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Coupler",
   "kind": "hinge",
   "material": "default",
   "position": [
    0.03,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.02,
   "com": [
    0.03357142857142857,
    0.02996596709057576,
    0
   ],
   "inertia": [
    [
     1.35e-05,
     0,
     0
    ],
    [
     0,
     1.35e-05,
     0
    ],
    [
     0,
     0,
     1.35e-05
    ]
   ],
   "axis": [
    0,
    0,
    1
   ],
   "parent": "Crank"
  },
  {
   "name": "Rocker",
   "kind": "hinge",
   "material": "default",
   "position": [
    0.1,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.015,
   "com": [
    -0.0014285714285714284,
    0.02996596709057576,
    0
   ],
   "inertia": [
    [
     4.5e-06,
     0,
     0
    ],
    [
     0,
     4.5e-06,
     0
    ],
    [
     0,
     0,
     4.5e-06
    ]
   ],
   "axis": [
    0,
    0,
    1
   ]
  }
 ],
 "drives": [
  {
   "body": "Crank",
   "type": "motor",
   "stall_torque": 10,
   "noload_speed": 3,
   "stall_fraction": 0.05
  }
 ],
 "pins": [
  {
   "name": "rocker_pin",
   "body_a": "Coupler",
   "point_a": [
    0.06714285714285714,
    0.05993193418115152,
    0
   ],
   "body_b": "Rocker",
   "point_b": [
    -0.002857142857142857,
    0.05993193418115152,
    0
   ],
   "axis": [
    0,
    0,
    1
   ]
  }
 ],
 "loads": [
  {
   "body": "Rocker",
   "point": [
    -0.002857142857142857,
    0.05993193418115152,
    0
   ],
   "force": [
    [
     0,
     -5,
     0,
     0
    ],
    [
     5,
     -5,
     0,
     0
    ]
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 5,
  "output_rate": 1000
 }
}
```

Check it and run it:

```
involve check docs/examples/15-linkage/scene.json
involve run docs/examples/15-linkage/scene.json --out linkage-run
```

The check passes with no finding, and the run gives no event. The motor
starts the crank from rest and turns it a little over twice in the
5 s:

- The rocker swings between the two poses where the crank and the coupler lie in one line, the pin then b + a = 0.12 m and b - a = 0.06 m from the crank's pivot: arccos((d^2 + c^2 - (b - a)^2) / (2 d c)) - arccos((d^2 + c^2 - (b + a)^2) / (2 d c)) = 1.6375125 - 0.5856855 = 1.051827 rad (60.265 degrees), the rocker's `angle` from its least to its greatest within 0.00001 rad (`max(angle[Rocker]) - min(angle[Rocker])`).
- The pin's reaction peaks at 6.4265 N, with the crank 1.4 degrees past pointing straight at the rocker's pivot, near where the coupler meets the rocker furthest from square, within 0.0001 N (`max(pin_force[rocker_pin])`, the size of `pin_force`, the force on the coupler).

`examples/15-linkage/README.md` derives both from the scene: the sweep
by the law of cosines at the two poses where the crank and the coupler
lie in one line, and the peak from the rocker's and the coupler's
moments at each pose with each link's inertia at the speed the motor's
line gives there, 0.0037 N under the quasi-static peak.

With the rocker's pivot 1 mm further from the crank's, the pin's two points no longer meet where the scene draws them, and `involve check` and `involve run` refuse the scene (exit 65), naming the pin and its gap: the scene is drawn closed, and the reader does not close it.

### A lead screw, whole

The sketch: a small lift. A gearmotor (0.1 N m at stall, 20 rad/s with
no load) turns an 8 mm lead screw with a 2 mm lead, and the screw,
running in a fixed nut, carries a 1 kg platform up. After 2 s the duty
drops to zero, and the platform must stay where it stopped: the thread's
friction holds it, as a fine lead screw holds its load with the motor
off. Beside it, a lid on a hinge is held open by a torsion spring
against its own weight.

The fields: the platform is a body of `kind` `screw` with its `axis`
up, its `pitch` (the travel a turn, the lead: 0.002 m) and its `hand`
(`right`: it rises as it turns positively about its axis). Its
coordinate is its travel, and it turns as it travels (`model.md`,
"Bodies and their joints"); it is the screw and the platform at once,
so its `mass` is the platform's and its `inertia` gives the turn's,
the inertia about the axis (here 1e-5 kg m^2). The thread is its
`joints` entry: `mu` with the thread's mean `radius` (half the
pitch diameter, 0.004 m), and a `flank_angle` for a thread with flanks
(left out: a square thread). The motor is a `drives` entry of type
`motor` on the screw, which counts as a hinge for the motor's line: its
torque turns the screw, its speed is the screw's rate of turn, and its
`duty` table turns it off at 2 s. The lid is a `hinge` with its `mass`,
`com` and `inertia`, and its torsion spring a `springs` entry
that names the lid's `joint` instead of two points: its `stiffness` in
N m/rad, its `damping` and its `rest`, the angle at which it holds no
moment (a `preload` instead gives its moment at the scene's pose). A
slack `stay` joined two fixed bodies and carried nothing: a scene needed
a cord before 2.0.0, and `involve migrate` dropped this one's, with the
bodies only it named ("What every scene needs"). A scene with a screw or a joint spring is version 10
of the format (`scene-format.md`). The run writes the screw's turn and
its thread's friction torque, `screw_turn` and `screw_torque`, and the
joint spring's moment and angle, `joint_spring_moment` and
`joint_spring_q` (`outputs.md`).

`examples/16-lead-screw/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Platform",
   "kind": "screw",
   "material": "default",
   "position": [
    0,
    0,
    0.05
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 1,
   "inertia": [
    [
     0.0002,
     0,
     0
    ],
    [
     0,
     0.0002,
     0
    ],
    [
     0,
     0,
     1e-05
    ]
   ],
   "axis": [
    0,
    0,
    1
   ],
   "pitch": 0.002,
   "hand": "right"
  },
  {
   "name": "Lid",
   "kind": "hinge",
   "material": "default",
   "position": [
    0.1,
    0,
    0.05
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "com": [
    0.08,
    0,
    0
   ],
   "inertia": [
    [
     1e-05,
     0,
     0
    ],
    [
     0,
     0.0001,
     0
    ],
    [
     0,
     0,
     0.0001
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ]
  }
 ],
 "drives": [
  {
   "body": "Platform",
   "type": "motor",
   "stall_torque": 0.1,
   "noload_speed": 20,
   "duty": [
    [
     0,
     1
    ],
    [
     2,
     1
    ],
    [
     2.01,
     0
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "joints": [
  {
   "body": "Platform",
   "mu": 0.2,
   "radius": 0.004
  }
 ],
 "springs": [
  {
   "name": "lid_spring",
   "joint": "Lid",
   "stiffness": 0.2,
   "damping": 0.02,
   "rest": 1.2
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 4,
  "output_rate": 100
 }
}
```

Check it and run it:

```
involve check docs/examples/16-lead-screw/scene.json
involve run docs/examples/16-lead-screw/scene.json --out lift-run
```

The check passes with no finding, and the run gives no event. The
design check (`involve check --design`) notes that the screw self-locks
and that its motor turns it, with its raising efficiency, 28.0 %. The
motor starts the platform from rest:

- The platform lifts at the motor's speed against the thread: the lifting torque W r tan(lambda + phi) = 0.0111480 N m slows the motor to w0 (1 - tau / T_s) = 17.77039 rad/s, so the platform rises at p w / (2 pi) = 0.00565649 m/s, its `q` from 1 s to 2 s within 0.00000001 m/s (`(q[Platform]@t=2 - q[Platform]@t=1) / 1`).
- Started from rest, the platform reaches 10 mm at H / v + 1 / kappa = 1.769953 s, the steady lift's time plus the start's lag 1 / kappa = 0.0020723 s, the time its `q` passes 0.01 m within 0.000002 s (`last_below(q[Platform], 0.01)`).
- With the duty at zero the platform stops and holds: its `q` at the end is its `q` at 2.5 s, 0 within 0.000000001 m (`q[Platform]@last - q[Platform]@t=2.5`).
- What holds it is the thread's friction: its `screw_torque` at rest is the weight's moment through the thread, W p / (2 pi) = 0.00312262 N m, within 0.00000001 N m (`screw_torque[Platform]@last`).
- The lid rests where its spring's moment holds its weight's, k (theta_rest - theta) = m g d cos(theta): its `joint_spring_q` 0.982114 rad within 0.000001 rad (`joint_spring_q[lid_spring]@last`).
- There the spring's `joint_spring_moment` is k (theta - theta_rest) = -0.0435773 N m within 0.0000001 N m (`joint_spring_moment[lid_spring]@last`).

`examples/16-lead-screw/README.md` derives each from the scene: the
lifting torque and its efficiency from the thread's lead and friction
angles, the motor's speed where its line meets that torque, the start's
lag from the motor's slope over the screw's generalised mass, the hold
from the lead angle under the friction angle, and the lid's angle from
its spring's moment against its weight's.

With an 8 mm lead the screw no longer holds: its lead angle is over its friction angle, and when the duty drops the platform runs back down, turning the motor, whose line brakes it at W r tan(lambda - phi): it falls at p w0 W r tan(lambda - phi) / (2 pi T_s) = 0.00111144 m/s, its `q` from 3 s to 4 s, within 0.00000002 m/s (`(q[Platform]@t=3 - q[Platform]@last) / 1`).

### A latch, whole

The sketch: a box's catch. A lid on a hinge, 100 mm long, is pushed open
by a torsion spring, and a small steel hook, pivoted beside the lid's
front edge and held shut by a spring of its own, catches that edge
under its tooth. The latch must hold the lid with no effort, and a
gearmotor on the hook's pivot (0.1 N m at stall) must turn it off the
edge as its torque ramps up, so the lid swings open.

The fields: the lid and the hook are `hinge` bodies with their `mass`,
`com` and `inertia` (from `make_meshes.py`, which writes their meshes
and prints them; the scene carries them rounded, and its derivations
read the scene's), each about -y so that a positive turn opens it. The
lid's front edge is its `nose`, a `face` guide on its top whose `point`
is where it touches; the hook's underside is its `tooth`, a `face`
guide facing down. The contact is one entry of `contacts`:
its `name` (`catch`), the convex side's body and guide (`body_a`,
`guide_a`: the lid's nose, a point) and the flat side's (`body_b`,
`guide_b`: the hook's tooth), and the `mu` between them (left out, the
friction table's for the two bodies' materials). A face guide used as
`guide_a` stands for its `point`; a `cylinder` (a pin, a round tip), an
`edge` (a rounded rim) and, on the flat side, a `bore` make the other
pairs (`model.md`, "Contacts"). The hook's seat is a stop, as step 4's
lever's is, and both springs are `springs` entries naming a
`joint`. Guides need meshes: each body with a guide has one, and the
scene gives `mesh_deflection`. A scene with a contact is version 11 of
the format (`scene-format.md`). The run writes each contact's normal
force, friction (a world vector), gap and point, `contact_normal`,
`contact_friction`, `contact_gap` and `contact_point` (`outputs.md`),
and its `contact_close` and `contact_open` events.

`examples/17-latch/scene.json`:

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
     "name": "seat",
     "point": [
      0.0045,
      0,
      0.014
     ],
     "normal": [
      -1,
      0,
      0
     ],
     "u": [
      0,
      0,
      1
     ],
     "u0": -0.002,
     "u1": 0.002,
     "v0": -0.005,
     "v1": 0.005
    }
   ]
  },
  {
   "name": "Hook",
   "kind": "hinge",
   "mesh": "hook.stl",
   "material": "default",
   "position": [
    0.002,
    0,
    0.01
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.0056,
   "com": [
    0.00016,
    0,
    -0.0027
   ],
   "inertia": [
    [
     1.8e-07,
     0,
     -1.1e-08
    ],
    [
     0,
     1.4e-07,
     0
    ],
    [
     -1.1e-08,
     0,
     6e-08
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ],
   "guides": [
    {
     "kind": "face",
     "name": "tooth",
     "point": [
      -0.002,
      0,
      -0.01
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
     "u0": -0.002,
     "u1": 0.0045,
     "v0": -0.005,
     "v1": 0.005
    },
    {
     "kind": "face",
     "name": "back",
     "point": [
      0.0025,
      0,
      0.004
     ],
     "normal": [
      1,
      0,
      0
     ],
     "u": [
      0,
      0,
      1
     ],
     "u0": -0.002,
     "u1": 0.002,
     "v0": -0.005,
     "v1": 0.005
    }
   ]
  },
  {
   "name": "Lid",
   "kind": "hinge",
   "mesh": "lid.stl",
   "material": "default",
   "position": [
    -0.1,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.0486,
   "com": [
    0.05,
    0,
    -0.0015
   ],
   "inertia": [
    [
     1.462e-05,
     0,
     0
    ],
    [
     0,
     4.054e-05,
     0
    ],
    [
     0,
     0,
     5.508e-05
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ],
   "guides": [
    {
     "kind": "face",
     "name": "nose",
     "point": [
      0.1,
      0,
      0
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
     "u0": -0.004,
     "u1": 0,
     "v0": -0.005,
     "v1": 0.005
    }
   ]
  }
 ],
 "drives": [
  {
   "body": "Hook",
   "type": "motor",
   "stall_torque": 0.1,
   "noload_speed": 20,
   "duty": [
    [
     0,
     0
    ],
    [
     0.8,
     0.8
    ],
    [
     1.5,
     0.8
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "springs": [
  {
   "name": "hook_spring",
   "joint": "Hook",
   "stiffness": 0.08,
   "rest": -0.1
  },
  {
   "name": "lid_spring",
   "joint": "Lid",
   "stiffness": 0.5,
   "damping": 0.02,
   "rest": 1.5
  }
 ],
 "stops": [
  {
   "body_a": "Frame",
   "face_a": "seat",
   "body_b": "Hook",
   "face_b": "back"
  }
 ],
 "contacts": [
  {
   "name": "catch",
   "body_a": "Lid",
   "guide_a": "nose",
   "body_b": "Hook",
   "guide_b": "tooth",
   "mu": 0.2
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 1.5,
  "output_rate": 1000
 },
 "mesh_deflection": 1e-06
}
```

Check it and run it:

```
involve check docs/examples/17-latch/scene.json
involve run docs/examples/17-latch/scene.json --out latch-run
```

The check passes with no finding. The run's events are the contact's
`contact_close`, at the first frame after the start (its force is zero
at frame 0), and its `contact_open` when the hook's tooth clears the
lid's edge:

- The latch holds the lid with the motor at rest: the nose presses up on the tooth with the lid spring's moment less the lid's weight's over the nose's arm, N = (k theta_rest - m g d) / L = 7.261617 N, the contact's `contact_normal` at 0.2 s within 0.000001 N (`contact_normal[catch]@t=0.2`).
- The lid does not move while it is held: its `q` at 0.35 s is its `q` at the start, 0 within 0.000000001 rad (`q[Lid]@t=0.35 - q[Lid]@first`).
- The motor opens the hook at the release torque N (mu a + b) + k_h (0 - theta_h) + m_h g x_h = 0.03706 N m, the hook's friction and the nose's closing moment, its spring's preload and its weight's, read as the motor's `motor_torque` at the time the hook's `q` passes 0.000001 rad, within 0.0001 N m (`at(motor_torque[Hook], last_below(q[Hook], 0.000001))`).
- Let go, the lid swings open and rests where its spring's moment holds its weight's, k (theta_rest - theta) = m g (d cos(theta) + e sin(theta)): its `q` 1.494962 rad within 0.000001 rad (`q[Lid]@last`).

`examples/17-latch/README.md` derives each from the scene: the holding
force from the lid's balance about its hinge (the nose's friction runs
through it), the release torque from the hook's balance about its pivot
as it leaves its seat, and the open lid's angle from its spring's moment
against its weight's.

### A cam, whole

The sketch: a cam shaft. A small gearmotor (0.05 N m at stall, 40 rad/s
unloaded) turns a shaft carrying an eccentric cam, 5 mm off centre, under
a 100 g follower on a slide that a compression spring and its weight hold
down on it, and beside it a ratchet wheel of one tooth under a pawl its
weight holds down. The cam must lift the follower 10 mm a turn without
throwing it, and when the motor's duty falls to zero the ratchet must
stop the follower's spring turning the shaft back.

The fields: the shaft is a `hinge` with its `inertia` (the motor does not
give the motion), the follower a `slide` with its `mass`, the pawl a
`hinge` with its `mass` and `com`. The cam is one entry of
`laws`: its `name` (`lift`), the body whose coordinate the table
reads (`body_a`, the shaft) and the one it bounds (`body_b`, the
follower), its `sense` (`">="`: the follower stays at or above the
table), and its `profile`, rows of (shaft angle, lift): here the
eccentric's e (1 - cos(theta)) each sixteenth of a turn, read as a
spline (`interp`) and repeated each turn (`period`, the rows' span,
whose last row's lift is its first's). The ratchet is a second entry on
the same shaft: its table one tooth, a ramp from its foot to its crest
and a steep face back down, linear between rows, also repeated each
turn. A law's `point`, on `body_b`, is where the two touch: what the
viewer marks on the drawn profile, and where friction acts if the law
has a `mu`. The return is a spring as in "A return spring, whole"
(`examples/10-spring/`), here laid compressed (a negative `preload`).
A scene with a law is version 12 of the format (`scene-format.md`).
The run writes each law's force on `body_b`, its reaction on `body_a`,
its gap and its opens and closes so far, `law_force`, `law_reaction`,
`law_gap`, `law_opens` and `law_closes` (`outputs.md`), and its
`law_open` and `law_close` events.

`examples/18-cam/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Frame",
   "kind": "fixed",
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
   ]
  },
  {
   "name": "Cam",
   "kind": "hinge",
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
   "mass": 0.03,
   "inertia": [
    [
     1e-05,
     0,
     0
    ],
    [
     0,
     2e-05,
     0
    ],
    [
     0,
     0,
     1e-05
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ]
  },
  {
   "name": "Follower",
   "kind": "slide",
   "material": "default",
   "position": [
    0,
    0,
    0.02
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Pawl",
   "kind": "hinge",
   "material": "default",
   "position": [
    -0.03,
    0.015,
    0.02
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.01,
   "com": [
    0.02,
    0,
    0
   ],
   "inertia": [
    [
     1e-07,
     0,
     0
    ],
    [
     0,
     1e-06,
     0
    ],
    [
     0,
     0,
     1e-06
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ]
  }
 ],
 "drives": [
  {
   "body": "Cam",
   "type": "motor",
   "stall_torque": 0.05,
   "noload_speed": 40,
   "duty": [
    [
     0,
     1
    ],
    [
     0.6,
     1
    ],
    [
     0.62,
     0.12
    ],
    [
     1.4,
     0.12
    ],
    [
     3.4,
     0
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "springs": [
  {
   "name": "return",
   "body_a": "Follower",
   "point_a": [
    0,
    0,
    0
   ],
   "body_b": "Frame",
   "point_b": [
    0,
    0,
    0.06
   ],
   "stiffness": 20,
   "preload": -0.2
  }
 ],
 "laws": [
  {
   "name": "lift",
   "body_a": "Cam",
   "body_b": "Follower",
   "sense": ">=",
   "interp": "spline",
   "period": 6.283185307179586,
   "point": [
    0,
    0,
    0
   ],
   "profile": [
    [
     0,
     0
    ],
    [
     0.39269908169872414,
     0.000380602
    ],
    [
     0.7853981633974483,
     0.001464466
    ],
    [
     1.1780972450961724,
     0.003086583
    ],
    [
     1.5707963267948966,
     0.005
    ],
    [
     1.9634954084936207,
     0.006913417
    ],
    [
     2.356194490192345,
     0.008535534
    ],
    [
     2.748893571891069,
     0.009619398
    ],
    [
     3.141592653589793,
     0.01
    ],
    [
     3.5342917352885173,
     0.009619398
    ],
    [
     3.9269908169872414,
     0.008535534
    ],
    [
     4.319689898685965,
     0.006913417
    ],
    [
     4.71238898038469,
     0.005
    ],
    [
     5.105088062083414,
     0.003086583
    ],
    [
     5.497787143782138,
     0.001464466
    ],
    [
     5.890486225480862,
     0.000380602
    ],
    [
     6.283185307179586,
     0
    ]
   ]
  },
  {
   "name": "hold",
   "body_a": "Cam",
   "body_b": "Pawl",
   "sense": ">=",
   "period": 6.283185307179586,
   "point": [
    0.03,
    0,
    0
   ],
   "profile": [
    [
     0.7853981633974483,
     -0.16493361431346412
    ],
    [
     7.058583470577035,
     0.02326194490192346
    ],
    [
     7.0685834705770345,
     -0.16493361431346412
    ]
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 3.6,
  "output_rate": 2000
 }
}
```

Check it and run it:

```
involve check docs/examples/18-cam/scene.json
involve run docs/examples/18-cam/scene.json --out cam-run
```

The check passes with no finding; it notes that a motor's rate is not
known before the run, so the follower's lift-off is not judged there.
The run's events are the pawl's: a `law_open` as it leaves the tooth's
crest and a `law_close` as it lands beyond the face, once a turn. The
follower never leaves its cam:

- The follower rides its cam's table: where the cam has turned a quarter turn, `q[Cam]` 1.5707963267948966 rad on its first turn, the follower's `q` is the table's row there, 0.005 m, within 0.000001 m (`at(q[Follower], last_below(q[Cam], 1.5707963267948966))`).
- The follower rides its cam's table: where the cam has turned half a turn, to its nose, `q[Cam]` 3.141592653589793 rad on its first turn, the follower's `q` is the table's row there, 0.01 m, within 0.000001 m (`at(q[Follower], last_below(q[Cam], 3.141592653589793))`).
- The follower rides its cam's table: where the cam has turned three quarters of a turn, `q[Cam]` 4.71238898038469 rad on its first turn, the follower's `q` is the table's row there, 0.005 m, within 0.000001 m (`at(q[Follower], last_below(q[Cam], 4.71238898038469))`).
- At the nose the follower's force is its return's less what the table's curvature asks, F_n - m |f''| w^2, so it would leave the cam at w* = sqrt(F_n / (m |f''|)) = 52.22 rad/s: read at the second nose from the cam's speed and the law's force there, w / sqrt(1 - law_force / F_n) with F_n = 1.381 N, within 0.1 rad/s (`at(v[Cam], last_below(q[Cam], 3 * 3.141592653589793)) / sqrt(1 - at(law_force[lift], last_below(q[Cam], 3 * 3.141592653589793)) / 1.381)`).
- With the duty at zero the ratchet holds the cam on its rise: the pawl's `law_reaction` is the follower's push turned through the table's slope at the face, F(f(pi/4)) f'(pi/4) = 0.004278444 N m, within 0.00000001 N m, newton_tol, the tolerance in N m of the cam's own row (`law_reaction[hold]@last`).
- The pawl, seated at its tooth's foot, presses with its weight's moment, m_p g c cos(q_p) = 0.00193537 N m, its `law_force`, within 0.00000001 N m (`law_force[hold]@last`).
- The cam does not move while it is held: its `q` at the end is its `q` at 3.5 s, 0 within 0.000000001 rad (`q[Cam]@last - q[Cam]@t=3.5`).

`examples/18-cam/README.md` derives each from the scene: the lift from
the table's rows, w* from the spline's curvature at the nose and the
return there, the read's tolerance from the frames either side of the
nose, the motor's top speed under w*, and the hold from the shaft's
balance at the tooth's foot.

### An arm, whole

The sketch: a printed arm. An upper arm 200 mm long on a shoulder pin,
a forearm 200 mm long on an elbow pin at its end, and a 200 g load at the
forearm's tip; a small gearmotor at each joint (3 N m and 1 N m at
stall). The motors lift the arm from hanging, and the arm must hold
where they stop. The pins are printed PLA, 4 mm and 3 mm across; what
does each carry, and will it hold?

The fields: each link is a `hinge` with its `mass`, `com` and `inertia`
(the motors do not give the motion), the forearm's `parent` the upper
arm, so its angle is its own at the elbow (step 6's chain). The load is
a `fixed` body whose `parent` is the forearm: carried rigidly at the
tip. Each joint has a `motor` whose `duty` ramps from zero. Each joint's
`joints` entry gives its `mu` and its `pin`: the pin's `radius`
is the radius the joint's friction acts at, `mu` x the radius x the
pin's load, and its `material`, `break_load` and `safety_factor` are
what the design check holds that load to (`break_load` over
`safety_factor` is the pin's limit, as a cord's). A scene with a pin is
version 13 of the format (`scene-format.md`), and `design_check` true
makes the check's findings stop the run. The run writes each body's
joint reaction, `reaction_force` and `reaction_moment`, every frame
(`outputs.md`): the force across a hinge's axis is its pin's load.

`examples/19-arm/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Upper",
   "kind": "hinge",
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
   "mass": 0.15,
   "com": [
    0,
    0,
    -0.1
   ],
   "inertia": [
    [
     0.0005,
     0,
     0
    ],
    [
     0,
     0.0005,
     0
    ],
    [
     0,
     0,
     1e-06
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ]
  },
  {
   "name": "Fore",
   "kind": "hinge",
   "material": "default",
   "position": [
    0,
    0,
    -0.2
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.1,
   "com": [
    0,
    0,
    -0.1
   ],
   "inertia": [
    [
     0.00033,
     0,
     0
    ],
    [
     0,
     0.00033,
     0
    ],
    [
     0,
     0,
     1e-06
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ],
   "parent": "Upper"
  },
  {
   "name": "Load",
   "kind": "fixed",
   "material": "default",
   "position": [
    0,
    0,
    -0.4
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.2,
   "inertia": [
    [
     1e-05,
     0,
     0
    ],
    [
     0,
     1e-05,
     0
    ],
    [
     0,
     0,
     1e-05
    ]
   ],
   "parent": "Fore"
  }
 ],
 "drives": [
  {
   "body": "Upper",
   "type": "motor",
   "stall_torque": 3,
   "noload_speed": 20,
   "duty": [
    [
     0,
     0
    ],
    [
     2,
     0.35
    ]
   ],
   "stall_fraction": 0.05
  },
  {
   "body": "Fore",
   "type": "motor",
   "stall_torque": 1,
   "noload_speed": 20,
   "duty": [
    [
     0,
     0
    ],
    [
     2,
     0.4
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "joints": [
  {
   "body": "Upper",
   "mu": 0.3,
   "pin": {
    "radius": 0.002,
    "material": "pla",
    "break_load": 300,
    "safety_factor": 3
   }
  },
  {
   "body": "Fore",
   "mu": 0.3,
   "pin": {
    "radius": 0.0015,
    "material": "pla",
    "break_load": 150,
    "safety_factor": 3
   }
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 6,
  "output_rate": 100
 },
 "design_check": true
}
```

Check it and run it:

```
involve check docs/examples/19-arm/scene.json
involve run docs/examples/19-arm/scene.json --out arm-run
```

The check passes with no finding: at rest each pin carries the weights
beyond it, far under its limit. It notes that the motors prescribe no
angle, so it judges the arm at its scene pose. The run has no events:

- At the first frame the arm hangs still and the shoulder's pin carries every body beyond it, (0.15 + 0.1 + 0.2) x 9.81 = 4.4145 N within 0.000000001 N (`reaction_force[Upper]@first`).
- and the elbow's pin the forearm and the load, (0.1 + 0.2) x 9.81 = 2.943 N within 0.000000001 N (`reaction_force[Fore]@first`).
- Held still at the end, the shoulder's pin carries the same 4.4145 N within 0.000000001 N (`reaction_force[Upper]@last`).
- and the elbow's pin the same 2.943 N within 0.000000001 N (`reaction_force[Fore]@last`).
- While the arm lifts, the shoulder's pin peaks above its weights but under a tenth over them: 4.4145 to 4.85595 N, read as 4.635225 within 0.220725 N (`max(reaction_force[Upper])`).
- and the elbow's 2.943 to 3.2373 N, read as 3.09015 within 0.14715 N (`max(reaction_force[Fore])`).
- While the shoulder turns, its friction is mu x pin_radius x its pin's load against the motion: friction over load is -0.3 x 0.002 = -0.0006 within 0.0000001 (`friction[Upper|]@t=0.5 / reaction_force[Upper]@t=0.5`).
- and the elbow's -0.3 x 0.0015 = -0.00045 within 0.0000001 (`friction[Fore|]@t=0.5 / reaction_force[Fore]@t=0.5`).
- Held, the forearm stands where its motor's stall torque meets its weights' moment about the elbow: at asin(0.4 x 1 / (9.81 x (0.1 x 0.1 + 0.2 x 0.2))) = 0.953583 rad from hanging, within the elbow's friction band, 0.0047 rad (`q[Upper]@last + q[Fore]@last`).

`examples/19-arm/README.md` derives each from the scene: the pins' loads
from the masses each joint carries, the peak's band from the share the
design check leaves, the friction's ratio from each pin's `mu` and
radius, the lag's gain under `solver.pin_lag_gain`, and the forearm's
rest from its motor's stall torque and its friction band.

A pin printed lying down, its layers across the load, is weaker than one printed upright, by a few times. With the elbow's pin undersized, its `break_load` 5 N (a figure chosen to show the refusal, not a printed pin's): at a `safety_factor` of 2 its limit, 2.5 N, is under the 2.943 N it carries at rest, and `involve check` exits 2 with the `pin_load` finding as a REFUSE:

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 1 refuse, 0 warn, 0 noted (17 poses)
  level   class     region            t (s)  reason
  REFUSE  pin_load  body Fore/pin    0.0000  the radial load on its pin is 2.9430 N at t = 0.0000 s, past its limit 2.5000 N (break_load 5.0000 N / safety_factor 2) on a 1.500 mm radius pin
          -> a pin whose break_load is over 5.8860 N at safety_factor 2, over 11.7720 N to clear the warning too (a thicker pin or a stronger material), or less load across it
  note: stroke: rest and 16 poses over 0 - 6 s; drives: Upper (motor), Fore (motor); a motor alone prescribes no angle, so Upper, Fore held at rest
  note: pin_load: each pin's load is the quasi-static reaction across its joint: the weights, the loads and the springs at each pose; stops, contacts, pins and slots, laws, couplings, the joints' friction and the bodies' inertia are left out (the run's reaction_force has them, and its dynamic peak)
refused to start: the design check found 1 REFUSE finding(s)
```

and `involve run` refuses to start with the same finding.

### A belt, whole

The sketch: a slow display turntable. A small gearmotor at the side
turns a 16 mm pulley, and a 3 mm polyurethane round belt runs from it
round a 64 mm groove on the turntable's hub; a spring-loaded idler on a
slide holds the belt's slack side. The turntable should turn at a
quarter of the motor's speed, and a hand on its rim should make the
belt slip before anything breaks: at what torque does it let go?

The fields: the motor's pulley and the turntable are each a `hinge`
about +z with its `inertia`, and the belt is a cord with `closed` true
over three `wrap` nodes, the motor's, the turntable's and the idler's,
each axis +z so the belt runs round the outside of all three
(`model.md`, "Cords"). The idler is a `hinge` whose `parent` is the
`Carriage`, a `slide` along +y, and the spring `tensioner` pulls the
carriage out. The idler's radius is half the width from the motor
pulley's far side to the turntable's, so both its spans run along the
slide and each carries half the spring's pull. The belt is laid at a
`pretension` of half the spring's `preload`, so the carriage starts in
balance. The motor's `duty` ramps to -0.35, the sense that makes the
span from the motor to the turntable the tight side, and a load on
the turntable's rim rises from 0.5 s. A scene with a belt is version 14
of the format (`scene-format.md`).

`examples/20-belt/scene.json`:

```json
{
 "involve_scene": 19,
 "friction": [
  [
   "belt",
   "pla",
   0.4
  ]
 ],
 "bodies": [
  {
   "name": "Frame",
   "kind": "fixed",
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
   ]
  },
  {
   "name": "Motor",
   "kind": "hinge",
   "material": "pla",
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
   "mass": 0.01,
   "inertia": [
    [
     1e-06,
     0,
     0
    ],
    [
     0,
     1e-06,
     0
    ],
    [
     0,
     0,
     1e-06
    ]
   ],
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Table",
   "kind": "hinge",
   "material": "pla",
   "position": [
    0.06,
    0,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.2,
   "inertia": [
    [
     0.0005,
     0,
     0
    ],
    [
     0,
     0.0005,
     0
    ],
    [
     0,
     0,
     0.001
    ]
   ],
   "axis": [
    0,
    0,
    1
   ]
  },
  {
   "name": "Carriage",
   "kind": "slide",
   "material": "default",
   "position": [
    0.042,
    0.1,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.02,
   "axis": [
    0,
    1,
    0
   ]
  },
  {
   "name": "Idler",
   "kind": "hinge",
   "material": "pla",
   "position": [
    0.042,
    0.1,
    0
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.02,
   "inertia": [
    [
     1.25e-05,
     0,
     0
    ],
    [
     0,
     1.25e-05,
     0
    ],
    [
     0,
     0,
     2.5e-05
    ]
   ],
   "axis": [
    0,
    0,
    1
   ],
   "parent": "Carriage"
  }
 ],
 "drives": [
  {
   "body": "Motor",
   "type": "motor",
   "stall_torque": 0.03,
   "noload_speed": 1,
   "duty": [
    [
     0,
     0
    ],
    [
     0.05,
     -0.35
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "belt",
   "closed": true,
   "EA": 200,
   "diameter": 0.003,
   "material": "belt",
   "damping": 0.04,
   "pretension": 5,
   "nodes": [
    {
     "type": "wrap",
     "body": "Motor",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      0,
      1
     ],
     "radius": 0.008
    },
    {
     "type": "wrap",
     "body": "Table",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      0,
      1
     ],
     "radius": 0.032
    },
    {
     "type": "wrap",
     "body": "Idler",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      0,
      1
     ],
     "radius": 0.05
    }
   ]
  }
 ],
 "springs": [
  {
   "name": "tensioner",
   "body_a": "Carriage",
   "point_a": [
    0,
    0,
    0
   ],
   "point_b": [
    0.042,
    0.2,
    0
   ],
   "stiffness": 200,
   "preload": 10
  }
 ],
 "loads": [
  {
   "body": "Table",
   "point": [
    0.05,
    0,
    0
   ],
   "force": [
    [
     0,
     0,
     0,
     0
    ],
    [
     0.5,
     0,
     0,
     0
    ],
    [
     1.5,
     0,
     3,
     0
    ]
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 1.2,
  "output_rate": 1000
 },
 "design_check": true
}
```

Check it and run it:

```
involve check docs/examples/20-belt/scene.json
involve run docs/examples/20-belt/scene.json --out belt-run
```

The check passes with no finding: the motor at its duty drives up to
0.0105 N m, under the 0.023324427 N m the belt grips its pulley for at
rest. The run has one event, `route_slip` on the motor's pulley, where
the belt lets go:

- Before the load, with the tensions steady, the turntable turns at r1 / r2 = 0.008 / 0.032 = 0.25 of the motor's speed, within 0.000001 (`v[Table]@t=0.5 / v[Motor]@t=0.5`).
- and the motor at its duty's share of its no-load speed, -0.35 x 1 = -0.35 rad/s within 0.000001 rad/s (`v[Motor]@t=0.5`).
- Loaded, the slack side is held at half the tensioner spring's pull, whatever the tight side carries: slack side x 2 / the spring's force is 1 within 0.0001 (`tension[belt:2]@t=1.1 * 2 / spring_force[tensioner]@t=1.1`).
- The belt slips on the motor's pulley, the smaller mu theta: sliding, its tight side is e^(0.4 x 1.159279) = 1.58996 times its slack side, within 0.00001 (`tension[belt:0]@last / tension[belt:2]@last`).
- The torque the belt carries at the turntable when it slips, (tight side - the turntable's other side) x r2, is r2 dT = 0.093298 N m within 0.0001 N m (`(at(tension[belt:0], first_below(slide[belt:0], -0.000000001)) - at(tension[belt:1], first_below(slide[belt:0], -0.000000001))) * 0.032`).
- The load's torque at that moment, its force rising at 3 N/s from 0.5 s times its 0.05 m arm, is that and what spins the turntable up, 0.093610 N m within 0.00015 N m (`3 * (first_below(slide[belt:0], -0.000000001) - 0.5) * 0.05`).

`examples/20-belt/README.md` derives each from the scene: the ratio
from the pulleys' radii, the wrap angles from the line of centres, the
slack side from the carriage's balance, the slip torque from the
tensioner's grip with the spring's relaxation as the belt stretches,
and the load's share that spins the turntable up from the motor's
torque line.

At full duty the motor drives up to its stall torque, 0.03 N m, past the 0.023324427 N m the belt grips its pulley for at rest, and `involve check` exits 2 with the `belt` finding as a REFUSE:

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 1 refuse, 0 warn, 0 noted (17 poses)
  level   class  region          t (s)  reason
  REFUSE  belt  belt/node 0    0.0000  the motor on Motor drives backward up to 0.030000000 N m and the belt grips Motor for 0.023324427 N m at the motor's pulley before it slips (the capstan limit at rest)
          -> the belt's tension at rest (its pretension, or its tensioner's force) times at least 1.2862, more wrap or friction at Motor, or a toothed pulley
  note: stroke: rest and 16 poses over 0 - 1.2 s; drives: Motor (motor); a motor alone prescribes no angle, so Motor held at rest
refused to start: the design check found 1 REFUSE finding(s)
```

and `involve run` refuses to start with the same finding.

### A gimbal, whole

The sketch: a camera on a boat. The deck rolls and pitches under it,
and the camera should stay level: a two-axis gimbal on the deck, its
two motors turning it back by as much as the deck turns. How level does
it hold, and what does the motor under the camera's weight carry?

The fields: the deck is a `universal` on the world, rolled about x and
pitched about y by two `angle` tables, one on each coordinate (`"on":
"a"` and `"on": "b"`). The gimbal is a `universal` whose `parent` is the
deck, 0.1 m over it, with the deck's two axes in the other order, y then
x, and its tables the deck's turned back: its a the negative of the
deck's b, its b the negative of the deck's a, at the same rows. A
universal turns about `axis_a` first and then about `axis_b` as that turn
carried it, so turning back the deck's roll-then-pitch takes the pitch
first. The camera is a `fixed` body on the gimbal, 20 mm forward of its
point, so the gimbal's motor holds its weight's moment. Its lead from
the deck is the camera's cable, laid slack. A scene with a
joint of more than one coordinate is version 15 of the format
(`scene-format.md`).

`examples/21-gimbal/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Frame",
   "kind": "fixed",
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
   ]
  },
  {
   "name": "Deck",
   "kind": "universal",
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
   "mass": 2,
   "com": [
    0,
    0,
    0.02
   ],
   "inertia": [
    [
     0.01,
     0,
     0
    ],
    [
     0,
     0.01,
     0
    ],
    [
     0,
     0,
     0.02
    ]
   ],
   "point": [
    0,
    0,
    0
   ],
   "axis_a": [
    1,
    0,
    0
   ],
   "axis_b": [
    0,
    1,
    0
   ]
  },
  {
   "name": "Gimbal",
   "kind": "universal",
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
   "mass": 0.1,
   "com": [
    0,
    0,
    0.1
   ],
   "inertia": [
    [
     0.0001,
     0,
     0
    ],
    [
     0,
     0.0001,
     0
    ],
    [
     0,
     0,
     0.0001
    ]
   ],
   "point": [
    0,
    0,
    0.1
   ],
   "axis_a": [
    0,
    1,
    0
   ],
   "axis_b": [
    1,
    0,
    0
   ],
   "parent": "Deck"
  },
  {
   "name": "Camera",
   "kind": "fixed",
   "material": "default",
   "position": [
    0.02,
    0,
    0.12
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.3,
   "inertia": [
    [
     0.0002,
     0,
     0
    ],
    [
     0,
     0.0003,
     0
    ],
    [
     0,
     0,
     0.0003
    ]
   ],
   "parent": "Gimbal"
  }
 ],
 "drives": [
  {
   "body": "Deck",
   "type": "angle",
   "on": "a",
   "angle": [
    [
     0,
     0
    ],
    [
     1,
     0.2
    ],
    [
     2,
     -0.15
    ],
    [
     3,
     0.1
    ],
    [
     4,
     0
    ]
   ],
   "stall_fraction": 0.05
  },
  {
   "body": "Deck",
   "type": "angle",
   "on": "b",
   "angle": [
    [
     0,
     0
    ],
    [
     1,
     0.1
    ],
    [
     2,
     0.12
    ],
    [
     3,
     -0.1
    ],
    [
     4,
     0
    ]
   ],
   "stall_fraction": 0.05
  },
  {
   "body": "Gimbal",
   "type": "angle",
   "on": "a",
   "angle": [
    [
     0,
     0
    ],
    [
     1,
     -0.1
    ],
    [
     2,
     -0.12
    ],
    [
     3,
     0.1
    ],
    [
     4,
     0
    ]
   ],
   "stall_fraction": 0.05
  },
  {
   "body": "Gimbal",
   "type": "angle",
   "on": "b",
   "angle": [
    [
     0,
     0
    ],
    [
     1,
     -0.2
    ],
    [
     2,
     0.15
    ],
    [
     3,
     -0.1
    ],
    [
     4,
     0
    ]
   ],
   "stall_fraction": 0.05
  }
 ],
 "cords": [
  {
   "name": "lead",
   "EA": 500,
   "diameter": 0.003,
   "damping": 0.002,
   "slack": 0.05,
   "nodes": [
    {
     "type": "end",
     "body": "Deck",
     "point": [
      0.03,
      0,
      0.02
     ]
    },
    {
     "type": "end",
     "body": "Camera",
     "point": [
      0,
      0,
      -0.02
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 4,
  "output_rate": 100
 },
 "solver": {
  "step": 0.001
 }
}
```

Check it and run it:

```
involve check docs/examples/21-gimbal/scene.json
involve run docs/examples/21-gimbal/scene.json --out gimbal-run
```

The check passes with no finding, and the run has no event:

- The camera stays level while the deck rolls and pitches under it: its tilt, the angle its z axis makes with the world's, is 0 within 1e-12 rad at every frame (`max(tilt[Camera])`).
- while the deck tilts by up to acos(cos 0.2 x cos 0.1) = 0.223307 rad, at 1 s, within 0.000001 rad (`max(tilt[Deck])`).
- The gimbal's drive on its first axis holds the camera's weight 0.02 m off the gimbal's point, about that axis tilted by the deck's roll, less the share the point's swing takes: at 3.5 s, -m d (g cos a - w^2 h) = -0.3 x 0.02 x (9.81 x cos 0.05 - 0.02 x 0.1) = -0.058774 N m within 0.000002 N m (`drive[Gimbal:a]@t=3.5`).
- The camera's lead never comes taut: its tension is 0 within 0.000001 N (`max(tension[lead:0])`).

`examples/21-gimbal/README.md` derives each from the scene: the camera
level from the two universals' maps composed, the deck's tilt from its
z axis turned, and the holding torque from the camera's weight moment
about the gimbal's first axis as the deck carries it, less the share
the gimbal's point takes as it swings on the deck.

Undo the deck's turns in the deck's own order, the gimbal about x then y with its two tables swapped, and the camera is off by the turns' commutator:

- it tilts by up to 0.002224 rad, at 1 s, within 0.000001 rad: third order in the deck's angles, where the order the turns are undone in is all that changed (`max(tilt[Camera])`).

### A lid, whole

The sketch: a printed box whose lid closes softly and stays shut. The
lid rides a torsion spring that carries part of its weight, a small air
damper under it slows it, it lands on a rubber pad, and a magnet in the
box's rim holds it there. Let go open, how long does it take to close,
and how hard must a finger pull its front edge to open it again?

The fields: the lid is a `hinge` about -y through the box's edge, so a
positive q lifts its free end, laid open by its `quaternion`: a turn of
phi0 = 1.047198 rad (60 degrees) about -y. Its frame's x runs along the
lid, so its force laws' lid points are on that line, each over its world
point at the seat. Its torsion spring is a joint spring (`model.md`,
"Springs") with its `rest` 0.4 rad past the lay, so its rest over the seat
is phi_r = 1.447198 rad. The damper `soft` is 30 mm from the hinge, 20 mm
long at the seat; the pad `pad` 80 mm out, its free length the 5 mm it
stands at the seat; the magnet `catch` 90 mm out, 0.5 mm from its plate
when the lid is shut (the cover between them). The finger is a load at
the front edge, 100 mm out, pulling up 0.2 N more each second from 1.5 s.
The lid's inertia about its hinge is J = 1.650e-4 kg m^2, its own about
its centre of mass and m d^2. The box and its bracket carried a slack
stay, which a scene needed before 2.0.0 and needs no longer: `involve
migrate` dropped the three. A scene
with a force law is version 16 of the format (`scene-format.md`).

`examples/22-lid/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Lid",
   "kind": "hinge",
   "material": "default",
   "position": [
    0.0,
    0.0,
    0.0
   ],
   "quaternion": [
    0,
    -0.5,
    0,
    0.8660254037844386
   ],
   "mass": 0.05,
   "com": [
    0.05,
    0,
    0
   ],
   "inertia": [
    [
     1e-06,
     0,
     0
    ],
    [
     0,
     4e-05,
     0
    ],
    [
     0,
     0,
     4e-05
    ]
   ],
   "axis": [
    0,
    -1,
    0
   ]
  }
 ],
 "springs": [
  {
   "name": "torsion",
   "joint": "Lid",
   "stiffness": 0.01,
   "rest": 0.4
  }
 ],
 "forces": [
  {
   "kind": "damper",
   "name": "soft",
   "body_a": "Lid",
   "point_a": [
    0.03,
    0,
    0
   ],
   "point_b": [
    0.03,
    0,
    -0.02
   ],
   "damping": 10
  },
  {
   "kind": "bumper",
   "name": "pad",
   "body_a": "Lid",
   "point_a": [
    0.08,
    0,
    0
   ],
   "point_b": [
    0.08,
    0,
    -0.005
   ],
   "stiffness": 2000,
   "damping": 10,
   "rest_length": 0.005
  },
  {
   "kind": "magnet",
   "name": "catch",
   "body_a": "Lid",
   "point_a": [
    0.09,
    0,
    0
   ],
   "point_b": [
    0.09,
    0,
    -0.0005
   ],
   "F0": 0.5,
   "g0": 0.002
  }
 ],
 "loads": [
  {
   "body": "Lid",
   "point": [
    0.1,
    0,
    0
   ],
   "force": [
    [
     0,
     0,
     0,
     0
    ],
    [
     1.5,
     0,
     0,
     0
    ],
    [
     3.5,
     0,
     0,
     0.4
    ]
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 3.6,
  "output_rate": 1000
 },
 "solver": {
  "step": 0.0001
 }
}
```

Check it and run it:

```
involve check docs/examples/22-lid/scene.json
involve run docs/examples/22-lid/scene.json --out lid-run
```

The check passes with no finding. The run has two events: the pad's
`bumper_strike` as the lid lands, and the magnet's `magnet_release` as
the finger pulls the lid off, once its pull falls under half its `F0`:

- Let go 60 degrees open, the lid closes under its weight less its torsion spring's moment, slowed by the damper and drawn in by the magnet over its last millimetres, and lands on its pad, the bumper's length falling under its free length 0.005 m, at 0.6978 s within 0.0005 s (`first_below(force_law_length[pad], 0.005)`).
- The finger's pull, 0.2 N a second from 1.5 s, lifts it off its pad, the bumper back at its free length, at (m g d + F0 (g0 / (g0 + g))^2 a - k phi_r) / r = 0.3885 N within 0.002 N: the release force (`(last_below(force_law_length[pad], 0.005) - 1.5) * 0.2`).

Where they come from. The closing time is the lid's equation of motion
about its hinge, J phi'' = -m g d cos phi + k (phi_r - phi) less each
force law's pull times the rate its length changes with phi, integrated
from the lay at rest; the damper's time constant, J over c (dL/dphi)^2,
is a few hundredths of a second, so the lid closes at nearly the speed
its moments and the damper balance at, until the magnet draws it in over
its last millimetres. The run's step is first order, and the claim's
tolerance holds the run to it. The release force is the moments at the seat, where
every line is vertical: the magnet holds with F0 (g0 / (g0 + g))^2 = 0.320000 N
at its 0.5 mm gap, and the finger must carry that on the magnet's lever,
the weight's moment, less the spring's: (0.05 x 9.81 x 0.05 + 0.320000 x 0.09 - 0.01 x 1.447198) / 0.1 = 0.388530 N.
The run reads it as the ramp's force when the pad is back at its free
length, which the two dampers delay a little as the pad relaxes under
the ramp: (c_b b^2 + c_d c_l^2) rate / (k_b b^2) = 0.00114 N, inside the
claim's tolerance. `the_lids_closing_time_and_release_force_are_derived_from_its_scene`
computes both from the scene and holds this section and `claims.json`
to them.

A magnet too weak to hold its lid against what opens it is a design
check WARN (class `spring`, region `force <name>`; `model.md`, "The design check"), and a bumper given
a `rest_length` longer than it is laid is refused (65) unless it says
its `preload`.

### A mechanism from shapes alone

The sketch: the counterweight above, drawn without CAD. A maker with no
mesh file still wants to see the parts: a beam across the top, a sheave
under it, a car and a counterweight on the cord. How does the scene say
what each looks like, and does that change the run?

The fields: each body gives a `shape`, the solid the viewer draws it as
where it has no mesh (`scene-format.md`, "bodies[].shape"): a `box` with
its `size`, three full sides along the body's x, y and z, or a
`cylinder` with its `radius` and its `length` along its own z, centred
on the body's origin or placed by its `offset` (a `position` and a
`quaternion` in the body's frame). The beam is a box 120 mm long,
offset 35 mm up so it sits over the sheave; the sheave a cylinder of
the wrap's radius to the cord's surface (its 20 mm to the cord's centre
less half the cord's 2 mm), turned a
quarter about x so its axis is the wrap's (0, 1, 0); the car a box and
the counterweight a cylinder, each 80 mm tall about its slide's
origin, the cord's ends on their tops. Each body's `color` is the
colour its shape is drawn in. No solver, check or output reads a shape:
the run's masses are the ones the scene gives, and a body's `inertia`,
where it gives one, is held against its shape only by the design check,
which warns when they are far apart (`model.md`, "The design check").
A scene with a shape is version 17 of the format.

`examples/23-shapes/scene.json`:

```json
{
 "involve_scene": 19,
 "bodies": [
  {
   "name": "Beam",
   "kind": "fixed",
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
   "color": "#8a8f98",
   "shape": {
    "type": "box",
    "size": [
     0.12,
     0.012,
     0.01
    ],
    "offset": {
     "position": [
      0,
      0,
      0.035
     ]
    }
   }
  },
  {
   "name": "Sheave",
   "kind": "fixed",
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
   "color": "#3a7bd5",
   "shape": {
    "type": "cylinder",
    "radius": 0.019,
    "length": 0.008,
    "offset": {
     "quaternion": [
      -0.7071068,
      0,
      0,
      0.7071068
     ]
    }
   }
  },
  {
   "name": "Car",
   "kind": "slide",
   "material": "default",
   "position": [
    -0.02,
    0,
    -0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 1.5,
   "axis": [
    0,
    0,
    -1
   ],
   "color": "#c8553d",
   "shape": {
    "type": "box",
    "size": [
     0.03,
     0.03,
     0.08
    ]
   }
  },
  {
   "name": "Counterweight",
   "kind": "slide",
   "material": "default",
   "position": [
    0.02,
    0,
    -0.3
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 1.2,
   "axis": [
    0,
    0,
    1
   ],
   "color": "#d9a400",
   "shape": {
    "type": "cylinder",
    "radius": 0.008,
    "length": 0.08
   }
  }
 ],
 "cords": [
  {
   "name": "cord",
   "EA": 4000,
   "diameter": 0.002,
   "damping": 0.004,
   "pretension": 13.08,
   "nodes": [
    {
     "type": "end",
     "body": "Car",
     "point": [
      0,
      0,
      0.04
     ]
    },
    {
     "type": "wrap",
     "body": "Sheave",
     "point": [
      0,
      0,
      0
     ],
     "axis": [
      0,
      1,
      0
     ],
     "radius": 0.02
    },
    {
     "type": "end",
     "body": "Counterweight",
     "point": [
      0,
      0,
      0.04
     ]
    }
   ]
  }
 ],
 "scenario": {
  "gravity": [
   0.0,
   0.0,
   -9.81
  ],
  "duration": 0.3,
  "output_rate": 100
 }
}
```

Check it and run it:

```
involve check docs/examples/23-shapes/scene.json
involve run docs/examples/23-shapes/scene.json --out shapes-run
```

The check passes with no finding, and the viewer draws each body as its
shape, in its colour, as it draws a mesh: hovered, chosen, cut by the
section and framed by the home view (`involve view shapes-run`;
`viewer.md`). The run is the
counterweight's first 0.3 s, before the car reaches where its buffer
would be:

- In 0.3 s the car drops a t^2 / 2 = 0.04905 m, a = 9.81 x (1.5 - 1.2) / (1.5 + 1.2) = 1.09 m/s^2, within 0.00005 m (`q[Car]@last`);
- the counterweight rises as far, 0.04905 m within 0.00005 m (`q[Counterweight]@last`);
- and the cord carries 2 x 1.5 x 1.2 x 9.81 / 2.7 = 13.08 N, its pretension, within 0.000001 N (`tension[cord:0]@last`).

The numbers are the counterweight's own: the shapes change none of
them. `the_shapes_drop_and_tension_are_derived_from_its_scene` computes
them from the scene and holds this section and `claims.json` to them.

### A trigger group, whole

The sketch: a rifle's trigger group, built as its parts are made. A
finger's pull, ramped on the trigger's blade, lifts the sear's tail
through the trigger's bar; the sear's nose holds the hammer's hook with
friction until the pull breaks it free; the hammer falls on its
mainspring, strikes the firing pin's rear, and the pin runs onto the
primer and rests there. It is the example "The scene as the parts" is
written from (`examples/24-trigger/`): every body drawn as its part, no
symbol over a part that shows it, and the design check clean. It was
re-made from a maker's scene of the first hundred built against Involve,
its stay and the `Anchor` block that held it gone.

The parts are made by `examples/24-trigger/make.py`, a script in the
example's folder (Python's standard library, nothing imported from
outside it): `python3 -I make.py` writes the five meshes beside it, the
same bytes each time. Each plate (the hammer, the sear and the trigger)
is an outline of straight edges, arcs and fillets, extruded across the
slot with its pivot's bore cut through; the firing pin is its profile (a
domed rear, the shaft, a chamfered collar and a tapered tip) turned about
its axis, a solid of revolution; the receiver is two side walls, the
floor, the breech block with the pin's bore and the primer's recess, and
the lugs every stop and spring seat bears on. The script prints each
moving part's mass, centre of mass and inertia, read back from its own
mesh at the density of steel (`STEEL = 7850.0`), in the form the scene
carries them, and each spring's turns, solid height and free length from
its stiffness by the coil formula.

The checklist of "Before you pack", walked on it:

- every body is drawn: the `Frame` is the receiver, the housing, and
  carries `frame.stl`; each moving part carries its mesh, its `mass`,
  `com` and `inertia` the script's print (the `Hammer`'s mass 0.018837
  kg);
- no point floats: each stop's faces and each contact's guides are on
  the faces of the parts (the trigger's stop on the front of its post,
  the sear's overtravel stop under its lug, the pin's retainer behind
  its collar), the primer's ends on the recess's floor and the pin's tip,
  and the check notes none;
- no part passes into another: the pivot pins stand in the levers'
  bores with a clearance, the pin in the breech block's bore, and the
  check gives no `interference` row;
- each spring has its real sizes: the mainspring, a coil on a guide rod
  behind the hammer's lobe, is 3000 N/m in steel spring wire 1.1 mm
  across (G 79.3 GPa) on a coil 7.5 mm outside, so n = G d^4 / (8 D^3 k) = 18.45 active turns,
  its `turns`, and its `min_length`, 0.0225 m, is its solid height,
  (n + 2) d = 22.500 mm; its `form` is the default, `"helical"`;
- the symbols: the stops' blocks are off, as on any body with a mesh,
  since the receiver's lugs are the stops; the contacts' marks, the
  springs' coils, the primer's bumper and the finger's load arrow are
  drawn, the parts the meshes do not show;
- `duration` is one cycle: from the lay through the pull, the break, the
  fall and the strike to the pin at rest on the primer, 0.45 s.

`examples/24-trigger/scene.json`:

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
     "name": "trig_stop",
     "point": [
      -0.0038,
      0.0,
      -0.0306
     ],
     "normal": [
      -1,
      0,
      0
     ],
     "u": [
      0,
      0,
      1
     ],
     "u0": -0.0054,
     "u1": 0.0016,
     "v0": -0.0045,
     "v1": 0.0045
    },
    {
     "kind": "face",
     "name": "sear_stop",
     "point": [
      -0.0237,
      0.0,
      -0.0086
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
     "u0": -0.0015,
     "u1": 0.0015,
     "v0": -0.0045,
     "v1": 0.0045
    },
    {
     "kind": "face",
     "name": "pin_stop",
     "point": [
      0.012,
      0.0,
      0.02625
     ],
     "normal": [
      1,
      0,
      0
     ],
     "u": [
      0,
      0,
      1
     ],
     "u0": -0.00045,
     "u1": 0.00375,
     "v0": -0.0045,
     "v1": 0.0045
    }
   ],
   "color": "#3b3f45"
  },
  {
   "name": "Hammer",
   "kind": "hinge",
   "mesh": "hammer.stl",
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
   "mass": 0.018837,
   "com": [
    -0.00918734,
    0.0,
    0.0113784
   ],
   "inertia": [
    [
     2.2361e-06,
     0.0,
     1.5881e-06
    ],
    [
     0.0,
     3.6514e-06,
     0.0
    ],
    [
     1.5881e-06,
     0.0,
     1.5283e-06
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
     "name": "hook",
     "point": [
      0.0,
      0.0,
      -0.01
     ],
     "normal": [
      -1,
      0,
      0
     ],
     "u": [
      0,
      0,
      -1
     ],
     "u0": -0.0048,
     "u1": 0.0006,
     "v0": -0.0029,
     "v1": 0.0029
    },
    {
     "kind": "face",
     "name": "strike",
     "point": [
      -0.010250077,
      0.0,
      0.022066625
     ],
     "normal": [
      0.825335615,
      0,
      0.564642473
     ],
     "u": [
      -0.564642473,
      0,
      0.825335615
     ],
     "u0": -0.006,
     "u1": 0.006,
     "v0": -0.0029,
     "v1": 0.0029
    }
   ],
   "color": "#24313f"
  },
  {
   "name": "Sear",
   "kind": "hinge",
   "mesh": "sear.stl",
   "material": "default",
   "position": [
    -0.0118,
    0.0,
    -0.0121
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.00428727,
   "com": [
    -0.00123032,
    0.0,
    -0.000108463
   ],
   "inertia": [
    [
     2.1485e-08,
     0.0,
     2.8502e-09
    ],
    [
     0.0,
     2.0958e-07,
     0.0
    ],
    [
     2.8502e-09,
     0.0,
     2.0596e-07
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
     "name": "nose",
     "point": [
      0.0118,
      0.0,
      0.0021
     ],
     "normal": [
      1,
      0,
      0
     ],
     "u": [
      0,
      0,
      -1
     ],
     "u0": 0.0,
     "u1": 0.003,
     "v0": -0.0024,
     "v1": 0.0024
    },
    {
     "kind": "face",
     "name": "tail_under",
     "point": [
      -0.009,
      0.0,
      -0.0025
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
     "u0": -0.0025,
     "u1": 0.004,
     "v0": -0.0024,
     "v1": 0.0024
    },
    {
     "kind": "face",
     "name": "tail_top",
     "point": [
      -0.0119,
      0.0,
      0.0025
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
     "u0": 0.0,
     "u1": 0.0008,
     "v0": -0.0024,
     "v1": 0.0024
    }
   ],
   "color": "#41505f"
  },
  {
   "name": "Trigger",
   "kind": "hinge",
   "mesh": "trigger.stl",
   "material": "default",
   "position": [
    -0.0068,
    0.0,
    -0.0226
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.00951734,
   "com": [
    -0.000331287,
    0.0,
    -0.0136814
   ],
   "inertia": [
    [
     1.3401e-06,
     0.0,
     2.288e-07
    ],
    [
     0.0,
     1.4399e-06,
     0.0
    ],
    [
     2.288e-07,
     0.0,
     1.3945e-07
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
     "name": "bar_tip",
     "point": [
      -0.014,
      0.0,
      0.008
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
     "u0": -0.0001,
     "u1": 0.0001,
     "v0": -0.0024,
     "v1": 0.0024
    },
    {
     "kind": "face",
     "name": "front",
     "point": [
      0.003,
      0.0,
      -0.008
     ],
     "normal": [
      1,
      0,
      0
     ],
     "u": [
      0,
      0,
      -1
     ],
     "u0": -0.001,
     "u1": 0.001,
     "v0": -0.0024,
     "v1": 0.0024
    }
   ],
   "color": "#5b6b7b"
  },
  {
   "name": "FiringPin",
   "kind": "slide",
   "mesh": "pin.stl",
   "material": "default",
   "position": [
    0.004,
    0.0,
    0.024
   ],
   "quaternion": [
    0.0,
    0.0,
    0.0,
    1.0
   ],
   "mass": 0.00221375,
   "com": [
    0.0144308,
    0.0,
    0.0
   ],
   "inertia": [
    [
     4.6095e-09,
     0.0,
     0.0
    ],
    [
     0.0,
     1.5814e-07,
     0.0
    ],
    [
     0.0,
     0.0,
     1.5814e-07
    ]
   ],
   "axis": [
    1,
    0,
    0
   ],
   "guides": [
    {
     "kind": "face",
     "name": "rear",
     "point": [
      0,
      0,
      0
     ],
     "normal": [
      -1,
      0,
      0
     ],
     "u": [
      0,
      0,
      1
     ],
     "u0": -0.0001,
     "u1": 0.0001,
     "v0": -0.0001,
     "v1": 0.0001
    },
    {
     "kind": "face",
     "name": "collar_rear",
     "point": [
      0.008,
      0,
      0.00225
     ],
     "normal": [
      -1,
      0,
      0
     ],
     "u": [
      0,
      0,
      1
     ],
     "u0": -0.0004,
     "u1": 0.0004,
     "v0": -0.0004,
     "v1": 0.0004
    }
   ],
   "color": "#b8c0c8"
  }
 ],
 "springs": [
  {
   "name": "mainspring",
   "body_a": "Hammer",
   "point_a": [
    0.0082,
    0.0,
    -0.0052
   ],
   "body_b": "Frame",
   "point_b": [
    0.029850635,
    0.0,
    0.0073
   ],
   "stiffness": 3000.0,
   "rest_length": 0.0416667,
   "min_length": 0.0225,
   "max_length": 0.0416667,
   "diameter": 0.0075,
   "wire_diameter": 0.0011,
   "turns": 18.45,
   "color": "#c7ccd3"
  },
  {
   "name": "sear_spring",
   "body_a": "Sear",
   "point_a": [
    -0.006,
    0.0,
    0.0025
   ],
   "body_b": "Frame",
   "point_b": [
    -0.0178,
    0.0,
    -0.0016
   ],
   "stiffness": 800.0,
   "rest_length": 0.013,
   "min_length": 0.00602,
   "max_length": 0.013,
   "diameter": 0.004,
   "wire_diameter": 0.00045,
   "turns": 11.36,
   "color": "#c7ccd3"
  },
  {
   "name": "trigger_return",
   "body_a": "Trigger",
   "point_a": [
    -0.003,
    0.0,
    -0.01
   ],
   "body_b": "Frame",
   "point_b": [
    -0.0198,
    0.0,
    -0.0326
   ],
   "stiffness": 1000.0,
   "rest_length": 0.02,
   "min_length": 0.0061,
   "max_length": 0.02,
   "diameter": 0.006,
   "wire_diameter": 0.0006,
   "turns": 8.16,
   "color": "#c7ccd3"
  },
  {
   "name": "pin_return",
   "body_a": "FiringPin",
   "point_a": [
    0.011,
    0.0,
    0.0
   ],
   "body_b": "Frame",
   "point_b": [
    0.03,
    0.0,
    0.024
   ],
   "stiffness": 600.0,
   "rest_length": 0.019,
   "min_length": 0.00585,
   "max_length": 0.019,
   "diameter": 0.0044,
   "wire_diameter": 0.00045,
   "turns": 10.99,
   "color": "#c7ccd3"
  }
 ],
 "forces": [
  {
   "name": "primer",
   "kind": "bumper",
   "body_a": "Frame",
   "point_a": [
    0.0415,
    0.0,
    0.024
   ],
   "body_b": "FiringPin",
   "point_b": [
    0.032,
    0,
    0
   ],
   "stiffness": 1000000.0,
   "damping": 250.0,
   "rest_length": 0.003
  }
 ],
 "loads": [
  {
   "body": "Trigger",
   "point": [
    0.003430781,
    0.0,
    -0.022
   ],
   "force": [
    [
     0.0,
     -0.0,
     0,
     0
    ],
    [
     0.02,
     -0.0,
     0,
     0
    ],
    [
     0.62,
     -30.0,
     0,
     0
    ]
   ]
  }
 ],
 "stops": [
  {
   "body_a": "Frame",
   "face_a": "trig_stop",
   "body_b": "Trigger",
   "face_b": "front"
  },
  {
   "body_a": "Frame",
   "face_a": "sear_stop",
   "body_b": "Sear",
   "face_b": "tail_top"
  },
  {
   "body_a": "Frame",
   "face_a": "pin_stop",
   "body_b": "FiringPin",
   "face_b": "collar_rear"
  }
 ],
 "contacts": [
  {
   "name": "sear_nose",
   "body_a": "Sear",
   "guide_a": "nose",
   "body_b": "Hammer",
   "guide_b": "hook",
   "mu": 0.15
  },
  {
   "name": "trigger_bar",
   "body_a": "Trigger",
   "guide_a": "bar_tip",
   "body_b": "Sear",
   "guide_b": "tail_under",
   "mu": 0.0
  },
  {
   "name": "strike",
   "body_a": "FiringPin",
   "guide_a": "rear",
   "body_b": "Hammer",
   "guide_b": "strike",
   "mu": 0.0
  }
 ],
 "scenario": {
  "gravity": [
   0,
   0,
   -9.81
  ],
  "duration": 0.45,
  "output_rate": 20000
 },
 "solver": {
  "step": 1e-05
 },
 "mesh_deflection": 1.5e-05
}
```

Check it and run it, from the folder that holds `docs/`:

```
involve check docs/examples/24-trigger/scene.json --design
involve run docs/examples/24-trigger/scene.json --design --out trigger-run
```

`involve check --design` on the scene as it is passes the start checks and the design check with no WARN and no NOTED row, interference included:

```
scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 0 refuse, 0 warn, 0 noted (17 poses)
  note: stroke: rest and 16 poses over 0 - 0.45 s; drives: none (every joint held at rest)
```

Everything turns in the plane y = 0 about +y, so a positive turn takes
+z toward +x (the muzzle). The finger's load pulls rearward along -x on
the blade, nothing from the start and 50 N more each second from 0.02 s.
The run holds the statics of the hold and of the rest, which are the
scene's own numbers (the hook's face is a radial plane through the
hammer's pivot, so the nose's friction has no moment about it, and the
nose's push is determined whatever the friction does):

- The sear's nose holds the hammer's hook with the mainspring's and the hammer's weight's moment about its pivot over the hook's arm, N = Q_H / a = 42.846973 N, the contact's `contact_normal` at 0.01 s within 0.000001 N.
- The trigger's return spring is laid pressed by its preload, k (L - L0) = -10 N at the lay, its `spring_force` at 0.01 s within 0.000001 N.
- Pulled with 15.29 N, past the 12.609615 N at which the trigger leaves its stop, the trigger alone sets the bar's push on the sear's tail, P = (F m_F + Q_T) / m_P = 16.882076 N, its `contact_normal` at 0.3258 s within 0.000001 N,
  and the sear's balance then sets the nose's stuck friction, 3.212568 N, under its bound mu N = 6.427046 N, its `contact_friction` at 0.3258 s within 0.000001 N.
- The sear does not move before the break: at 0.37 s the pull, 17.5 N, is under the 17.971979 N at which the nose's friction reaches mu N, and its `q` there is its `q` at the start, 0 within 0.000000001 rad.
- Let go, the sear turns on to its overtravel stop, where the tail's top meets the lug's face, 0.084892 rad within 0.000001 rad.
- The hammer comes to rest on the pin and the pin on the primer, where the mainspring's moment and the hammer's weight's balance the primer's push through the strike face: the pin in by 0.002507567 m within 0.000000001 m,
  the primer pressed with 7.567188 N, its `force_law_force` -7.567188 N (a push) within 0.000001 N,
  and the mainspring still pressed, its `spring_force` -30.06974 N within 0.000001 N.

Between the hold and the rest the run's events tell the cycle: the nose
and the bar close at the first frame, the nose opens at the release (the
hook's edge passes it), the hammer's face closes on the pin's rear, the
pin's tip strikes the primer, and the pair, let go by the bumper's
damping, strikes it once more. `the_trigger_groups_hold_and_rest_are_derived_from_its_scene`
(`crates/involve/tests/docs.rs`) computes each number above from the
scene, and `the_trigger_groups_parts_are_what_make_py_writes` holds the
meshes to the script and the scene's masses and coils to the meshes.

## Reading a scene back

- A packed scene (`.iscene`) or run (`.isim`) is a zip archive:
  `involve unpack x.isim -o DIR` writes its members into a new folder,
  byte for byte: `scene.json`, its meshes under `meshes/`, and for a run
  the four output files. `involve pack scene.json -o x.iscene` packs a
  scene again.
- The outputs, by file (`outputs.md`): `summary.md` first, the run in
  words (its steps, the energy, the events by kind); `events.csv`, one
  row an event (`time,kind,where,value`); `tendon.npz`, the solver's own
  state by quantity, its columns named in `meta`; `trajectory.npz`,
  every body's pose and every cord's points in the world at each frame,
  what the viewer draws. `model.md`'s "The output quantities" gives each
  quantity's meaning and sign.
- The viewer: `involve view x.isim` (or a run's folder, or a scene) opens
  it in the browser; `involve serve DIR` serves every run and scene
  under a folder. `viewer.md` describes the window: point at a cord to
  read its tension, plot a quantity against time, step frame by frame.
- `involve check x.iscene --json` gives the design check's findings as
  JSON, and `involve limits` every bound and default the binary holds.

## From a sketch to the fields

A maker's sketch answers a few questions; each answer fills fields. The
fields named in each answer are the ones you must write for that part
(the scene format has no default for them); everything else has a
default, which `scene-format.md` gives.

- **The scene itself.** `"involve_scene": 19`, `bodies` (at least one)
  and `cords`, which may be empty
  or left out when the scene has a drive or another element: an arm held
  by its drives needs no cord and no stay ("What every scene needs"). `mesh_deflection` too as soon as any body has
  guides.
- **What moves, and how?** Each part is a body with a unique `name`. A
  part that never moves is `fixed` (the default `kind`); one that
  translates is a `slide` with its `axis`; one that turns is a `hinge`
  with its `axis` through its `position` (put the position on the pin),
  or `driven` when a drive gives its motion; one that travels along an
  axis as it turns about it (a lead screw, a bolt) is a `screw` with
  its `axis`, its `pitch` (its travel a turn) and its `hand` (`right` or
  `left`). A moving body needs a
  `mass`; a hinge also its `com` off the axis or an `inertia` (step 4),
  unless an `angle` table or a `velocity` gives its motion. Write each
  body where it is at the start, `position` and, for a part drawn turned,
  `quaternion` (x, y, z, w; a body's mesh, `com`, guides and node points
  are in its turned frame): that pose is its `q` zero.
- **What carries what?** A joint on another moving part names it as its
  `parent` (step 6); otherwise the joint is on the world. A cord's ends
  are `end` nodes on the bodies it is tied to.
- **Where does the cord go?** List what it touches from one end to the
  other: each is a node, in order, each with its `type`, its `body` and
  its `point` (in that body's frame). A hole or a fairlead is a `via`
  (`normal` for the hole's axis); a pulley, a post or a rounded edge a
  `wrap` (`point` on the axis, `axis`, `radius` to the cord's centre,
  `turns` for whole turns round it). Choose each wrap's `axis` sign so
  the cord turns positively about it going from the first node to the
  last, and check the side by `theta` (step 2). A cord twisted about an
  axis between two parts (a twisted string, a fabric sleeve) is a route
  of two `end` nodes, the first with a `twist`: its `radius` and `axis`,
  and its `turns` laid at the start ("A twisted string, whole").
- **Is there a drum?** A `drum` node is the first or last of the route,
  with its `axis`, its `radius` to the cord's centre and `wound`, the
  angle wound on at the start (required: a drum with nothing wound is
  `wound` 0). `pitch` (default 0) is how far the winding advances along
  the axis a turn: give it whenever more than a turn is wound, at least
  the cord's `diameter`, or the design check refuses the drum
  (`drum_capacity`: turns lying on one another). `anchor` and `z` place
  the cord's fixed end on the drum (an angle about the axis and a
  distance along it, default 0), the angle measured from `ref` (default:
  the body frame's x made perpendicular to the axis; `model.md`, "drum").
- **What is the cord?** Its `name`, `EA` (a cord's modulus times its
  area, N), `diameter` and `nodes`; `material` for friction; how it is
  laid: at rest, at a `pretension` (one number, or one for each segment
  where the tensions differ, step 3) or with `slack`; and `damping` if it
  should settle, on a cord laid taut, at a `pretension` or with `slack`
  alike: a damped cord that goes slack and catches a load settles
  (step 2, the counterweight recipe); without it the cord rings, and the
  run needs longer, or a larger step, to settle (`model.md`, "Cords"). A
  `break_load` makes the run report overloads.
- **Where is there friction?** At a via or a wrap, the friction table:
  the top-level `friction`, a list of `[material, material, mu]`
  matching the cord's `material` against the node's body's (step 3).
  At a joint, a `joints` entry naming its `body`, with its own
  `mu` or the table's for the body and its `parent`, and a `drag` (step
  2). On a `screw`, the entry is its thread: its `mu` with the thread's
  mean `radius`, and a `flank_angle` for a thread with flanks ("A lead
  screw, whole").
- **What drives it?** A `drives` entry with the `body` and its `type`:
  `angle` with its `angle` table, `velocity` with its `velocity`, or
  `motor` (a hinge or a screw) with `stall_torque` and `noload_speed`, and a
  `duty` table for its sign and size (without one it runs at full
  positive duty); a `current` line and a `stall_window` if its current
  and its stalls should be judged, as events (`model.md`, "Drives").
  Gravity and `loads` push too: each load names its `body` and
  its `force` table.
- **Does one joint turn another?** Gears, a rack and its pinion, a worm
  and its wheel: a `couplings` entry each mesh, its `name`, the
  `body_a` that drives and the `body_b` it drives (each a `hinge` or a
  `slide`), and the ratio: `pitch_radius_a` and `pitch_radius_b` for two
  gears as drawn (the shafts laid their sum apart), `pitch_radius_a` alone
  for a pinion on a rack, or a typed `ratio` (`q_b` per `q_a`, signed) on
  two hinges or two slides. `efficiency` and `backlash` default to a
  perfect mesh ("A gearbox, whole"; `model.md`, "Couplings").
- **Do the parts close a loop?** A linkage: a `pins` entry for
  the joint that closes it, its `name`, the `body_a` and `body_b` it
  joins (each on a chain of hinges or slides to the world), `point_a`
  and `point_b` (the joint's point in each body's frame, one point where
  the scene draws them) and the `axis` the two turn about; a point
  riding in a slot is a `slots` entry, its `line_point` and
  `line_dir` on `body_b` ("A linkage, whole"; `model.md`, "Closed
  loops").
- **Is there a spring?** Between two points, a `springs` entry
  with its `name`, `body_a` and `point_a` (and `body_b` and `point_b`,
  or a point of the world), its `stiffness` and a `preload` or a
  `rest_length` ("A return spring, whole"). On a joint (a torsion
  spring on a lid, a living hinge's web), an entry with its `name`, the
  `joint` it acts on (the body whose coordinate it springs) and its
  `stiffness`, laid at a `preload` or a `rest` ("A lead screw, whole";
  `model.md`, "Springs").
- **Does one part's turn move another one way?** A cam under its
  follower, a ratchet wheel under its pawl, a detent wheel: a
  `laws` entry with its `name`, the `body_a` whose coordinate
  its table reads and the `body_b` it bounds (each a `hinge`, a `driven`
  hinge or a `slide`), the `profile` (rows of `body_a`'s coordinate and
  `body_b`'s bound there) and the `sense` (`">="` or `"<="`); a
  `period` for a table that repeats, `interp` `"spline"` for a smooth
  one, a `point` on `body_b` where they touch and a `mu` there for its
  friction ("A cam, whole"; `model.md`, "Laws between joints").
- **What limits it?** A `stops` entry for two faces that meet,
  `body_a`, `face_a`, `body_b` and `face_b`, each face a `face` guide
  (step 4): face a, a plane, on the fixed or larger part, face b, a
  point, on the moving one; a stop's part beside a cord's line, not on
  it. A `joints` entry for a joint's friction, a no-back or a
  duty cap.
- **What must not touch?** Meshes for the parts (each in its body's
  frame, metres), guides where cords and stops meet them, and
  `mesh_deflection`. A guide's `kind` decides what else it needs: a
  `cylinder` or `bore` its `axis`, `radius`, `z0` and `z1`; an `edge`
  its `axis`, `radius_major` and `radius_minor` (a straight edge
  `z0` and `z1` too); a `helix` its `axis`, `radius`, `groove_radius`,
  `pitch`, `extent`, `z0` and `z1`; a `face` its `normal`, and with a
  `u` its rectangle `u0`, `u1`, `v0`, `v1`; an `aperture` its `normal`
  and `radius`; a `rim` its `axis`, `radius` and the `surface` its hole
  exits through, a `type` with a `point` and a `normal` (a plane) or an
  `axis` and a `radius` (a cylinder). The design check then measures
  clearances and bends; `"design_check": true` makes `involve run`
  enforce it (`--design` does the same for one run), and an
  `acknowledged` entry's `region` accepts a finding that is meant (step
  7).
- **How long, and how fine?** `scenario.duration` and
  `scenario.output_rate`; `solver.step` if a number must not
  depend on the step (halve it and run again, `model.md`, "The step").
