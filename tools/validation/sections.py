"""Additional section checks for the grid.
Use forward equilibrium to test the inverse biaxial solver.
"""
from math import cos, sin, sqrt

import reference as ref
from checks import compare, member, report


def inclined() -> None:
    for areas in [(500,500,500,500),(520,680,370,490)]:
        block(areas)


def block(areas: tuple[int,int,int,int]) -> None:
    # Integrate the cut rectangle by subtracting translated right triangles.
    for angle in (.2, .55, .85, 1.25):
        x, y = sin(angle), cos(angle)
        for depth in (105., 185., 265.):
            n = my = mz = 0.
            for dx, dy, sign in [(0,0,1),(300,0,-1),(0,500,-1),(300,500,1)]:
                t = max(.8*depth-x*dx-y*dy, 0.)
                force = sign*10*t*t/(x*y)
                n += force
                my += force*(250-dy-t/(3*y))
                mz += force*(150-dx-t/(3*x))
            m = member('concrete')
            bars = [(u,v,s) for (u,v),s in zip([(-100,-200),(100,-200),(-100,200),(100,200)],areas)]
            m.update(bars=bars)
            for u, v, area in bars:
                distance = x*(150-u)+y*(250-v)
                stress = max(-500/1.15,min(500/1.15,700*(1-distance/depth)))
                force = area*(stress-20*(distance <= .8*depth))
                n += force
                my += v*force
                mz += u*force
            rows = report(m,n=n,my=.7*my,mz=.7*mz)
            compare(rows['strain compatibility'],depth=depth,angle=angle,u=.7)


def plates() -> None:
    for shape in ('I','Rhs'):
        for web in (50,75,100):
            m = member('steel')
            i = shape == 'I'
            tf, tw = 10, 5
            h = web*tw+2*tf
            b = 405 if i else 510
            inside = b-tw if i else b-2*tw
            flat = inside/2 if i else inside
            area = b*h-inside*web*tw
            iy = (b*h**3-inside*(web*tw)**3)/12
            iz = (
                2*tf*b**3 + web*tw*(tw**3 if i else b**3-inside**3))/12
            m.update(plates=dict(tf=tf,tw=tw),shape={shape:dict(flange=flat/tf,web=web)},
                     area=area,iy=iy,iz=iz,wy=2*iy/h,wz=2*iz/b)
            rows = report(m,n=20000,my=5e6,mz=1e6)
            df = flat-ref.plate(flat,tf,235,i)
            dw = web*tw-ref.plate(web*tw,tw,235,False)
            effective = area-(4 if i else 2)*tf*df-(1 if i else 2)*tw*dw
            compare(rows['axial'],nr=235*effective)
            flange_width = b-(2 if i else 1)*df
            inertia = (flange_width*(h**3-(h-2*tf)**3)+(1 if i else 2)*tw*((web*tw)**3-dw**3))/12
            flange_cube = (b-2*df)**3 if i else b**3-df**3
            web_cube = tw**3 if i else b**3-inside**3
            minor = (2*tf*flange_cube+(web*tw-dw)*web_cube)/12
            compare(rows['bending'],myrd=470*inertia/h,mzrd=470*minor/b)


def plastic() -> None:
    m = member('steel')
    m.update(plastic=dict(wy=460000,wz=110000,a=.4))
    for ratio in (0,.2,.4,.65,.95):
        for moment in (.1,.4,.8):
            rows = report(m,n=ratio*940000,my=moment*460000*235,mz=moment*110000*235)
            compare(rows['combined'],u=ref.plastic(ratio,moment,moment,.4))
    for shape in (dict(Rhs=dict(flange=25,web=33)), dict(Chs=dict(dt=35))):
        m = member('steel')
        m.update(shape=shape,wt=250000)
        for torque in (-3e7,1e7,2e7):
            rows = report(m,t=torque,vz=25000)
            compare(rows['torsion'],u=abs(torque)*sqrt(3)/250000/235)


def hollow() -> None:
    m = member('steel')
    for n in (.1,.45,.8,.95):
        m.update(shape=dict(Rhs=dict(flange=25,web=33)),plastic=dict(wy=450000,wz=95000,a=.4,af=.3))
        rows = report(m,n=n*940000,my=450000*235*.3,mz=95000*235*.2)
        power = 6 if 1-1.13*n*n <= 1.66/6 else 1.66/(1-1.13*n*n)
        y = .3*max(1,.8/(1-n))
        z = .2*max(1,.85/(1-n))
        compare(rows['combined'],u=y**power+z**power)
    m.update(shape=dict(Chs=dict(dt=35)),plastic=dict(wy=450000,wz=450000))
    rows = report(m,my=450000*235*.3,mz=450000*235*.4)
    compare(rows['combined'],u=.5)


def extra() -> None:
    for length in (1500,4000,8000):
        for name,c1,c2 in [('Distributed',1.127,.454),('Midpoint',1.348,.63)]:
            for height in (-100,0,100):
                m = member('steel')
                data = dict(length=length,k=1,kw=1,it=200000,iw=1e10,load={name:height})
                m.update(lateral=dict(General=dict(alpha=.34,critical=dict(Computed=data))))
                rows = report(m,my=40e6)
                compare(rows['lateral'],mcr=ref.critical(length,4e6,1e10,200000,c1,c2*height))
    for area in (2400,3200,4000):
        m = member('steel')
        m.update(net=[area,360])
        rows = report(m,n=-350000)
        compare(rows['axial'],nr=min(940000,.72*area*360))
    for fck in (20,25,30,35,40,45,50):
        for ratio in (.0013,.01999,.02,.02001,.04):
            m = member('concrete')
            m.pop('links')
            m.update(fck=fck,bars=[[0,-200,135000*ratio]],span=dict(
                length=6000,k=1,required=135000*ratio,compression=100,stress=310))
            rows = report(m,vz=100000)
            compare(rows['shear'],rho=min(.02,ratio))
            compare(rows['span depth'],limit=ref.span(fck,ratio,100/135000))
