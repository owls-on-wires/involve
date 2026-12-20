#!/usr/bin/env python3
"""Turn a 32 by 32 pixel-art sprite into a repository's favicon and logos.

A sprite is a folder with ``palette.txt`` (``key hex name`` per line) and
``frame-N.txt`` files (32 lines of 32 characters, a palette key or ``.``
per pixel). STYLE.md says what the sprite should look like; this script
checks what it can (size, keys, colour count, the tile's corners and
edge) and writes the PNGs, the ICO, the SVG, the GIFs and a preview.

    favicon.py SPRITE_DIR [--out DIR] [--fps 8] [--check] [--strict]

Exit status 0 when every check passes, 1 when one fails, 2 on a usage
error. Warnings about style (the corners, the edge, the shared colours)
are printed and do not fail unless ``--strict``.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

try:
    from PIL import Image
except ImportError:  # pragma: no cover
    sys.stderr.write("favicon.py needs Pillow: nix-shell here, or pip install pillow\n")
    sys.exit(2)

SIZE = 32
TRANSPARENT = "."
SHARED = {
    "t": "#1b1f2a",
    "e": "#2d3444",
    "k": "#0d0f14",
    "w": "#f4f1e8",
    "g": "#8a93a6",
}
MAX_COLOURS = 8
CORNER = {(0, 0), (1, 0), (0, 1)}
HEX = re.compile(r"^#[0-9a-fA-F]{6}$")

Rows = list[str]
Palette = dict[str, str]


class SpriteError(Exception):
    """A sprite that cannot be rendered; the message names the place."""


def parse_palette(path: Path) -> Palette:
    """Read ``key hex name`` lines. Blank lines and lines starting with # are skipped."""
    palette: Palette = {}
    for n, raw in enumerate(path.read_text().splitlines(), start=1):
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        fields = raw.split()
        if len(fields) < 2:
            raise SpriteError(f"{path}:{n}: expected 'key hex name', got {raw!r}")
        key, colour = fields[0], fields[1]
        if len(key) != 1 or key == TRANSPARENT:
            raise SpriteError(f"{path}:{n}: a key is one character other than '.', got {key!r}")
        if not HEX.match(colour):
            raise SpriteError(f"{path}:{n}: not a #rrggbb colour: {colour!r}")
        if key in palette:
            raise SpriteError(f"{path}:{n}: key {key!r} is defined twice")
        palette[key] = colour.lower()
    if not palette:
        raise SpriteError(f"{path}: the palette is empty")
    return palette


def parse_frame(path: Path, palette: Palette) -> Rows:
    """Read a frame: exactly SIZE rows of SIZE keys. Blank and # lines are skipped."""
    rows = [
        line.rstrip()
        for line in path.read_text().splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]
    if len(rows) != SIZE:
        raise SpriteError(f"{path}: {len(rows)} rows, expected {SIZE}")
    for y, row in enumerate(rows):
        if len(row) != SIZE:
            raise SpriteError(f"{path}: row {y + 1} has {len(row)} characters, expected {SIZE}")
        for x, ch in enumerate(row):
            if ch != TRANSPARENT and ch not in palette:
                raise SpriteError(f"{path}: row {y + 1}, column {x + 1}: {ch!r} is not in the palette")
    return rows


def rgb(colour: str) -> tuple[int, int, int]:
    return int(colour[1:3], 16), int(colour[3:5], 16), int(colour[5:7], 16)


def used_keys(frames: list[Rows]) -> list[str]:
    return sorted({ch for rows in frames for row in rows for ch in row if ch != TRANSPARENT})


def render_rgba(rows: Rows, palette: Palette) -> Image.Image:
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = img.load()
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != TRANSPARENT:
                px[x, y] = (*rgb(palette[ch]), 255)
    return img


def render_indexed(rows: Rows, palette: Palette, keys: list[str]) -> Image.Image:
    """A palette image for the GIF: index 0 is transparent, then one index per key."""
    img = Image.new("P", (SIZE, SIZE), 0)
    flat = [0, 0, 0]
    for key in keys:
        flat.extend(rgb(palette[key]))
    img.putpalette(flat)
    px = img.load()
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != TRANSPARENT:
                px[x, y] = keys.index(ch) + 1
    return img


def scaled(img: Image.Image, size: int) -> Image.Image:
    if size % SIZE:
        raise SpriteError(f"{size} is not a multiple of {SIZE}")
    return img.resize((size, size), Image.Resampling.NEAREST)


def style_warnings(frames: list[Rows], palette: Palette) -> list[str]:
    """The rules of STYLE.md that a program can check."""
    out: list[str] = []
    for key, colour in SHARED.items():
        if palette.get(key) != colour:
            out.append(f"palette: the shared key {key!r} is {colour} in the style, here {palette.get(key)!r}")
    used = used_keys(frames)
    if len(used) > MAX_COLOURS:
        out.append(f"{len(used)} colours used; the style allows at most {MAX_COLOURS}")
    unused = sorted(set(palette) - set(used))
    if unused:
        out.append(f"palette keys never used: {''.join(unused)}")

    corners = set(CORNER)
    corners |= {(SIZE - 1 - x, y) for x, y in corners}
    corners |= {(x, SIZE - 1 - y) for x, y in corners}
    ring = [
        (x, y)
        for y in range(SIZE)
        for x in range(SIZE)
        if (x in (0, SIZE - 1) or y in (0, SIZE - 1)) and (x, y) not in corners
    ]
    for i, rows in enumerate(frames, start=1):
        filled = [(x, y) for x, y in sorted(corners) if rows[y][x] != TRANSPARENT]
        if filled:
            out.append(f"frame {i}: the corner pixels should be transparent; {len(filled)} are not, first {filled[0]}")
        wrong = [(x, y) for x, y in ring if rows[y][x] != "e"]
        if wrong:
            out.append(f"frame {i}: the outer ring should be 'e'; {len(wrong)} pixels are not, first {wrong[0]}")
        holes = [
            (x, y)
            for y in range(1, SIZE - 1)
            for x in range(1, SIZE - 1)
            if rows[y][x] == TRANSPARENT
        ]
        if holes:
            out.append(f"frame {i}: transparent pixels inside the tile; {len(holes)}, first {holes[0]}")
    return out


