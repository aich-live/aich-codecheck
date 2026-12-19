"""Normal-strength parabola–rectangle check for symmetric biaxial sections.
Integrate strips parallel to the neutral axis, in mm, N and MPa.
"""

from math import cos, pi, sin, sqrt

from fibre import compare_fibres
from ref_concrete import EC2, ECU3, ES, check_concrete


def forces(member, angle, depth):
    b, h = member["b"], member["h"]
    u, v = sin(angle), cos(angle)
    span = b * u + h * v
    gradient = min(ECU3 / depth, EC2 / max(depth - (1 - EC2 / ECU3) * span, 1e-12))
    fcd, fyd = member["fck"] / 1.5, member["fyk"] / 1.15

    def concrete(distance):
        ratio = min(1., max(0., gradient * (depth - distance) / EC2))
        return fcd * ratio * (2 - ratio)

    # A strip changes slope at each projected corner and each material transition.
    cuts = sorted({0., b * u, h * v, span, min(span, depth), depth - EC2 / gradient})
    n = my = mz = 0.
    for start, end in zip(cuts, cuts[1:]):
        half = (end - start) / 2
        # Three-point Gauss integrates the quartic first moments exactly.
        for point, weight in [(-sqrt(.6), 5/9), (0., 8/9), (sqrt(.6), 5/9)]:
            distance = start + half * (1 + point)
            left = max(0., (distance - h * v) / u)
            right = min(b, distance / u)
            y = (left + right) / 2
            z = (distance - u * y) / v
            force = concrete(distance) * half * weight * (right - left) / v
            n += force
            my += force * (h / 2 - z)
            mz += force * (b / 2 - y)
    for y, z, area in member["bars"]:
        distance = span / 2 - y * u - z * v
        steel = min(fyd, max(-fyd, ES * gradient * (depth - distance)))
        force = area * (steel - concrete(distance))
        n += force
        my += force * z
        mz += force * y
    return n, my, mz


def utilisation(member, n, my, mz):
    """Positive biaxial demand on doubly symmetric reinforcement."""
    assert min(my, mz) > 0
    low, high = 0., pi / 2
    for _ in range(42):
        angle = (low + high) / 2
        left, right = 0., 100 * (member["b"] + member["h"])
        for _ in range(55):
            depth = (left + right) / 2
            axial, y, z = forces(member, angle, depth)
            if axial < n:
                left = depth
            else:
                right = depth
        if z * my < y * mz:
            low = angle
        else:
            high = angle
    assert abs(axial - n) < 1e-5 and abs(my / y - mz / z) < 1e-7
    return my / y


def compare_columns(cases):
    """Keep the original reference demand fixed while varying the stress law."""
    area = 36 * pi
    house = dict(code="concrete", b=200, h=200, d=165, fck=24, fyk=500,
                 bars=[[y, z, area] for y in (-65, 65) for z in (-65, 65)],
                 column=dict(lengths=[2700, 2700], creep=1, rm=1, dz=165))
    samples = {case["id"]: case["payload"] for case in cases
               if case["id"] in ("conc_col_high_n", "conc_col_slender_bi_q1", "conc_col_slender_bi_q3")}
    assert len(samples) == 3
    compare_fibres(house, samples["conc_col_high_n"]["member"], utilisation)
    samples["house"] = dict(member=house, actions=[dict(n=500000, my=5000000)])
    for name, payload in samples.items():
        rows = check_concrete(payload)["checks"]
        my, mz = [row["values"]["total"] for row in rows if row["name"].startswith("curvature")]
        ratio = utilisation(payload["member"], payload["actions"][0]["n"], my, mz)
        print(f"{name} parabola–rectangle at reference demand {ratio:.6f}")
        if name in ("conc_col_high_n", "house"):
            assert ratio > 1
