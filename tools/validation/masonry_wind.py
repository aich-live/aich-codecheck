"""Compare the masonry wind rows of a built driver with calculations that carry no tension.
Usage: python tools/validation/masonry_wind.py DRIVER [WORKERS]

It takes about 35 minutes on one core, so it is not part of tools/verify.sh.
The limits were set before the first comparison.
"""
from collections.abc import Callable, Iterable
from itertools import product
import json
from multiprocessing import Pool
from pathlib import Path
from statistics import median
import subprocess
import sys
from typing import Any

sys.path.append(str(Path(__file__).parents[1]/'independent'))
from no_tension import Joints, Strip, fibres, largest_wind, sliding  # noqa: E402

FACING = {'pinned': (1.03, .70), 'bears': (1.03, .60)}   # largest and median ratio to the strip
TURNING = 1.02, .95                                      # the same for the moment of the fibres
SLIDING = 1.02, .95                                      # the same for the shear of the weakest joint
PRESSED = .01                                            # largest deviation of the pressed length
GAMMA = 2.7
Row = dict[str, Any]
Case = tuple[float, ...]


def member(length: float, t: float, fk: float, modulus: float, h: float) -> Row:
    return dict(code='masonry', t=t, length=length, hef=h, modulus=modulus, gamma_m=GAMMA, gamma_v=2.5,
                group=1, fb=2*fk, fk=fk, fvk0=.2, tested_friction=.6, creep=0)


def check(wall: Row, winds: Iterable[Row]) -> list[dict[str, Row]] | None:
    """Rows by name for each station. None where the library refuses the size of the piece."""
    actions = [dict(masonry=dict(n=[1]*3, e=[0]*3, beam=0, wind=w)) for w in winds]
    done = subprocess.run([sys.argv[1]], input=json.dumps(dict(member=wall, actions=actions)),
                          capture_output=True, encoding='utf8')
    if done.returncode:
        assert 'slenderness' in done.stderr or 'small masonry area' in done.stderr, done.stderr
        return None
    found: list[dict[str, Row]] = [{} for _ in actions]
    for row in json.loads(done.stdout)['checks']:
        found[row['station']][row['name']] = row
    return found


def largest(wall: Row, name: str, high: float, load: Callable[[float], Row]) -> float | None:
    """Largest load up to high at which the named row passes."""
    low = 0.
    for _ in range(5):
        step = (high - low)/32
        steps = [low + step*i for i in range(33)]
        rows = check(wall, map(load, steps))
        if rows is None:
            return None
        passing = [x for x, r in zip(steps, rows) if r[name]['pass']]
        if not passing:
            return 0.
        low, high = max(passing), min(high, max(passing) + step)
    return low


def wind(h: float, roof: float, weight: float, base: str = 'pinned', q: float = 0., width: float = 1000.,
         e_top: float = 0., v: float = 0., offset: float = 0., service: float | None = None) -> Row:
    n = roof + weight
    known = None if service is None else dict(v=service, n=n)
    return dict(in_plane=dict(v=v, arm=h, m=0, n=n, n_max=n, offset=offset, service=known),
                facing=dict(q=q, width=width, h=h, n_top=roof, weight=weight, e_top=e_top, top='tied', base=base))


def facing(case: Case) -> tuple[Case, dict[str, tuple[float, float]]] | None:
    """Pressure allowed by the library and carried by the strip, on both bases."""
    t, h, roof, gamma, fk, stiffness, e_top = case
    density, e = gamma*1e-6*t, e_top*t
    wall = member(1000, t, fk, stiffness*fk, h)
    strip = Strip(h, t, roof, density, fk/GAMMA, stiffness*fk, e)
    found = {}
    for base in FACING:
        q = largest(wall, 'facing wall', .02, lambda q: wind(
            h, roof*1e3, density*h*1e3, base=base, q=q, e_top=e))
        if q is None:
            return None
        found[base] = q, largest_wind(strip, base == 'bears')
    return case, found


