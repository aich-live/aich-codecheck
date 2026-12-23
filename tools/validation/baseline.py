"""Compare column and reinforced wall reports from two release drivers.
Usage: python tools/validation/baseline.py BEFORE AFTER

Reports with rm = 1 or without compression must match byte for byte. With rm below 1 the end
moments include the imperfection. There the limit may fall and moments may rise. Column
utilisation may not fall. A wall may fall only where 0.6.1 took M01 = M02 above the minimum.
"""
from collections import Counter, defaultdict
from collections.abc import Iterator
from itertools import product
import json
import subprocess
import sys
from typing import Any

Action = dict[str, float]
Model = dict[str, Any]
Check = dict[str, Any]
SECTIONS = ((300, 400, 350, 250, 490.87), (200, 200, 165, 165, 113.1), (900, 250, 200, 850, 804.2))
RATIOS = (-1, -.5, 0, .5, .9, 1)
LEVELS = (0, 2, 9.5, 14, 21, 45, 120)


def report(driver: str, member: Model, actions: list[dict[str, object]]) -> str:
    text = json.dumps(dict(member=member, actions=actions))
    done = subprocess.run([driver], input=text, capture_output=True, encoding='utf8')
    return done.stdout if done.returncode == 0 else 'refused ' + done.stderr


def columns() -> Iterator[tuple[Model, list[Action]]]:
    for section, lengths, rm, height, creep, factor in product(
            SECTIONS, ((900, 900), (2700, 3300), (4100, 2700), (7300, 6100)), RATIOS,
            (None, 6000), (0, 1.5), (None, .7)):
        b, h, d, dz, area = section
        x, y = b/2-(b-dz), h/2-(h-d)
        bars = [[i*x, j*y, area] for i, j in product((-1, 1), repeat=2)]
        column = dict(lengths=lengths, creep=creep, rm=rm, dz=dz, height=height, factor_a=factor)
        member: Model = dict(code='concrete', b=b, h=h, d=d, fck=30, fyk=500, bars=bars, column=column)
        actions = [dict(n=level*20*b*h, my=level*20*b*h*ey, mz=-level*20*b*h*ez)
                   for level, ey, ez in product((.1, .35, .6), LEVELS, LEVELS)]
        yield member, actions


def walls() -> Iterator[tuple[Model, list[Action]]]:
    for t, l0, rm, creep in product((150, 200, 240), (2400, 2800, 4000, 6000), RATIOS, (0, 1.5)):
        design = dict(fck=25, fyk=500, d=t-40, vertical=800, horizontal=400, creep=creep, rm=rm)
        actions = [dict(n=n, e=e) for n, e in product(
            (1e5, 2e5, 333333.3), (0, 5, 6, 7, 10, 12, 13, 14, 16, 40))]
        yield dict(code='wall', t=t, l0=l0, design=dict(reinforced=design)), actions


def stations(text: str) -> list[list[Check]]:
    groups: dict[int, list[Check]] = defaultdict(list)
    for check in json.loads(text)['checks']:
        groups[check['station']].append(check)
    return [groups[i] for i in sorted(groups)]


def classify(old: list[Check], new: list[Check], relieved: bool) -> list[str]:
    """Name the changes in one station. A relieved station may report less."""
    curves = [[c['values'] for c in v if c['name'].startswith('curvature')] for v in (old, new)]
    assert all(a['limit'] <= b['limit'] for b, a in zip(*curves)), (old, new)
    before, after = (max(c['utilisation'] for c in v) for v in (old, new))
    added = any(b['second'] < a['second'] for b, a in zip(*curves))
    if old == new:
        return ['identical with rm below 1']
    for row in curves[0] + curves[1]:
        row.pop('limit')
    if old == new:
        return ['limit value only']
    # Bisection leaves differences near rounding error.
    lower, higher = after < before*(1 - 1e-9), after > before*(1 + 1e-9)
    assert relieved or not lower, (old, new)
    names = ['second-order moment added' if added else 'first-order moment changed only']
    names += ['utilisation higher'] if higher else ['utilisation lower'] if lower else []
    return names + (['pass to fail'] if before <= 1 < after else [])


def compare(kind: str, drivers: tuple[str, str], member: Model, rm: float,
            actions: list[Action], stats: Counter[str]) -> None:
    loads: list[dict[str, object]] = [a if kind == 'column' else dict(wall=a) for a in actions]
    old, new = (report(driver, member, loads) for driver in drivers)
    assert not old.startswith('refused'), (member, old)
    if rm == 1:
        assert old == new, member
        stats[f'{kind}: rm = 1, byte-identical'] += len(actions)
        return
    pairs = list(zip(actions, stations(old), stations(new), strict=True))
    for action, before, after in pairs:
        ei = member['l0']/400 if kind == 'wall' else 0
        relieved = kind == 'wall' and action['e'] <= ei and action['e'] + ei > 20
        stats.update(f'{kind}: {name}' for name in classify(before, after, relieved))


def main(before: str, after: str) -> None:
    stats: Counter[str] = Counter()
    drivers = before, after
    for member, actions in columns():
        compare('column', drivers, member, member['column']['rm'], actions, stats)
        # Without compression rm has no effect.
        compare('column', drivers, member, 1, [dict(n=-1e5, my=1e7), dict(my=1e7)], stats)
    for member, actions in walls():
        compare('wall', drivers, member, member['design']['reinforced']['rm'], actions, stats)
    print(json.dumps(dict(sorted(stats.items())), indent=2))
    assert stats['column: utilisation higher'], 'both drivers behave alike; check for a stale build'


if __name__ == '__main__':
    main(*sys.argv[1:])
