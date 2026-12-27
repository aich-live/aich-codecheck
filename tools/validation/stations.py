"""Time concrete stations through the Python binding of two releases.
Usage: python tools/validation/stations.py BEFORE AFTER [ROUNDS], each a directory with the installed package.

Every call holds one station, as a frame check makes it. Both releases run in turn, in one process and in
eight. The binding holds the global interpreter lock during a call, so eight threads would run one after
another. A fixed calculation before and after each turn shows the state of the machine: a turn is void when
the two differ by more than 10 %, or when one takes over 20 % longer than the shortest of all turns, as on a
machine that another program slows down all the time. Both releases must return the same bytes for every station.
"""
from collections.abc import Callable, Iterator, Sequence
from hashlib import sha256
from itertools import cycle, islice, product
import json
from math import pi, sin, sqrt
import os
from statistics import median
import subprocess
import sys
from time import perf_counter
from typing import Any

Request = dict[str, Any]
SIDES = ((200, 200), (200, 400), (250, 250), (300, 300), (250, 500), (400, 400))
JOBS = (1, 8)


def bars(b: float, h: float, faces: tuple[int, ...]) -> tuple[float, float, list[list[float]]]:
    """One percent of steel with 25 mm of cover, on one face or on both."""
    area = .01*b*h/(2*len(faces))
    inset = max(.1*h, 25 + sqrt(area/pi))
    x, y = b/2 - inset, h/2 - inset
    return h - inset, b - inset, [[i*x, j*y, area] for i, j in product((-1, 1), faces)]


def request(b: float, h: float, faces: tuple[int, ...], length: float | None, load: dict[str, float]) -> Request:
    d, dz, steel = bars(b, h, faces)
    member: Request = dict(code='concrete', b=b, h=h, d=d, fck=25, fyk=500, bars=steel,
                           links=dict(area_per_mm=.0008*b, cot=2.5))
    if length is not None:
        member['column'] = dict(lengths=[length]*2, creep=2.14, rm=1, dz=dz)
    return dict(member=member, actions=[load], annex=dict(alpha_cc=.85))


def columns(length: float) -> Iterator[Request]:
    for i, (b, h) in enumerate(cycle(SIDES)):
        n = b*h*(3 + 2*sin(i))
        yield request(b, h, (-1, 1), length, dict(n=n, my=n*h*.06*(1 + sin(2*i)), mz=n*b*.05*sin(3*i), vz=9e3))


def beams(axial: float, side: float) -> Iterator[Request]:
    """Sagging and hogging. Bars lie on the tension face."""
    for i, (b, h) in enumerate(cycle(SIDES)):
        m = 2*b*h*h*sin(i + 1)
        yield request(b, h, (-1 if m >= 0 else 1,), None,
                      dict(n=axial*b*h*(1 + sin(2*i)/2), my=m, mz=2*side*b*b*h*sin(3*i), vz=2e4))


def walls() -> Iterator[Request]:
    for i, (t, l0) in enumerate(cycle(((150, 2600), (200, 2800), (200, 4000), (240, 5200)))):
        design = dict(fck=30, fyk=500, d=t - 40, vertical=5*t, horizontal=2.5*t, creep=1.5, rm=.5)
        yield dict(member=dict(code='wall', t=t, l0=l0, design=dict(reinforced=design)),
                   actions=[dict(wall=dict(n=t*(3000 + 1500*sin(i)), e=t*.1*(1 + sin(2*i))))])


# Each group with its stations in the mix, in typical shares of small house frames under gravity and wind: two
# fifths columns, most of them slender, and three fifths beams, nearly all with moments about both axes. The
# other groups are rare there and keep a few stations.
GROUPS: dict[str, tuple[Iterator[Request], int]] = {
    'slender columns': (columns(4800), 1400),
    'stocky columns': (columns(1200), 200),
    'beams in bending': (beams(0, 0), 40),
    'beams with compression': (beams(.3, 0), 40),
    'beams with compression, both axes': (beams(.3, .05), 1160),
    'beams with tension, both axes': (beams(-.2, .05), 1160),
    'walls': (walls(), 40),
}


