"""Compare masonry reports without wind from two release drivers.
Usage: python tools/validation/masonry_baseline.py BEFORE AFTER

BEFORE is a release up to 0.6.3, which takes v, compression and lc and always adds a shear row.
Every other row, the utilisation and each refusal must be the same to the last digit.
"""
from collections import Counter
import json
import random
import subprocess
import sys
from typing import Any

Model = dict[str, Any]
SHEAR = 'in-plane shear'
WALLS = 1200


def known() -> list[tuple[Model, list[Model]]]:
    """The published walls and the refusals of tests/walls.rs."""
    vertical = dict(code='masonry', t=150, length=1000, hef=1725, modulus=2182, gamma_m=3, gamma_v=2.5,
                    group=1, fb=3.77, mortar=dict(k=.7, fm=2), fvk0=.1)
    load = dict(n=[38850, 43771, 48692], e=[4, 6, 5], beam=0)
    strong = vertical | dict(fb=10.2, group=2, mortar=dict(fm=5, k=.45))
    bearing = {k: v for k, v in vertical.items() if k != 'mortar'} | dict(
        fk=1.8, gamma_m=1.6, t=100, length=3000, bearing=dict(width=240, hc=3800, a1=500, lefm=1840))
    beam = load | dict(beam=32300, under=dict(n=60000, e=6))
    strip = dict(code='masonry', t=100, length=3000, hef=2600, modulus=3000, gamma_m=3, gamma_v=2.5, group=1,
                 fb=7, fk=3, fvk0=.1, bearing=dict(width=300, a1=50, hc=2600, lefm=1100.56))
    heavy = dict(n=[119000, 125000, 131000], e=[6, 6, 6], beam=35000)
    return [(vertical, [load]), (strong, [load]), (bearing, [beam]), (bearing | dict(group=2), [beam]),
            (strip, [heavy]), (strip, [heavy | dict(under=dict(n=68016.8, e=6))]),
            (vertical | dict(hef=5000), [load]), (vertical, [load | dict(beam=100)]),
            (vertical, [load | dict(e=[4, 75, 5])])]


def sample(rng: random.Random) -> tuple[Model, list[Model]]:
    t, length = rng.choice((100, 125, 150, 190, 200, 240, 300)), rng.uniform(900, 8000)
    group, fb = rng.randint(1, 4), rng.uniform(2, 15)
    fk = rng.uniform(1, 10)
    member: Model = dict(code='masonry', t=t, length=length, hef=rng.uniform(5, 28)*t,
                         modulus=rng.uniform(400, 1100)*fk, gamma_m=rng.uniform(1.5, 3), gamma_v=rng.uniform(1.5, 3), group=group, fb=fb,
                         fvk0=rng.uniform(.05, .4))
    if rng.random() < .5:
        member['fk'] = fk
    else:
        member['mortar'] = dict(k=rng.uniform(.3, .8), fm=rng.uniform(1, min(20, fb)))
    beam = rng.random() < .5
    if beam:
        width, height = rng.uniform(100, .2*length), rng.uniform(2000, 3500)
        a1 = rng.uniform(0, (length - width)/2)
        spread = width + min(height/2/3**.5, a1) + min(height/2/3**.5, length - width - a1)
        member['bearing'] = dict(width=width, a1=a1, hc=height, lefm=spread*rng.uniform(.8, 1.004))
    actions = []
    for _ in range(4):
        n = rng.uniform(.02, .6)*t*length
        action: Model = dict(n=[n, n*1.05, n*1.1], e=[rng.uniform(-.4, .4)*t for _ in range(3)], beam=0)
        if beam:
            force = rng.uniform(1e3, 1e5)
            action |= dict(beam=force, under=dict(n=force*rng.uniform(1, 3), e=rng.uniform(-.3, .3)*t))
        actions.append(action)
    return member, actions


def report(driver: str, member: Model, loads: list[Model]) -> Model | str:
    """The report with every number as its text, without the shear row, or the refusal."""
    text = json.dumps(dict(member=member, actions=[dict(masonry=a) for a in loads]))
    done = subprocess.run([driver], input=text, capture_output=True, encoding='utf8')
    if done.returncode:
        return done.stderr
    found: Model = json.loads(done.stdout, parse_float=str, parse_int=str)
    found['governing'] = found['checks'][int(found['governing'])]
    found['checks'] = [c for c in found['checks'] if c['name'] != SHEAR]
    return found


def main(before: str, after: str) -> None:
    rng = random.Random(1)
    stats: Counter[str] = Counter()
    for member, loads in [*known(), *(sample(rng) for _ in range(WALLS))]:
        shear = dict(v=0, compression=1000, lc=member['length'])
        old, new = report(before, member, [a | shear for a in loads]), report(after, member, loads)
        assert old == new, (member, loads, old, new)
        if isinstance(new, str):
            stats['walls refused with the same reason'] += 1
        else:
            stats['walls with the same report'] += 1
            stats['rows with the same digits'] += len(new['checks'])
    # The new driver has no second way to state the shear force.
    refusal = report(after, *sample(rng)[:1], [dict(n=[1]*3, e=[0]*3, beam=0, v=0)])
    assert isinstance(refusal, str) and 'unknown field `v`' in refusal, refusal
    print(json.dumps(dict(stats), indent=2))


if __name__ == '__main__':
    main(*sys.argv[1:])
