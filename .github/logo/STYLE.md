# The logo

Every repository under `owls-on-wires` has a logo in one style: a 32 by
32 pixel-art sprite, drawn on a shared dark tile with a shared ink and
one accent colour, of one object that stands for the project. The tile,
the ink and the drawing rules are the same for every project, so the
logos read as a family. The object and the accent are the project's own,
so each is told apart at a glance. A logo may be animated.

This page is the style. `favicon.py` turns a sprite into every file a
repository needs and checks the sprite against the rules it can check.
`example/` is a finished sprite, eight frames of a moon orbiting a
planet, to copy from. A sprite is drawn by hand in the frame files; the
example's shapes are circles, so a script, `example/draw.py`, draws it
and the frame files are its output. A geometric logo may be drawn the
same way. `example/out/` is what the generator wrote from it.

## The canvas

- 32 by 32 pixels. Nothing is drawn at another size; the larger files
  are the sprite scaled by a whole number with nearest-neighbour
  sampling, so every pixel stays a square.
- No anti-aliasing, no gradients, no semi-transparent pixels. A pixel
  is one of the palette's colours or transparent.
- The outer 4 pixels on each side are margin: the object lives in the
  24 by 24 square from (4, 4) to (27, 27). A detail may cross into the
  margin where the shape asks for it (the moon's orbit in the example),
  but the object's body does not.

## The tile

The tile is the shared ground. It is the same on every logo.

- The whole canvas is filled with `tile`, except the three pixels in
  each corner, `(0,0) (1,0) (0,1)` and their mirrors, which are
  transparent. That is the rounded corner.
- The outermost ring of filled pixels is `edge`, one pixel wide,
  including the pixels that border the transparent corners.

The tile is dark so the logo reads the same on GitHub's light and dark
themes, in a browser tab, and as an organisation avatar.

## The palette

Five shared colours and three shades of one accent. At most eight
colours in a sprite, and most sprites need six.

| Key | Hex | Name | Use |
|---|---|---|---|
| `t` | `#1b1f2a` | tile | the ground |
| `e` | `#2d3444` | edge | the tile's outer ring |
| `k` | `#0d0f14` | ink | every outline, one pixel wide |
| `w` | `#f4f1e8` | light | the one highlight, one to three pixels |
| `g` | `#8a93a6` | grey | a second object, metal, a shadow's edge |
| `a` | accent | accent | the object's body |
| `d` | accent dark | shade | the body's shaded side, lower right |
| `h` | accent light | tint | the body's lit side, upper left |

The accent is one of these eight, chosen once per project and never
shared by two projects that sit side by side. The hue carries the
project's character: warm for things that make, cool for things that
measure or verify.

| Accent | `a` | `d` | `h` | Taken by |
|---|---|---|---|---|
| amber | `#f2b134` | `#b07a14` | `#ffd978` | (the example) |
| teal | `#2fb8a6` | `#1b7a6e` | `#8ee6d9` | |
| coral | `#f0643c` | `#b03f1e` | `#ffa584` | |
| violet | `#8f6cf0` | `#5a3fb0` | `#c4b0ff` | |
| green | `#6cc04a` | `#3f8a26` | `#b0e894` | |
| blue | `#3f8ff0` | `#2158a8` | `#94c4ff` | |
| rose | `#ee5f94` | `#a83460` | `#ffa8c8` | |
| lime | `#d4d43a` | `#8f8f1c` | `#f0f08a` | |

A project that takes an accent writes its name in the "Taken by" column
of this table in `~/Templates/oss/favicon/STYLE.md`, so the next project
picks another.

## The object

- One object. It stands for what the project does, by metaphor, not by
  initial: a planet and its moon for a law-finder, a pulley for a
  mechanism simulator, a spool for a thread library. No letters: a
  letter at 16 pixels is a smudge, and every project would want its own.
- Drawn with a one-pixel `ink` outline all the way round, including
  where the object meets the tile. Interior lines that separate parts
  are `ink` too.
- Lit from the upper left. The body is `a`; the lower-right third is
  `d`; one or two pixels of `h` sit at the upper left of the body; one
  pixel of `w` sits inside the `h` as the highlight. Nothing else is
  shaded.
- Solid shapes, few details. A shape thinner than two pixels is an
  outline, not a body. A detail that needs more than three pixels to be
  understood is left out.
- The object is centred by eye in the 24 by 24 square, with its visual
  weight (not its bounding box) at the centre. A tall object sits one
  pixel low; a round one sits dead centre.

## Animation

A logo may move. When it does:

- Two to eight frames, each a full 32 by 32 sprite on the same tile with
  the same palette.
- Something moves one or two pixels per frame, or one shape swaps for
  another: an orbit, a rotation, a blink, a bounce, a wave passing. The
  object's body stays where it is; a part of it or a thing around it
  moves.
- The loop closes: the last frame leads into the first with the same
  step as every other pair.
- Eight frames per second (125 ms a frame) by default. A blink or a
  bounce may hold one frame longer by repeating it.
- The first frame is the still logo. It is what the favicon and the
  avatar show, so it is complete on its own.

GitHub plays an animated GIF in a README. A browser tab does not animate
a favicon, and GitHub's avatar is a still, so those take the first frame.

## The files

A sprite is a folder:

```
favicon/
  palette.txt       key  hex  name, one per line
  frame-1.txt       32 lines of 32 characters, one key or . per pixel
  frame-2.txt       the next frame, if animated
  ...
```

`favicon.py favicon/ --out .github/logo` checks the sprite and writes:

| File | What | Where it is used |
|---|---|---|
| `favicon.png` | the first frame at 32 | the web app's `<link rel="icon">` |
| `favicon.ico` | 32, 64, 128 and 256, nearest-scaled | the web app, Windows |
| `logo-64.png` ... `logo-512.png` | the first frame scaled | the README's header, GitHub's avatar (512), the social preview |
| `logo.svg` | the first frame as crisp squares | anywhere a vector is asked for |
| `favicon.gif`, `logo-256.gif` | every frame, looping, when there is more than one | the README's header |
| `preview.png` | every frame at 8x, on light and on dark | looking at the result before committing it |

The outputs live where the project serves them: a web app's static
folder for `favicon.png` and `favicon.ico`, `.github/` for the README's
`logo-256.png` or `logo-256.gif`, so none is shipped in a release.

## Drawing one

For an agent given a project and asked for its logo:

1. Write one sentence naming the object and why it stands for the
   project. Prefer the object a user of the project would recognise over
   a pun on the name.
2. Pick the accent from the table, warm or cool by the project's
   character, skipping those taken. Write the project's name in the
   table.
3. Copy `example/palette.txt` and replace the three accent lines.
4. Copy `example/frame-1.txt` for the tile, erase the planet and the
   moon, draw the object with the ink outline first, then fill, then
   shade, then the highlight.
5. Run the generator and look at `preview.png`. Check at 8x and at 1x:
   the object is one readable shape at 32 pixels and still a recognisable
   silhouette at 16. Fix and run again until it is.
6. Animate if the object has a natural motion. Make the motion first in
   the last frame, so the loop closes, then fill the frames between.
7. Run the generator once more, look at the GIF, and put the files
   where the table above says.