def fixed() -> float:
    start = perf_counter()
    total = 0.
    for i in range(5_000_000):
        total += sin(i)
    assert total
    return perf_counter() - start


def work(check: Callable[[str], str]) -> tuple[dict[str, float], str]:
    """Seconds of each group, with writing the request and reading the report as a caller does, and a digest
    of all reports."""
    times = {}
    digest = sha256()
    for name, (source, count) in GROUPS.items():
        requests = list(islice(source, count))
        texts = []
        start = perf_counter()
        for item in requests:
            texts.append(check(json.dumps(item, allow_nan=False)))
            json.loads(texts[-1])
        times[name] = perf_counter() - start
        digest.update('\n'.join(texts).encode())
    return times, digest.hexdigest()


def worker() -> None:
    import aich_codecheck  # type: ignore[import-untyped]
    sys.stdin.readline()
    before = fixed()
    times, digest = work(aich_codecheck.check)
    print(json.dumps(dict(before=before, times=times, after=fixed(), digest=digest)))


Turn = tuple[dict[str, float], float, float]


def turn(site: str, jobs: int, digests: set[str]) -> Turn:
    """Mean seconds of the processes in one turn, and of the fixed calculation before and after it."""
    command = [sys.executable, __file__, 'worker']
    env = {**os.environ, 'PYTHONPATH': site}
    processes = [subprocess.Popen(command, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
                 for _ in range(jobs)]
    for process in processes:
        assert process.stdin
        process.stdin.write('\n')
        process.stdin.flush()
    results = [json.loads(process.communicate()[0]) for process in processes]
    digests.update(r['digest'] for r in results)
    assert len(digests) == 1, 'the reports differ'
    before, after = (sum(r[key] for r in results)/jobs for key in ('before', 'after'))
    print(f'  fixed calculation {before:.4f} s before, {after:.4f} s after', flush=True)
    return {name: sum(r['times'][name] for r in results)/jobs for name in GROUPS}, before, after


def valid(turns: list[list[Turn]]) -> list[list[dict[str, float]]]:
    """Times of the turns on an even and undisturbed machine, for each release."""
    best = min(min(before, after) for side in turns for _, before, after in side)
    return [[times for times, *fixed in side if max(fixed) <= 1.1*min(fixed) and max(fixed) <= 1.2*best]
            for side in turns]


def collect(sites: Sequence[str], jobs: int, rounds: int) -> list[list[dict[str, float]]]:
    """Turns of the releases one after another until each has enough valid ones, at most five times as many."""
    digests: set[str] = set()
    turns: list[list[Turn]] = [[turn(site, jobs, digests)] for site in sites]
    while min(map(len, valid(turns))) < rounds and len(turns[0]) < 5*rounds:
        for site, side in zip(sites, turns, strict=True):
            side.append(turn(site, jobs, digests))
    kept = valid(turns)
    print(f'{jobs} process(es): {[len(side) for side in kept]} valid turns of {len(turns[0])} each, same reports')
    return kept


def measure(sites: tuple[str, str], jobs: int, rounds: int) -> None:
    kept = collect(sites, jobs, rounds)
    if not all(kept):
        return
    total = [median(sum(t.values()) for t in side) for side in kept]
    for name, (_, count) in GROUPS.items():
        old, new = (median(t[name] for t in side)/count for side in kept)
        print(f'{name:36} {old*1e6:9.1f} {new*1e6:9.1f} us per station, {old/new:5.2f} times')
    spread = [max(v)/min(v) - 1 for v in ([sum(t.values()) for t in side] for side in kept)]
    print(f'{"whole mix":36} {total[0]:9.3f} {total[1]:9.3f} s, {total[0]/total[1]:5.2f} times, '
          f'spread {spread[0]:.1%} and {spread[1]:.1%}')


def main(before: str, after: str, rounds: str = '7') -> None:
    for jobs in JOBS:
        measure((before, after), jobs, int(rounds))


if __name__ == '__main__':
    worker() if sys.argv[1:] == ['worker'] else main(*sys.argv[1:])
