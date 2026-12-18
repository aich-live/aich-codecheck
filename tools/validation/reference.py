"""Independent first-generation resistance calculations.
Units are mm, MPa and N. Partial factors use recommended values.
"""
from math import sqrt, pi


def reduction(lam: float, alpha: float, start: float = .2, beta: float = 1.) -> float:
    # EN 1993-1-1 (6.49), (6.56), (6.57)
    q = beta * lam**2
    p = 1 + alpha * (lam - start) + q
    return min(1., 1 / lam**2, 2 / (p + sqrt(p*p - 4*q)))


def steel(length: float, alpha: float, n: float, my: float, mz: float,
          method: str, lt: float, susceptible: bool) -> tuple[float, float, float, float]:
    # (6.46), (6.61-62), elastic properties, Cmy=.9, Cmz=.8, CmLT=1
    squash = 4000 * 235
    ly, lz = (length / pi * sqrt(squash / (210000 * i)) for i in (4e7, 4e6))
    cy, cz = reduction(ly, alpha), reduction(lz, alpha)
    y, z = n / (cy*squash), n / (cz*squash)
    u, v = my / (400000*235*lt), mz / (80000*235)
    if method == 'A':
        ey, ez = n*ly**2/squash, n*lz**2/squash
        moments = .9*u/(1-ey) + .8*v/(1-ez)
        return cy, cz, y + moments*(1-ey)/(1-cy*ey), z + moments*(1-ez)/(1-cz*ez)
    yy = .9 * (1 + .6*min(ly, 1)*y)
    zz = .8 * (1 + .6*min(lz, 1)*z)
    zy = 1 - min(lz, 1)*z/15 if susceptible else .8*yy
    return cy, cz, y + yy*u + zz*v, z + zy*u + zz*v


def critical(length: float, iz: float, iw: float, it: float, c1: float, offset: float) -> float:
    scale = 210000*iz*(pi/length)**2
    return c1*scale*(sqrt(iw/iz + 81000*it/scale + offset**2) - offset)


def plate(width: float, thickness: float, fy: float, outstand: bool) -> float:
    # EN 1993-1-5 (4.2-4.3), uniform compression
    lam = width/thickness / (28.4*sqrt(235*(.43 if outstand else 4)/fy))
    if lam <= (.748 if outstand else .673):
        return width
    return width*(lam - (.188 if outstand else .22))/lam**2


def plastic(n: float, y: float, z: float, a: float) -> float:
    # EN 1993-1-1 (6.36-38), (6.41), normalized I section forces
    ry = min(1., (1-n)/(1-a/2))
    rz = 1 - (max(n-a, 0)/(1-a))**2
    return (y/ry)**2 + (z/rz)**max(1., 5*n)


def concrete(fck: float, area: float, b: float, d: float) -> tuple[float, float, float]:
    # EN 1992-1-1 3.1.7, 6.1, singly reinforced, check yield
    fyd = 500/1.15
    depth = area*fyd/(b*fck/1.5)
    assert 700*(.8*d/depth-1) >= fyd
    k = min(2., 1+sqrt(200/d))
    rho = min(.02, area/b/d)
    stress = max(.035*sqrt(k**3*fck), .12*k*(100*rho*fck)**(1/3))
    return area*fyd*(d-depth/2), stress*b*d, .08*b*sqrt(fck)/500


def links(fck: float, area: float, cot: float, b: float, d: float) -> tuple[float, float]:
    # (6.8-9)
    return (.9*d*area*500*cot/1.15, .36*b*d*fck*(1-fck/250)*cot/(1+cot**2))


def curvature(fck: float, area: float, force: float, length: float, d: float, creep: float) -> float:
    # (5.33-38), 300 x 500
    base = 150000*fck/1.5
    nu = 1 + area*500/1.15/base
    kr = min(1., (nu-force/base)/(nu-.4))
    phi = max(0., .35+fck/200-length*sqrt(12)/500/150)
    return force*length**2/10*kr*(1+phi*creep)*500/1.15/200000/(.45*d)


def span(fck: float, rho: float, compression: float) -> float:
    # (7.16), K=1, stress=310
    r = sqrt(fck)/1000
    if rho <= r:
        return 11 + sqrt(fck)*(1.5*r/rho + 3.2*(r/rho-1)**1.5)
    return 11 + sqrt(fck)*(1.5*r/(rho-compression) + sqrt(compression/r)/12)


def timber_column(length: float, depth: float, fc: float, e: float, glued: bool) -> float:
    # EN 1995-1-1 (6.21-29)
    lam = length/depth*sqrt(12*fc/e)/pi
    if lam <= .3:
        return 1.
    k = (1 + (.1 if glued else .2)*(lam-.3) + lam**2)/2
    return 1/(k+sqrt(k*k-lam*lam))


def timber_beam(b: float, h: float, length: float, fm: float, e: float) -> float:
    # (6.30-34)
    lam = sqrt(fm*h*length/(.78*e*b*b))
    if lam <= .75:
        return 1.
    return 1.56-.75*lam if lam <= 1.4 else lam**-2


def timber(service: int, duration: int, glued: bool) -> tuple[float, float]:
    modification = (.6, .7, .8, .9, 1.1)[duration]
    if service == 3:
        modification = (.5, .55, .65, .7, .9)[duration]
    return modification/(1.25 if glued else 1.3), (.6, .8, 2.)[service-1]