def write_svg(rows: Rows, palette: Palette, path: Path) -> None:
    """One rect per horizontal run of one colour, drawn with crisp edges."""
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" '
        f'width="{SIZE}" height="{SIZE}" shape-rendering="crispEdges">'
    ]
    for y, row in enumerate(rows):
        x = 0
        while x < SIZE:
            ch = row[x]
            start = x
            while x < SIZE and row[x] == ch:
                x += 1
            if ch != TRANSPARENT:
                parts.append(f'<rect x="{start}" y="{y}" width="{x - start}" height="1" fill="{palette[ch]}"/>')
    parts.append("</svg>")
    path.write_text("\n".join(parts) + "\n")


def write_gif(frames: list[Rows], palette: Palette, size: int, fps: float, path: Path) -> None:
    keys = used_keys(frames)
    seq = [scaled(render_indexed(rows, palette, keys), size) for rows in frames]
    seq[0].save(
        path,
        save_all=True,
        append_images=seq[1:],
        duration=round(1000 / fps),
        loop=0,
        disposal=2,
        transparency=0,
        optimize=False,
    )


def write_preview(images: list[Image.Image], path: Path, scale: int = 8) -> None:
    """Every frame side by side at ``scale``, on a light row and a dark row, then 1x and 2x."""
    gap = scale * 2
    cell = SIZE * scale + gap
    w = max(len(images) * cell + gap, 8 * gap + SIZE * 3)
    strip = gap + SIZE * 2 + gap  # the 1x and 2x row
    h = 2 * cell + gap + strip
    canvas = Image.new("RGBA", (w, h), (255, 255, 255, 255))
    canvas.paste((13, 17, 23, 255), (0, cell + gap, w, 2 * cell + gap))
    canvas.paste((246, 248, 250, 255), (0, 2 * cell + gap, w, h))
    for i, img in enumerate(images):
        big = scaled(img, SIZE * scale)
        x = gap + i * cell
        canvas.alpha_composite(big, (x, gap))
        canvas.alpha_composite(big, (x, cell + gap + gap))
    y = 2 * cell + 2 * gap
    canvas.alpha_composite(images[0], (gap, y))
    canvas.alpha_composite(scaled(images[0], SIZE * 2), (gap + SIZE + gap, y))
    canvas.alpha_composite(images[0].resize((16, 16), Image.Resampling.BOX), (gap + SIZE * 3 + 2 * gap, y))
    canvas.save(path)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("sprite", type=Path, help="folder with palette.txt and frame-*.txt")
    ap.add_argument("--out", type=Path, default=None, help="output folder (default: SPRITE_DIR/out)")
    ap.add_argument("--fps", type=float, default=8.0, help="frames per second for the GIFs (default 8)")
    ap.add_argument("--check", action="store_true", help="check the sprite and write nothing")
    ap.add_argument("--strict", action="store_true", help="a style warning is an error")
    args = ap.parse_args(argv)

    sprite: Path = args.sprite
    if not sprite.is_dir():
        ap.error(f"{sprite} is not a folder")
    palette_path = sprite / "palette.txt"
    if not palette_path.is_file():
        ap.error(f"{palette_path} is missing")
    frame_paths = sorted(sprite.glob("frame-*.txt"), key=lambda p: int(re.sub(r"\D", "", p.stem) or 0))
    if not frame_paths:
        ap.error(f"{sprite} has no frame-*.txt")

    try:
        palette = parse_palette(palette_path)
        frames = [parse_frame(p, palette) for p in frame_paths]
    except SpriteError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1

    warnings = style_warnings(frames, palette)
    for w in warnings:
        print(f"warning: {w}", file=sys.stderr)
    if warnings and args.strict:
        return 1

    used = used_keys(frames)
    plural = "s" if len(frames) != 1 else ""
    print(f"{sprite}: {len(frames)} frame{plural}, {len(used)} colours ({''.join(used)})")
    if args.check:
        return 0

    out: Path = args.out or (sprite / "out")
    out.mkdir(parents=True, exist_ok=True)
    images = [render_rgba(rows, palette) for rows in frames]
    first = images[0]
    written: list[Path] = []

    first.save(out / "favicon.png")
    written.append(out / "favicon.png")

    # Pillow drops any size larger than the image it is given, so the 256
    # is the base and the smaller ones ride along as append_images.
    ico_sizes = [32, 64, 128, 256]
    scaled(first, 256).save(
        out / "favicon.ico",
        format="ICO",
        sizes=[(s, s) for s in ico_sizes],
        append_images=[scaled(first, s) for s in ico_sizes[:-1]],
    )
    written.append(out / "favicon.ico")

    for s in (64, 128, 256, 512):
        scaled(first, s).save(out / f"logo-{s}.png")
        written.append(out / f"logo-{s}.png")

    write_svg(frames[0], palette, out / "logo.svg")
    written.append(out / "logo.svg")

    if len(frames) > 1:
        for s, name in ((32, "favicon.gif"), (256, "logo-256.gif")):
            write_gif(frames, palette, s, args.fps, out / name)
            written.append(out / name)

    write_preview(images, out / "preview.png")
    written.append(out / "preview.png")

    for p in written:
        print(f"  wrote {p}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
