"""Require byte-identical reports from two release drivers.
Usage: python tools/validation/identical.py BEFORE AFTER

Columns and walls come from the grids of baseline.py, with their action signs. Beams have bars on one face, on
both, or at random places, in bending with tension, without axial force and with compression. Some loads come
close to the tension resistance of the bars, where the neutral axis is at the edge of the section.
"""
from collections import Counter
from collections.abc import Iterator
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from itertools import islice, product
import os
from pathlib import Path
from random import Random
import subprocess
import sys
from typing import Any

from baseline import Model, columns, report, walls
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


def compare(drivers: tuple[str, str], case: Case) -> Counter[str]:
    """A member with a refused station is compared station by station, so that no other one is skipped."""
    name, member, actions = case
    old, new = (report(driver, member, actions) for driver in drivers)
    assert old == new, (member, actions)
    if old.startswith('refused') and len(actions) > 1:
        return sum((compare(drivers, (name, member, [action])) for action in actions), Counter())
    return Counter({f'{name}, {"refused" if old.startswith("refused") else "checked"}': len(actions)})


def main(before: str, after: str) -> None:
    builds = [sha256(Path(driver).read_bytes()).hexdigest() for driver in (before, after)]
    print('drivers', *builds)
    assert builds[0] != builds[1], 'both drivers are the same build'
    examples = sorted(Path(__file__).parents[2].glob('docs/examples/*.json'))
    for path in examples:
        old, new = (subprocess.run([driver], input=path.read_bytes(), capture_output=True)
                    for driver in (before, after))
        assert (old.returncode, old.stdout, old.stderr) == (new.returncode, new.stdout, new.stderr), path
    stats: Counter[str] = Counter()
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        for counts in pool.map(lambda case: compare((before, after), case), cases()):
            stats.update(counts)
    print(f'{len(examples)} example files, same output')
    for name, count in sorted(stats.items()):
        print(f'{name}: {count} stations byte-identical')


if __name__ == '__main__':
    main(*sys.argv[1:])
