"""Masonry that carries no tension, calculated without the formulas of the library.

Across the wall: a strip over the height in its deflected shape. The thrust line follows from the
forces above each section and the curvature from a pressure that is linear up to fd. The strip stands
while an equilibrium exists. There is no limit on the strain beyond fd.
In its plane: a row of fibres that can only press. Each joint slides on its pressed fibres.
"""
from collections.abc import Callable
from dataclasses import dataclass
from math import inf, sqrt

NODES = 40


@dataclass
class Strip:
    """One millimetre of wall. The top eccentricity adds to the wind."""
    h: float
    t: float
    roof: float
    weight: float     # per mm of height
    fd: float
    modulus: float
    e_top: float = 0.


def curvature(n: float, e: float, t: float, modulus: float, fd: float) -> float | None:
    """Signed curvature under n at the eccentricity e. None where the section cannot carry it."""
    a = t/2 - abs(e)                             # from the pressed face to the resultant
    if n <= 0 or a <= n/fd/2:
        return None
    side = 1 if e >= 0 else -1
    if abs(e) <= t/6 and n/t*(1 + 6*abs(e)/t) <= fd:
        return 12*n*e/(modulus*t**3)
    if abs(e) > t/6 and 2*n/(3*a) <= fd:
        return side*2*n/(9*modulus*a*a)
    linear = sqrt(24*n/fd*(a - n/fd/2))          # behind a plateau at fd
    if n/fd + linear/2 <= t:
        return side*fd/(modulus*linear)
    spare = fd*t - n                             # a plateau, and the whole thickness still pressed
    linear = 3*(t - (fd*t*t/2 - n*a)/spare)
    return side*2*spare/(modulus*linear*linear)


def sweep(s: Strip, q: float, base: float, v: list[float]) -> tuple[list[float], float] | None:
    """New deflections and the slope at the base from the thrust line in the shape v."""
    dx = s.h/NODES
    y = [v[i] + 4*s.h/450*i*(NODES - i)/NODES**2 for i in range(NODES + 1)]
    above = [0.]*(NODES + 1)
    for i in reversed(range(NODES)):
        above[i] = above[i+1] + s.weight*dx*(y[i] + y[i+1])/2
    roof = -s.roof*s.e_top
    prop = (roof + above[0] + q*s.h**2/2 - (s.roof + s.weight*s.h)*base)/s.h
    bends = []
    for i in range(NODES + 1):
        z = s.h - i*dx
        n = s.roof + s.weight*z
        bend = curvature(n, (roof + above[i] + q*z*z/2 - prop*z)/n - y[i], s.t, s.modulus, s.fd)
        if bend is None:
            return None
        bends.append(bend)
    shape, slope = [0.], 0.
    for a, b in zip(bends, bends[1:]):
        shape.append(shape[-1] + slope*dx + (a/3 + b/6)*dx*dx)
        slope += (a + b)/2*dx
    tilt = shape[-1]/s.h
    return [shape[i] - tilt*i*dx for i in range(NODES + 1)], -tilt


def settle(s: Strip, q: float, base: float) -> float | None:
    """Slope at the base in equilibrium, with the resultant there at the distance base."""
    v = [0.]*(NODES + 1)
    for _ in range(300):
        step = sweep(s, q, base, v)
        if step is None or max(map(abs, step[0])) > s.t:
            return None
        gap = max(abs(a - b) for a, b in zip(step[0], v))
        v = [.4*b + .6*a for a, b in zip(step[0], v)]
        if gap < 2e-3:
            return step[1]
    return None


def stands(s: Strip, q: float, bears: bool) -> bool:
    """Pinned at the middle of the base, or on a rigid base that can only press."""
    if not bears:
        return settle(s, q, 0.) is not None
    low, high = 0., s.t/2 - (s.roof + s.weight*s.h)/s.fd/2 - 1e-6
    found = False
    for _ in range(14):
        base = (low + high)/2
        slope = settle(s, q, base)
        if slope is not None:
            found = True
            if slope <= 0:                       # the base stays flat at this shift or a smaller one
                return True
        low = base
    return found


def bisect(low: float, high: float, holds: Callable[[float], bool], steps: int) -> float:
    for _ in range(steps):
        middle = (low + high)/2
        low, high = (middle, high) if holds(middle) else (low, middle)
    return low


def largest_wind(s: Strip, bears: bool) -> float:
    return bisect(0., .02, lambda q: stands(s, q, bears), 18) if stands(s, 1e-9, False) else 0.


def fibres(length: float, t: float, n: float, modulus: float, fd: float, edge: float,
           count: int = 4000) -> tuple[float, float] | None:
    """Moment in the plane and pressed length, with the strain edge at the pressed end."""
    dx = length/count
    places = [(i + .5)*dx for i in range(count)]

    def pressures(bend: float) -> list[float]:
        return [min(fd, max(0., modulus*(edge - bend*x))) for x in places]

    if sum(pressures(0.))*t*dx < n:
        return None
    bend = bisect(0., edge/dx, lambda k: sum(pressures(k))*t*dx > n, 60)
    found = pressures(bend)
    moment = sum(p*(length/2 - x) for p, x in zip(found, places))*t*dx
    return moment, sum(p > 0 for p in found)*dx


def elastic(length: float, t: float, n: float, moment: float, modulus: float,
            count: int = 100) -> tuple[float, float]:
    """Pressed length and strain of the opened edge. Nothing is pressed where the piece turns over."""
    dx = length/count
    places = [(i + .5)*dx for i in range(count)]
    want = length/2 - moment/n                   # from the pressed end to the resultant
    if want <= 0:
        return 0., inf

    def centre(axis: float) -> float:
        found = [max(0., axis - x) for x in places]
        return sum(p*x for p, x in zip(found, places))/sum(found)

    axis = bisect(dx, 100*length, lambda a: centre(a) < want, 40)
    slope = n/(t*dx*sum(max(0., axis - x) for x in places))
    return min(length, axis), max(0., slope*(length - axis))/modulus


@dataclass
class Joints:
    """A piece with the same shear in every joint. Forces at the top and at the base."""
    length: float
    t: float
    h: float
    roof: float
    weight: float
    modulus: float
    cap: float
    base: float       # bond of the joint at the base
    above: float      # bond of every other joint


def sliding(s: Joints, v: float, constant: float, service: float | None, count: int = 100) -> float:
    """Smallest force at which a joint slides. service: the characteristic part of v."""
    least = inf
    for i in range(count + 1):
        x = i/count
        n, bond = s.roof + s.weight*x, s.base if i == count else s.above
        pressed, _ = elastic(s.length, s.t, n, v*s.h*x + constant, s.modulus)
        if pressed < s.length:
            strain = inf if service is None else elastic(
                s.length, s.t, n, service*s.h*x + constant, s.modulus)[1]
            bond = bond if strain <= 1e-4 else 0.
        least = min(least, bond*s.t*pressed + .4*n, s.cap*s.t*pressed)
    return least