def turning(case: Case) -> tuple[float, float | None] | None:
    """Moment resistance and pressed length of a squat piece against the fibres."""
    length, t, stress, fk, stiffness = case
    fd, h = fk/GAMMA, 2.5*t
    n = stress*fd*t*length
    exact = fibres(length, t, n, stiffness*fk, fd, .002)
    if exact is None:
        return None
    wall = member(length, t, fk, stiffness*fk, h)

    def load(moment: float) -> Row:
        # All joints keep their bond, so the base with the shortest pressed length governs the shear.
        return wind(h, n - 1, 1, width=length, v=moment/h, service=1e-3*moment/h)

    limit = largest(wall, 'overturning', n*length/2, load)
    if limit is None:
        return None
    elastic = fibres(length, t, n, stiffness*fk, fd, .9*fd/(stiffness*fk))
    if elastic is None or elastic[1] >= .999*length:
        return limit/exact[0], None
    rows = check(wall, [load(elastic[0])])
    assert rows is not None
    return limit/exact[0], rows[0]['in-plane shear']['values']['lc']/elastic[1]


def shear(case: Case) -> list[float]:
    """Shear carried by the weakest joint of a piece against the fibres, for three loads."""
    length, t, roof, gamma, base, above, off = case
    h, weight = 2600., gamma*1e-6*t*2600*length
    wall = member(length, t, 2.5, 2500, h) | dict(fvk0=base, fvk0_above=above)
    joints = Joints(length, t, h, roof*length, weight, 2500, .065*wall['fb'], base, above)
    n, constant = roof*length + weight, (roof*length + weight)*off*length
    loads = [(share*n*length/2/h, known) for share in (.3, .6, .9) for known in (True, False)]
    rows = check(wall, [wind(h, roof*length, weight, width=length, v=v, offset=off*length,
                             service=v/1.5 if known else None) for v, known in loads])
    assert rows is not None
    ratios = []
    for (v, known), found in zip(loads, rows):
        exact = sliding(joints, v, constant, v/1.5 if known else None)
        values = found['in-plane shear']['values']
        carried = values['vrd']*values['c']*wall['gamma_v']
        assert exact > 0 or carried == 0, case
        ratios += [carried/exact] if exact > 0 else []
    return ratios


def judge(name: str, ratios: list[float], largest: float, middle: float) -> bool:
    good = max(ratios) <= largest and median(ratios) >= middle
    print(f'{name}: {len(ratios)} cases, median {median(ratios):.3f} (at least {middle}), '
          f'largest {max(ratios):.4f} (at most {largest}), {"within" if good else "OUTSIDE"}')
    return good


def main(workers: int) -> None:
    walls = list(product((100, 125, 150, 175, 200, 240, 300), (2400, 3000, 3600), (1, 3, 6, 10, 20, 40),
                         (6, 18), (1.5, 2.5, 5, 10), (700, 1000), (0, 1/6)))
    pieces = list(product((600, 1000, 1500, 2000, 3000, 4000, 6000), (100, 150, 200, 300),
                          (.01, .03, .06, .1, .2, .3, .45), (1.5, 2.5, 5, 10), (700, 1000)))
    slid = list(product((1000, 1500, 2500, 4000, 6000), (100, 150, 240), (1, 3, 10, 40), (6, 18),
                        ((0, 0), (.1, .1), (.2, .2), (0, .2), (.2, .1)), (0, 1/12)))
    joints = [(length, t, roof, gamma, *bond, off) for length, t, roof, gamma, bond, off in slid]
    with Pool(workers) as pool:
        faced = [r for r in pool.map(facing, walls, chunksize=8) if r]
        turned = [r for r in pool.map(turning, pieces, chunksize=8) if r]
        carried = [x for r in pool.map(shear, joints, chunksize=8) for x in r]
    print(f'{len(walls)} walls, {len(walls) - len(faced)} refused as too slender; '
          f'{len(pieces)} pieces, {len(pieces) - len(turned)} refused as too small')
    good = []
    for base, limits in FACING.items():
        assert all(r[base][0] == 0 for _, r in faced if r[base][1] == 0), 'passes a wall that cannot stand'
        ratios = [r[base][0]/r[base][1] for _, r in faced if r[base][1] > 0]
        good.append(judge(f'facing wall, {base}', ratios, *limits))
    good.append(judge('overturning', [r[0] for r in turned], *TURNING))
    good.append(judge('in-plane shear', carried, *SLIDING))
    lengths = [r[1] for r in turned if r[1]]
    off = max(abs(x - 1) for x in lengths)
    good.append(off <= PRESSED)
    print(f'pressed length: {len(lengths)} opened joints, largest deviation {off:.4f} (at most {PRESSED})')
    if not all(good):
        sys.exit('outside the limits')


if __name__ == '__main__':
    main(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
