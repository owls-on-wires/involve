"""Two Involve logo candidates in the oss sprite style, blue accent.

  involve-i/         a serif I whose stem is a coil spring; the top bar bounces
  involve-pendulum/  a pendulum swinging from a bracket

Writes palette.txt and frame-N.txt into each folder beside this script.
"""

import math
from pathlib import Path

SIZE = 32
HERE = Path(__file__).resolve().parent

PALETTE = """\
# key  hex      name     use
t  #1b1f2a  tile     the ground (shared)
e  #2d3444  edge     the tile's outer ring (shared)
k  #0d0f14  ink      every outline (shared)
w  #f4f1e8  light    the one highlight (shared)
g  #8a93a6  grey     the bracket / the pivot (shared)
a  #3f8ff0  blue     the body
d  #2158a8  shade    the body's shaded side
h  #94c4ff  tint     the body's lit side
"""


def tile():
    g = [["t"] * SIZE for _ in range(SIZE)]
    corners = {(0, 0), (1, 0), (0, 1)}
    corners |= {(SIZE - 1 - x, y) for x, y in corners}
    corners |= {(x, SIZE - 1 - y) for x, y in corners}
    for y in range(SIZE):
        for x in range(SIZE):
            if (x, y) in corners:
                g[y][x] = "."
            elif x in (0, SIZE - 1) or y in (0, SIZE - 1):
                g[y][x] = "e"
    return g


def line(p, q):
    """Bresenham from p to q, inclusive."""
    (x0, y0), (x1, y1) = p, q
    pts = []
    dx, dy = abs(x1 - x0), -abs(y1 - y0)
    sx, sy = (1 if x0 < x1 else -1), (1 if y0 < y1 else -1)
    err = dx + dy
    while True:
        pts.append((x0, y0))
        if (x0, y0) == (x1, y1):
            return pts
        e2 = 2 * err
        if e2 >= dy:
            err += dy
            x0 += sx
        if e2 <= dx:
            err += dx
            y0 += sy


def outline(g, body):
    """Ink on every tile pixel that touches the body (8 neighbours)."""
    for x, y in body:
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                n = (x + dx, y + dy)
                if n not in body and 1 <= n[0] < SIZE - 1 and 1 <= n[1] < SIZE - 1 and g[n[1]][n[0]] == "t":
                    g[n[1]][n[0]] = "k"


def write(folder, frames, note):
    d = HERE / folder
    d.mkdir(parents=True, exist_ok=True)
    (d / "palette.txt").write_text(PALETTE)
    for old in d.glob("frame-*.txt"):
        old.unlink()
    for i, g in enumerate(frames, start=1):
        rows = "\n".join("".join(r) for r in g)
        (d / f"frame-{i}.txt").write_text(f"# frame {i} of {len(frames)}: {note[i - 1]}\n{rows}\n")
    print(f"{folder}: {len(frames)} frames")


# ---------------------------------------------------------------- the I

X0, X1 = 9, 22  # the bars' span
TOP, BOT = 6, 25  # the glyph's top and bottom rows at rest
BAR = 3  # a bar's height
LEFT, RIGHT, MID = 11, 20, 15  # the coil's turning columns
TURNS = 3  # turning points between the bars: two and a half zigzags


def glyph_i(c):
    """The I compressed by c pixels: the top bar sits c lower, the coil is shorter."""
    bars = {}
    for y in range(TOP + c, TOP + c + BAR):
        for x in range(X0, X1 + 1):
            bars[(x, y)] = "h" if y == TOP + c else "d" if y == TOP + c + BAR - 1 else "a"
    for y in range(BOT - BAR + 1, BOT + 1):
        for x in range(X0, X1 + 1):
            bars[(x, y)] = "h" if y == BOT - BAR + 1 else "d" if y == BOT else "a"
    y0, y1 = TOP + c + BAR, BOT - BAR  # the coil spans y0..y1, touching both bars
    pts = [(MID, y0)]
    for k in range(1, TURNS + 1):
        x = RIGHT if k % 2 else LEFT
        pts.append((x, round(y0 + k * (y1 - y0) / (TURNS + 1))))
    pts.append((MID, y1))
    coil = {}
    for p, q in zip(pts, pts[1:]):
        for x, y in line(p, q):
            coil[(x, y)] = "a"
            coil[(x + 1, y)] = "d"
    return bars, coil


def outline4(g, body):
    """Ink on the four neighbours only, so the gaps between coil turns stay open."""
    for x, y in body:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            n = (x + dx, y + dy)
            if n not in body and g[n[1]][n[0]] == "t":
                g[n[1]][n[0]] = "k"


def frames_i():
    out, notes = [], []
    for c in (0, 1, 2, 3, 2, 1):
        g = tile()
        bars, coil = glyph_i(c)
        outline(g, set(bars))
        outline4(g, set(bars) | set(coil))
        for (x, y), key in {**coil, **bars}.items():
            g[y][x] = key
        g[TOP + c][X0 + 1] = "w"
        out.append(g)
        notes.append(f"the spring compressed by {c}")
    return out, notes


# --------------------------------------------------------- the pendulum

PIVOT = (15, 7)
ROD = 13.0
BOB_R = 4.6


def frames_pendulum():
    out, notes = [], []
    angles = [30 * math.sin(2 * math.pi * i / 8) for i in range(8)]
    for deg in angles:
        th = math.radians(deg)
        cx = PIVOT[0] + 0.5 + ROD * math.sin(th)
        cy = PIVOT[1] + 0.5 + ROD * math.cos(th)
        bob = {
            (x, y)
            for y in range(SIZE)
            for x in range(SIZE)
            if (x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2 <= BOB_R**2
        }
        g = tile()
        # the bracket: a grey bar across the top with the pivot pin
        for x in range(PIVOT[0] - 4, PIVOT[0] + 6):
            g[PIVOT[1] - 1][x] = "g"
        for x in range(PIVOT[0] - 5, PIVOT[0] + 7):
            g[PIVOT[1] - 2][x] = "k"
            g[PIVOT[1]][x] = "k"
        g[PIVOT[1] - 1][PIVOT[0] - 5] = "k"
        g[PIVOT[1] - 1][PIVOT[0] + 6] = "k"
        # the rod, ink, from under the bracket to the bob's centre
        end = (int(cx), int(cy))
        for x, y in line((PIVOT[0], PIVOT[1] + 1), end):
            if g[y][x] == "t":
                g[y][x] = "k"
        # the bob with its outline, shading and highlight
        body = set(bob)
        outline(g, body)
        for x, y in body:
            around = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            if any(n not in body for n in around):
                g[y][x] = "k"
            else:
                diag = (x + 0.5 - cx) + (y + 0.5 - cy)
                g[y][x] = "d" if diag > 2.5 else "h" if diag < -4.5 else "a"
        hx, hy = int(cx - 2), int(cy - 2)
        if g[hy][hx] in "ah":
            g[hy][hx] = "w"
        out.append(g)
        notes.append(f"the bob at {deg:+.0f} degrees")
    return out, notes


f, n = frames_i()
write("involve-i", f, n)
f, n = frames_pendulum()
write("involve-pendulum", f, n)
