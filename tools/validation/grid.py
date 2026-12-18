"""Compare individual report quantities against the scalar reference.
Run inside the verification environment after building the binding.
"""
import json
from itertools import product
from math import isfinite, sqrt
from pathlib import Path
from typing import Any

import aich_codecheck
import reference as ref

Model = dict[str, Any]
stats: dict[str, list[float]] = {}


def member(name: str) -> Model:
    return json.loads(Path(f"docs/examples/{name}.json").read_text())["member"]


def report(m: Model, **actions: float) -> Model:
    request = json.dumps(dict(member=m, actions=[actions]))
    return {row['name']: row for row in json.loads(aich_codecheck.check(request))['checks']}


def compare(row: Model, **expected: float) -> None:
    for key, target in expected.items():
        found = row['utilisation'] if key == 'u' else row['values'][key]
        error = abs(found-target)/max(1., abs(target))
        if not isfinite(error) or error > 1e-8:
            raise ValueError((row, key, target, error))
        stats.setdefault(row['clause'], []).append(error)


def steel_grid() -> None:
    m = member('steel')
    for length, alpha, method, mode, flange in product(
            (500, 2400, 6000, 9000), (.13, .21, .34, .49, .76), 'AB',
            ('Restrained', 'General', 'Rolled'), (8, 10, 13)):
        m.update(lengths=[length]*2, alpha=[alpha]*2, method={method: dict(cmy=.9, cmz=.8, cmlt=1)})
        m['shape']['I']['flange'] = flange
        m['lateral'] = mode
        lt = 1.
        if mode != 'Restrained':
            data = dict(length=length, k=1, kw=1, it=200000, iw=1e10, load='UniformMoment')
            m['lateral'] = {mode: dict(alpha=alpha, critical=dict(Computed=data))}
            critical = ref.critical(length, 4e6, 1e10, 2e5, 1, 0)
            lam = sqrt(94e6/critical)
            lt = ref.reduction(lam, alpha, .4, .75) if mode == 'Rolled' else ref.reduction(lam, alpha)
        for ratio in (.0, .25, .8):
            n = ratio*min(940000, 210000*4e6*(3.141592653589793/length)**2)
            my, mz = ratio*94e6, ratio*18.8e6
            rows = report(m, n=n, my=my, mz=-mz, vz=ratio*1500*235/sqrt(3))
            cy, cz, y, z = ref.steel(length, alpha, n, my, mz, method, lt, mode != 'Restrained')
            compare(rows['axial'], u=n/940000, **{'class': 1 if flange == 8 else 2 if flange == 10 else 3})
            compare(rows['bending'], u=2*ratio)
            compare(rows['shear'], u=ratio)
            compare(rows['combined'], u=n/940000+2*ratio+max(0.,2*ratio-1)**2)
            compare(rows['flexural'], chi_y=cy, chi_z=cz)
            compare(rows['interaction y'], u=y)
            compare(rows['interaction z'], u=z)
            if mode != 'Restrained':
                compare(rows['lateral'], mcr=critical, chi_lt=lt)


def concrete_grid() -> None:
    for fck, area, cot in product((20, 25, 30, 35, 40, 45, 50), (175.5, 400, 900, 1200), (1, 2, 2.5)):
        m = member('concrete')
        m.update(fck=fck, bars=[[0,-200,area]], span=dict(
            length=6000, k=1, required=area, compression=0, stress=310))
        m.pop('links')
        moment, shear, minimum = ref.concrete(fck, area, 300, 450)
        rows = report(m, my=40e6, vz=80000)
        compare(rows['strain compatibility'], my=moment)
        compare(rows['shear'], vrc=shear)
        compare(rows['span depth'], limit=ref.span(fck, area/135000, 0))
        compare(rows['reinforcement'], min=max(.0013,.26*.3*fck**(2/3)/500)*135000, max=6000)
        m.update(links=dict(cot=cot, area_per_mm=.5))
        rows = report(m, vz=80000)
        vs, vmax = ref.links(fck, .5, cot, 300, 450)
        compare(rows['minimum links'], required=minimum)
        compare(rows['linked shear'], vs=vs, vmax=vmax)
    for fck in (20,30,50):
        m = member('concrete')
        m.update(fck=fck,column=dict(lengths=[9000,3000], creep=1, rm=1, dz=250))
        rows = report(m,n=1000000,my=50e6,mz=10e6)
        compare(rows['curvature y'], second=ref.curvature(fck,2000,1e6,9000,450,1))
        compare(rows['axial'], nr=148000*fck/1.5+800000)
        compare(rows['reinforcement'], min=300)


def timber_grid() -> None:
    durations = ['Permanent','Long','Medium','Short','Instant']
    grades = ['C16','C24','C30','GL24h','GL28h','GL32h']
    for grade, service, duration, length in product(grades, (1,2,3), range(5), (500,3000,12000,22000)):
        m = member('timber')
        m.update(grade=grade, duration=durations[duration], service=service, effective_lt=length,
                 deflection=dict(permanent=6, variable=10, psi2=.3, limit=20))
        glued = grade.startswith('G')
        f, kd = ref.timber(service,duration,glued)
        fm = int(grade.strip('CGLh'))
        fc = fm if glued else {16:17,24:21,30:23}[fm]
        e = [5400,7400,8000,9600,10500,11800][grades.index(grade)]
        for force in (-50000, 0, 50000):
            rows = report(m,n=force,my=12e6,mz=1e6,vz=10000)
            compare(rows['material'],kmod=f*(1.25 if glued else 1.3))
            compare(rows['final deflection'],final=16+9*kd)
            compare(rows['bending'],myrd=1.5e6*fm*f,mzrd=.5e6*fm*f)
            fv = 3.5 if glued else 3.2 if fm == 16 else 4.
            compare(rows['shear'],vrd=13400*fv*f)
            ft = .8*fm if glued else {16:10,24:14,30:18}[fm]
            u = abs(force)/30000/f/(ft if force < 0 else fc)
            compare(rows['parallel'],u=u)
            compare(rows['combined'],u=(u if force < 0 else u*u)+9.4/(fm*f))
            compare(rows['buckling'],kcy=ref.timber_column(3000,300,fc,e,glued),
                    kcz=ref.timber_column(1500,100,fc,e,glued))
            compare(rows['lateral'],kcrit=ref.timber_beam(100,300,length,fm,e))


if __name__ == '__main__':
    steel_grid()
    concrete_grid()
    timber_grid()
    for clause, errors in sorted(stats.items()):
        print(f'| {clause} | {len(errors)} | {max(errors):.3g} |')
