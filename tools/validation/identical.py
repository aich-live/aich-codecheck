"""Compare the 0.6.3 release with the least-moment and masonry wind changes.
Usage: python tools/validation/identical.py BEFORE AFTER

A beam with unequal bars may not hold its axial force without a moment. Its row `strain compatibility` may then
change to the parabola-rectangle law, named by its clause. Either the use was infinite before, or the near limit
of the moments governs and the use rises. No other row, member or value may change.

Columns and walls come from the grids of baseline.py, with their action signs. Beams have bars on one face, on
both, or at random places, in bending with tension, without axial force and with compression. Some loads come
close to the tension resistance of the bars, where the neutral axis is at the edge of the section.
"""
from collections import Counter
from collections.abc import Iterator
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from itertools import islice, product
import os
from pathlib import Path
from random import Random
import subprocess
import sys
from typing import Any

from baseline import Model, columns, report, walls
from masonry_baseline import SHEAR, report as masonry_report
from stations import GROUPS

Actions = list[dict[str, Any]]
Case = tuple[str, Model, Actions]
AXIAL: tuple[float, ...] = (-2, -.3, 0, .02, .3, 2, 6, 10)
SIZES = (.1, 1.7)
TENSION = (.9, .999, .999999, 1 - 1e-10)
MOMENTS: tuple[tuple[float, float], ...] = ((1, 0), (-1, 0), (0, 1), (1, .1), (-1, .5), (.3, -1), (1e-6, 1))


def concrete(b: float, h: float, bars: list[list[float]]) -> Model:
    return dict(code='concrete', b=b, h=h, d=.88*h, fck=25, fyk=500, bars=bars)


def loads(b: float, h: float, bars: list[list[float]]) -> Actions:
    tension = sum(area for *_, area in bars)*500/1.15
    forces = [(n*b*h, size) for n, size in product(AXIAL, SIZES)] + [(-share*tension, 1e-4) for share in TENSION]
    return [dict(n=n, my=size*b*h*h*y, mz=size*b*b*h*z) for (n, size), (y, z) in product(forces, MOMENTS)]


def beams(random: Random) -> Iterator[Case]:
    for b, h, faces in product((200., 300., 450.), (200., 400., 700.), ((-1,), (1,), (-1, 1))):
        bars = [[i*(b/2 - 40), j*(h/2 - 40), .005*b*h/len(faces)] for i, j in product((-1, 1), faces)]
        # Bending needs steel below the axis. A sagging moment with top bars alone is refused by both.
        yield 'beam', concrete(b, h, bars), loads(b, h, bars)
    for _ in range(400):
        b, h = random.uniform(150, 900), random.uniform(150, 900)
        bars = [[random.uniform(-.45, .45)*b, random.uniform(-.45, .45)*h, random.uniform(80, 800)]
                for _ in range(random.randint(2, 9))]
        yield 'random bars', concrete(b, h, bars), loads(b, h, bars)


def cases() -> Iterator[Case]:
    for member, actions in columns():
        yield 'column', member, [*actions, dict(n=-1e5, my=1e7), dict(my=1e7)]
    for member, actions in walls():
        yield 'wall', member, [dict(wall=a) for a in actions]
    yield from beams(Random(8))
    for name, (source, count) in GROUPS.items():
        for item in islice(source, count):
            yield name, item['member'], item['actions']


def changed(member: Model, old: str, new: str) -> str:
    """Tell which of the two permitted changes a station has. Digits are compared as text."""
    assert member['code'] == 'concrete' and 'column' not in member, member
    before, after = (json.loads(text, parse_float=str, parse_int=str)['checks'] for text in (old, new))
    [(p, q)] = [pair for pair in zip(before, after, strict=True) if pair[0] != pair[1]]
    assert p['name'] == q['name'] == 'strain compatibility', (p, q)
    assert q['clause'] == 'EN1992-1-1 3.1.7(1) / 6.1' != p['clause'], (p, q)
    use, least, most = (float(text) for text in (q['utilisation'], q['values']['least'], q['values']['most']))
    if float(p['utilisation']) > 1e300:
        assert use == max(least, 1/most), (p, q)
        return 'infinite before'
    assert use == least > float(p['utilisation']), (p, q)
    return 'near limit governs' + (', passed before' if p['pass'] and not q['pass'] else '')


def compare(drivers: tuple[str, str], case: Case) -> Counter[str]:
    """A member with a refused or a changed station is compared station by station, so that none is skipped."""
    name, member, actions = case
    old, new = (report(driver, member, actions) for driver in drivers)
    if len(actions) > 1 and (old != new or old.startswith('refused')):
        return sum((compare(drivers, (name, member, [action])) for action in actions), Counter())
    if old != new:
        return Counter([f'{name}, {changed(member, old, new)}'])
    return Counter({f'{name}, {"refused by both" if old.startswith("refused") else "identical"}': len(actions)})


def masonry_example(before: str, after: str, path: Path) -> None:
    """Check the two new input shapes and every remaining row of the published vertical example."""
    old, new = (subprocess.run([driver], input=path.read_bytes(), capture_output=True)
                for driver in (before, after))
    assert old.returncode != 0 and not old.stdout, path
    assert new.returncode == 0 and not new.stderr, (path, new.stderr)
    rows = [check['name'] for check in json.loads(new.stdout)['checks']]
    vertical = ['slenderness', 'top', 'middle', 'bottom']
    if path.name == 'masonry-wind.json':
        assert b'unknown field `tested_friction`' in old.stderr, old.stderr
        assert rows == vertical + ['facing wall', 'overturning', SHEAR, 'sliding across'], rows
        return
    assert b'missing field `v`' in old.stderr and rows == vertical, (old.stderr, rows)
    example = json.loads(path.read_bytes())
    member = example['member']
    [load] = [action['masonry'] for action in example['actions']]
    legacy = load | dict(v=5000, compression=30000, lc=1000)
    expected = masonry_report(before, member, [legacy])
    assert isinstance(expected, dict) and expected == masonry_report(after, member, [load]), path
    refused = masonry_report(after, member, [legacy])
    assert isinstance(refused, str) and 'unknown field `v`' in refused, refused


def examples(before: str, after: str) -> None:
    paths = sorted(Path(__file__).parents[2].glob('docs/examples/*.json'))
    migration = {'masonry.json', 'masonry-wind.json'}
    assert migration < {path.name for path in paths}
    for path in paths:
        if path.name in migration:
            masonry_example(before, after, path)
            continue
        old, new = (subprocess.run([driver], input=path.read_bytes(), capture_output=True)
                    for driver in (before, after))
        assert (old.returncode, old.stdout, old.stderr) == (new.returncode, new.stdout, new.stderr), path
    print(f'{len(paths) - len(migration)} identical examples, {len(migration)} masonry migrations checked')


def main(before: str, after: str) -> None:
    builds = [sha256(Path(driver).read_bytes()).hexdigest() for driver in (before, after)]
    print('drivers', *builds)
    assert builds[0] != builds[1], 'both drivers are the same build'
    examples(before, after)
    stats: Counter[str] = Counter()
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        for counts in pool.map(lambda case: compare((before, after), case), cases()):
            stats.update(counts)
    for name, count in sorted(stats.items()):
        print(f'{name}: {count} stations')


if __name__ == '__main__':
    main(*sys.argv[1:])
