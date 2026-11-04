"""Measures a test reads from a trajectory (rung P.2): the helpers the
ladder's tests wrote inline, made shared for level 4 (plan section 2: the
hub intake and string payout, windowed tensions, the drive ratio).

The ladder's own tests (levels 1 - 3) keep their inline versions, so that
their measures stay exactly as they were recorded; level 4's tests use
these.  Each takes plain arrays (a Trajectory's fields, or Solver.state()
dicts), nothing of the solver.
"""

import numpy as np


def material_coordinate(l0):
    """The rest-length material coordinate of each particle of a cable,
    from its rest lengths l0 (one per segment): sigma_0 = 0, sigma_i =
    l0_0 + ... + l0_(i-1).  A material point keeps its sigma however the
    cord moves or stretches."""
    return np.r_[0.0, np.cumsum(np.asarray(l0, float))]


def axis_angle(x, origin, axis, ref):
    """Each point's angle about the line (origin, axis), from the direction
    `ref` (made perpendicular to the axis), right-handed about the axis."""
    a = np.asarray(axis, float)
    a = a / np.linalg.norm(a)
    e1 = np.asarray(ref, float) - a * np.dot(ref, a)
    e1 = e1 / np.linalg.norm(e1)
    e2 = np.cross(a, e1)
    d = np.asarray(x, float) - np.asarray(origin, float)
    return np.arctan2(d @ e2, d @ e1)


def material_crossing(x, sigma, origin, axis, ref, before=None, sense=-1):
    """Where a cable crosses the half-plane bounded by the line (origin,
    axis) that contains direction `ref` - a marker fixed in a drum's frame,
    a quarter turn into the wound cord (rung 2.4's payout measure).
    Returns (sigma at the crossing, the segment index i, the fraction f
    along it), linear in angle between particles i and i + 1.

    `sense` -1 takes crossings where the angle about the axis goes from
    positive to non-positive along the cable (+1 the other way); only
    crossings within half a radian of the plane count (not the far side of
    the axis), and of those the last before particle index `before` (the
    take-off: the crossing nearest it in the groove).  Raises if there is
    none.  The payout is then the difference of sigma between two times,
    times (1 + T / EA) at the tension the cord passed the marker at."""
    th = axis_angle(x, origin, axis, ref) * (-sense)
    cross = np.nonzero((th[:-1] > 0) & (th[1:] <= 0) & (th[:-1] < 0.5))[0]
    if before is not None:
        cross = cross[cross < before]
    if not len(cross):
        raise ValueError("the cable does not cross the marker's half-plane")
    i = int(cross.max())
    f = th[i] / (th[i] - th[i + 1])
    sigma = np.asarray(sigma, float)
    return float(sigma[i] + f * (sigma[i + 1] - sigma[i])), i, float(f)


def windowed(y, window):
    """The moving mean of y over `window` samples ('valid': len(y) -
    window + 1 values).  Rungs 1.1 - 2.8 read tensions through a window of
    eight periods of the slowest mode that carries the reading (the cord's
    axial mode, or a load's bounce on it), so the waves those modes carry
    average out of the reading and what remains is the quasi-static
    tension."""
    y = np.asarray(y, float)
    window = int(window)
    if window < 1 or window > len(y):
        raise ValueError(f"a window of {window} samples on {len(y)}")
    return np.convolve(y, np.ones(window) / window, mode="valid")


windowed_tension = windowed


def eight_periods(frequency, dt):
    """The ladder's window: eight periods of `frequency` (Hz) in samples of dt."""
    return int(round(8.0 / frequency / dt))


def least_squares_ratio(x, y):
    """The least-squares slope of y against x (y = a + b x): a travel
    ratio read from two progress histories (rung 2.7's block against its
    pulled end, rung 4.3's drive end against B), insensitive to the noise
    a ratio of end points carries."""
    return float(np.polyfit(np.asarray(x, float), np.asarray(y, float), 1)[0])


def polyline_length(x, i0=0, i1=None):
    """The geometric length of particles i0 .. i1 (inclusive) of a cable."""
    x = np.asarray(x, float)
    i1 = len(x) - 1 if i1 is None else i1
    return float(np.linalg.norm(np.diff(x[i0:i1 + 1], axis=0), axis=1).sum())


def stretch(tension, l0, EA):
    """The stretch of the segments whose tensions and rest lengths are
    given: sum of T l0 / EA (m) - the correction a cord's stretch makes to
    a geometric reading (plan section 2: drive_path_error's stretch term)."""
    return float(np.sum(np.asarray(tension, float) * np.asarray(l0, float)) / EA)
