"""Published component results. Source keys and rounding are in docs/validation.md.
Each fixture supplies the properties used by the cited calculation.
"""
from checks import member, report


def match(case: str, actual: float, published: float, tolerance: float) -> None:
    print(f'{case} {actual:.7g} {published} +/- {tolerance}')
    if not abs(actual-published) <= tolerance:
        raise ValueError(case)


def steel() -> None:
    m = member('steel')
    m.update(shape=dict(I=dict(flange=6,web=25)))
    for i, (fy, av, expected) in enumerate([
            (275,5723.6,909), (275,4093.57,650), (265,3049.6,467), (275,5485,870.9)]):
        m.update(fy=fy,avz=av)
        value = report(m,vz=1000)['shear']['values']['vz']/1000
        match(f'S{i+1}',value,expected,.05 if i==3 else .5)
    for i, (fy, wy, expected) in enumerate([
            (275,2360,649), (275,1470,404), (275,1830,503), (265,1220,323), (275,497,136.7)]):
        m.update(fy=fy,plastic=dict(wy=wy*1000,wz=231000,a=.4))
        values = report(m,my=1e6)['bending']['values']
        match(f'S{i+5}',values['myrd']/1e6,expected,.05 if i==4 else .5)
    m.pop('plastic')
    m.update(shape=dict(I=dict(flange=62.5/12.7,web=219/7.2)))
    match('S10',report(m,my=1e6)['axial']['values']['class'],1,0)
    # The source rounds epsilon to .92 and obtains class 2. Keep full precision.
    match('S11-full-precision',report(m,n=1000)['axial']['values']['class'],1,0)
    for i,(area,fy,expected) in enumerate([(6630,355,2353.65),(4710,275,1295.25)]):
        m.update(area=area,fy=fy)
        match(f'S{i+12}',report(m,n=1000)['axial']['values']['nr']/1000,expected,.005)


def concrete() -> None:
    # Allow one final digit of truncation in k and in the published resistance.
    for i,(b,d,fck,rho,expected,tol) in enumerate([
            (150,211,30,.0107,23.815,.014), (230,399,25,.00438,41.767,.026),
            (1000,119,25,.003798,60.476,.001), (150,209,30,.0072,20.639,.106),
            (400,543,35,.02,172.511,.109), (300,693,25,.0165,132,1.37),
            (1000,169,30,.0044556,.569,.001)]):
        m = member('concrete')
        m.pop('links')
        m.update(b=b,h=d+40,d=d,fck=fck,bars=[[0,(40-d)/2,b*d*rho]])
        value = report(m,vz=1000)['shear']['values']['vrc']
        match(f'C{i+1}',value/(b*d if i==6 else 1000),expected,tol)
    m = member('concrete')
    m.update(b=250,h=400,d=350,bars=[[0,-150,1257]])
    match('C8',report(m,vz=1)['minimum links']['values']['required']*1000,219.09,.005)
    for i,(fs,expected) in enumerate([(391,1.263),(435,1.135)]):
        m.update(b=200,h=800,d=750,fyk=fs*1.15,links=dict(cot=1.8,area_per_mm=1))
        vs = report(m,vz=600000)['linked shear']['values']['vs']
        match(f'C{i+9}',600000/vs,expected,.001)


def timber() -> None:
    for i,(b,h,duration,my,n,expected) in enumerate([
            (100,150,'Medium',3.98,0,.72), (100,150,'Short',3.98,0,.64),
            (80,240,'Permanent',3.66,0,.43), (80,240,'Medium',10,0,.88),
            (80,240,'Instant',7.75,0,.50), (120,240,'Medium',11.88,0,.70),
            (160,280,'Medium',28.06,0,.91), (100,160,'Medium',3.27,23.2,.53),
            (100,160,'Medium',.53,-101.47,.82)]):
        m = member('timber')
        m.update(b=b,h=h,duration=duration)
        rows = report(m,my=my*1e6,n=n*1000)
        if i == 1:
            match('T2',rows['bending']['values']['myrd']/1e6,6.23,.005)
            continue
        value = rows['combined']['utilisation']
        if i == 8:
            # Check the current grade directly, then restore the published axial term.
            stress = abs(n)*1000*1.3/(b*h*.8)
            bending = 6*my*1e6*1.3/(b*h*h*24*.8)
            match('T9-2016',value,stress/14.5+bending,1e-8)
            value += stress*(1/14-1/14.5)
        match(f'T{i+1}',value,expected,.005)
    for i,(g,q,expected,tol) in enumerate([(5.5,9.63,21.8,.05),(3.246,2.519,8.963,.005)]):
        m = member('timber')
        m.update(service=2,deflection=dict(permanent=g,variable=q,psi2=.3,limit=30))
        match(f'T{i+10}',report(m)['final deflection']['values']['final'],expected,tol)


if __name__ == '__main__':
    steel()
    concrete()
    timber()
