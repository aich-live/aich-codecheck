"""Compare column and reinforced wall reports from two release drivers.
Usage: python tools/validation/baseline.py BEFORE AFTER

Reports with rm from 0 to 1 or without compression must match byte for byte. With rm below 0 the
total may rise to |rm M| + N ei + M2/2, the moment at the far end in double curvature. Every other
column value stays the same unless the other trial governs. Utilisation may not fall.
"""
from collections import Counter, defaultdict
from collections.abc import Iterator
from itertools import product
import json
from math import isclose
import subprocess
import sys
from typing import Any

Action = dict[str, float]
Model = dict[str, Any]
Check = dict[str, Any]
SECTIONS = ((300, 400, 350, 250, 490.87), (200, 200, 165, 165, 113.1), (900, 250, 200, 850, 804.2),
            (400, 400, 350, 350, 800))
RATIOS = (-1, -.5, 0, .5, .9, 1)
LEVELS = (0, 2, 9.5, 14, 21, 45, 120)


def report(driver: str, member: Model, actions: list[dict[str, object]]) -> str:
    text = json.dumps(dict(member=member, actions=actions))
    done = subprocess.run([driver], input=text, capture_output=True, encoding='utf8')
    return done.stdout if done.returncode == 0 else 'refused ' + done.stderr


def columns() -> Iterator[tuple[Model, list[Action]]]:
    for section, lengths, rm, height, creep, factor in product(
            SECTIONS, ((900, 900), (2700, 3300), (4100, 2700), (6000, 6000), (7300, 6100)), RATIOS,
            (None, 6000), (0, 1.5), (None, .7)):
        b, h, d, dz, area = section
        x, y = b/2-(b-dz), h/2-(h-d)
        bars = [[i*x, j*y, area] for i, j in product((-1, 1), repeat=2)]
        column = dict(lengths=lengths, creep=creep, rm=rm, dz=dz, height=height, factor_a=factor)
        member: Model = dict(code='concrete', b=b, h=h, d=d, fck=30, fyk=500, bars=bars, column=column)
        actions = [dict(n=level*20*b*h, my=level*20*b*h*ey, mz=-level*20*b*h*ez)
                   for level, ey, ez in product((.1, .35, .6, .8), LEVELS, LEVELS)]
        yield member, actions


def walls() -> Iterator[tuple[Model, list[Action]]]:
    for t, l0, steel, rm, creep in product(
            (150, 200, 240), (2400, 2800, 4000, 4500, 6000), (800, 4000), RATIOS, (0, 1.5)):
        design = dict(fck=30, fyk=500, d=t-40, vertical=steel, horizontal=steel/2, creep=creep, rm=rm)
        actions = [dict(n=n, e=e) for n, e in product(
            (1e5, 333333.3, 1e6, 2e6), (0, 5, 7, 10, 13, 16, 40, 80, 120, 160))]
        yield dict(code='wall', t=t, l0=l0, design=dict(reinforced=design)), actions


def stations(text: str) -> list[list[Check]]:
    groups: dict[int, list[Check]] = defaultdict(list)
    for check in json.loads(text)['checks']:
        groups[check['station']].append(check)
    return [groups[i] for i in sorted(groups)]


def highest(checks: list[Check]) -> float:
    return max(float(c['utilisation']) for c in checks)


def classify(old: list[Check], new: list[Check], rm: float, action: Action) -> list[str]:
    """Name the changes in one station with rm below 0."""
    passing = ['passing before'] if highest(old) <= 1 else []
    if old == new:
        return ['identical with rm below 0', *passing]
    before, after = ([c['values'] for c in v if c['name'].startswith('curvature')] for v in (old, new))
    moments = [action['n']*action['e']] if 'e' in action else [action['my'], action['mz']]
    names = ['report changed', *passing]
    if [v['ei'] for v in before] == [v['ei'] for v in after]:
        for b, a, moment in zip(before, after, moments, strict=True):
            far = abs(rm*moment) + action['n']*b['ei'] + b['second']/2
            assert a == b | {'total': a['total']}, (b, a)
            assert isclose(a['total'], max(b['total'], far), rel_tol=1e-12), (b, a, far)
    else:
        assert [(v['limit'], v['second']) for v in before] == [(v['limit'], v['second']) for v in after]
        names.append('other trial governs')
    # Bisection leaves differences near rounding error.
    low, high = highest(old), highest(new)
    assert high >= low*(1 - 1e-9), (old, new)
    if high > low*(1 + 1e-9):
        names += ['utilisation higher'] + (['passing before and higher'] if passing else [])
    return names + (['pass to fail'] if low <= 1 < high else [])


def compare(kind: str, drivers: tuple[str, str], member: Model, rm: float,
            actions: list[Action], stats: Counter[str], rises: dict[str, float]) -> None:
    loads: list[dict[str, object]] = [{**a} if kind == 'column' else dict(wall=a) for a in actions]
    old, new = (report(driver, member, loads) for driver in drivers)
    assert not old.startswith('refused'), (member, old)
    if rm >= 0:
        assert old == new, member
        stats[f'{kind}: rm from 0 to 1, byte-identical'] += len(actions)
        return
    for action, before, after in zip(actions, stations(old), stations(new), strict=True):
        stats.update(f'{kind}: {name}' for name in classify(before, after, rm, action))
        if highest(before) <= 1:
            rises[kind] = max(rises[kind], highest(after)/highest(before) - 1)


def main(before: str, after: str) -> None:
    stats: Counter[str] = Counter()
    rises: dict[str, float] = defaultdict(float)
    drivers = before, after
    for member, actions in columns():
        compare('column', drivers, member, member['column']['rm'], actions, stats, rises)
        # Without compression rm has no effect.
        compare('column', drivers, member, 1, [dict(n=-1e5, my=1e7), dict(my=1e7)], stats, rises)
    for member, actions in walls():
        compare('wall', drivers, member, member['design']['reinforced']['rm'], actions, stats, rises)
    print(json.dumps(dict(sorted(stats.items())), indent=2))
    print('largest rise of a passing station', {kind: round(rise, 4) for kind, rise in rises.items()})
    for kind in 'column', 'wall':
        assert stats[f'{kind}: utilisation higher'], 'both drivers behave alike; check for a stale build'


if __name__ == '__main__':
    main(*sys.argv[1:])
