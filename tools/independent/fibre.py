"""Midpoint fibres for symmetric normal-strength audit sections, N and mm.
Adapted from the independent column audit's fibre.py, with fixed hand demands.
"""

from math import cos, hypot, isclose, pi, sin


def resistance(member, angle, target, count=60):
    b, h = member["b"], member["h"]
    u, v = cos(angle), sin(angle)
    span = u * b + v * h
    fc, fy = member["fck"] / 1.5, member["fyk"] / 1.15
    cells = [(b * ((i + .5) / count - .5), h * ((j + .5) / count - .5))
             for i in range(count) for j in range(count)]
    fibres = [(span / 2 - y * u - z * v, y, z) for y, z in cells]
    low, high = 0., 100 * span
    for _ in range(40):
        depth = (low + high) / 2
        extreme = .0035 if depth <= span else .002 / (1 - 3 * span / (7 * depth))

        def concrete(strain):
            if strain <= 0:
                return 0.
            if strain >= .002:
                return fc
            return fc * (1 - (1 - strain / .002) ** 2)

        n = my = mz = 0.
        for distance, y, z in fibres:
            force = concrete(extreme * (1 - distance / depth)) * b * h / count**2
            n += force
            my += force * z
            mz += force * y
        for y, z, area in member["bars"]:
            strain = extreme * (1 - (span / 2 - y * u - z * v) / depth)
            force = area * (max(-fy, min(fy, 200000 * strain)) - concrete(strain))
            n += force
            my += force * z
            mz += force * y
        if n < target:
            low = depth
        else:
            high = depth
    assert abs(n - target) < .01
    return my, mz


def ratio(member, n, my, mz):
    low, high = 0., pi / 2
    for _ in range(25):
        angle = (low + high) / 2
        y, z = resistance(member, angle, n)
        if y * mz < z * my:
            low = angle
        else:
            high = angle
    assert isclose(my / y, mz / z, rel_tol=1e-5)
    return hypot(my, mz) / hypot(y, z)


def compare_fibres(house, high, strip_ratio):
    # Governing hand trials from the audit, kN and kNm. No CLI-derived demands.
    for member, load, y, z, expected in [
        (house, 400, 12.436, 15.436, .972),
        (house, 500, 12.167, 17.167, 1.165),
        (house, 800, 6.250, 17.250, 10.650),
        (high, 2400, 41.096, 81.983, 1.063),
    ]:
        args = member, load * 1000, y * 1e6, z * 1e6
        result = ratio(*args)
        assert isclose(result, expected, abs_tol=.002)
        assert isclose(result, strip_ratio(*args), rel_tol=.002)
        print(f"{load} kN parabola–rectangle fibres {result:.5f}")
