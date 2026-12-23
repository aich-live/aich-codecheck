"""Compare column and reinforced wall reports from two release drivers.
Usage: python tools/validation/baseline.py BEFORE AFTER

Reports must match byte for byte unless rm is below 1 and the first-order moment in a plane
comes mainly from imperfection (EN 1992-1-1 5.8.3.1(1)). There the limit may fall and the
first-order and second-order moments may rise. No utilisation may fall.
"""
from collections import Counter, defaultdict
from collections.abc import Iterator
from itertools import product
import json
from math import sqrt
import subprocess
import sys
from typing import Any

Action = dict[str, float]
Model = dict[str, object]
Check = dict[str, Any]
SECTIONS = ((300, 400, 350, 250, 490.87), (200, 200, 165, 165, 113.1), (900, 250, 200, 850, 804.2))
RATIOS = (-1, -.5, 0, .5, .9, 1)
LEVELS = (0, 2, 9.5, 14, 21, 45, 120)


def report(driver: str, member: Model, actions: list[dict[str, object]]) -> str:
    text = json.dumps(dict(member=member, actions=actions))
    done = subprocess.run([driver], input=text, capture_output=True, encoding='utf8')
    return done.stdout if done.returncode == 0 else 'refused ' + done.stderr


def imperfect(length: float, height: float | None, side: float, e: float) -> bool:
    reduction = 1. if height is None else min(1., max(2/3, 2/sqrt(height/1000)))
    ei = reduction*length/400
    return e <= ei or e + ei < max(20, side/30)


def columns() -> Iterator[tuple[Model, list[Action], list[Action]]]:
    """Yield a member with its unaffected and affected actions."""
    for section, lengths, rm, height, creep, factor in product(
            SECTIONS, ((900, 900), (2700, 3300), (4100, 2700), (7300, 6100)), RATIOS,
            (None, 6000), (0, 1.5), (None, .7)):
        b, h, d, dz, area = section
        x, y = b/2-(b-dz), h/2-(h-d)
        bars = [[i*x, j*y, area] for i, j in product((-1, 1), repeat=2)]
        column = dict(lengths=lengths, creep=creep, rm=rm, dz=dz, height=height, factor_a=factor)
        member: Model = dict(code='concrete', b=b, h=h, d=d, fck=30, fyk=500, bars=bars, column=column)
        same, changed = [], []
        for level, ey, ez in product((.1, .35, .6), LEVELS, LEVELS):
            n = level*20*b*h
            action = dict(n=n, my=n*ey, mz=-n*ez)
            planes = zip(lengths, (h, b), (ey, ez))
            affected = rm < 1 and any(imperfect(l, height, side, e) for l, side, e in planes)
            (changed if affected else same).append(action)
        same += [dict(n=-1e5, my=1e7), dict(my=1e7)]
        yield member, same, changed


def walls() -> Iterator[tuple[Model, list[dict[str, object]]]]:
    for t, l0, rm, creep in product((150, 200, 240), (2400, 2800, 4000), RATIOS, (0, 1.5)):
        design = dict(fck=25, fyk=500, d=t-40, vertical=800, horizontal=400, creep=creep, rm=rm)
        actions = [dict(wall=dict(n=n, e=e)) for n, e in product(
            (1e5, 2e5, 333333.3), (0, 5, 6, 7, 10, 12, 13, 14, 40))]
        yield dict(code='wall', t=t, l0=l0, design=dict(reinforced=design)), actions


def stations(text: str) -> list[list[Check]]:
    groups: dict[int, list[Check]] = defaultdict(list)
    for check in json.loads(text)['checks']:
        groups[check['station']].append(check)
    return [groups[i] for i in sorted(groups)]


def compare_affected(old: list[Check], new: list[Check], stats: Counter[str]) -> None:
    """Classify one changed station."""
    curves = [[c['values'] for c in v if c['name'].startswith('curvature')] for v in (old, new)]
    assert all(a['limit'] <= b['limit'] for b, a in zip(*curves)), (old, new)
    before, after = (max(c['utilisation'] for c in v) for v in (old, new))
    added = any(b['second'] < a['second'] for b, a in zip(*curves))
    same_trial = all(b['ei'] == a['ei'] for b, a in zip(*curves))
    raised = any(b['total'] < a['total'] for b, a in zip(*curves))
    for row in curves[0] + curves[1]:
        row.pop('limit')
    if old == new:
        stats['limit value only'] += 1
        return
    assert added or raised or not same_trial, (old, new)
    # Bisection leaves differences near rounding error.
    assert after >= before*(1 - 1e-9), (old, new)
    name = 'second-order moment added' if added else 'first-order moment raised only'
    stats[name] += 1
    stats['changed moments, utilisation higher'] += after > before*(1 + 1e-9)
    stats['changed moments, pass to fail'] += before <= 1 < after


def main(before: str, after: str) -> None:
    stats: Counter[str] = Counter()
    for member, same, changed in columns():
        old = report(before, member, same)
        assert not old.startswith('refused'), (member, old)
        assert old == report(after, member, same), member
        stats['identical column stations'] += len(same)
        if changed:
            pair = [stations(report(driver, member, changed)) for driver in (before, after)]
            assert len(pair[0]) == len(pair[1]) == len(changed), member
            for before_rows, after_rows in zip(*pair):
                compare_affected(before_rows, after_rows, stats)
    for wall, loads in walls():
        old = report(before, wall, loads)
        assert not old.startswith('refused'), (wall, old)
        assert old == report(after, wall, loads), wall
        stats['identical wall stations'] += len(loads)
    print(json.dumps(stats, indent=2))
    assert stats['changed moments, utilisation higher'], 'both drivers behave alike; check for a stale build'


if __name__ == '__main__':
    main(*sys.argv[1:])
