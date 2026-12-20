# The logo

Involve's logo is a 32 by 32 pixel-art sprite: a serif I whose stem is
a coil spring, two and a half turns between the bars. Over six frames
the top bar presses down three pixels and the coil compresses, then
returns. `STYLE.md` is the style every `owls-on-wires` logo follows (the
shared tile, ink and highlight; one accent colour per project, blue
here), with one exception this logo takes: the style forbids letters, as
a letter at 16 px is a smudge, but this I reads at 16 px because its
bars are 3 px thick and the coil is a texture between them.

`draw-involve.py` draws the sprite's frames and palette into
`involve-i/` (and a second candidate, a pendulum, into
`involve-pendulum/`, kept out of the repository). `favicon.py` renders a
sprite folder into every size a repository needs, into `involve-i/out/`,
and checks it against the style's rules. The README shows
`.github/involve-logo.gif`, which is `involve-i/out/logo-256.gif`
copied; to regenerate it:

```sh
python3 .github/logo/draw-involve.py
python3 .github/logo/favicon.py .github/logo/involve-i
cp .github/logo/involve-i/out/logo-256.gif .github/involve-logo.gif
```

`draw-involve.py` needs Python 3 alone; `favicon.py` needs Pillow as
well, which the repository's `shell.nix` provides. The generated GIF is
the same bytes on every run (checked by regenerating it and comparing).
