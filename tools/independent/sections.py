"""Fixed-force section and face checks against fibres and perimeter quadrature.
Run after cargo build --release. Published examples are in docs/validation.md.
"""
import json
from math import cos, pi
from pathlib import Path

from cli_runner import run_cli
from fibre import resistance


def values(member, action, name):
    code, report, error = run_cli(dict(member=member, actions=[action]))
    assert not code, error
    return next(row["values"] for row in report["checks"] if row["name"] == name)


def section(b, h, cover, area, fc):
    bars = [[i*(b/2-cover), j*(h/2-cover), area] for i in (-1, 1) for j in (-1, 1)]
    return dict(code="concrete", b=b, h=h, d=h-cover, bars=bars, fck=fc, fyk=500)


def bending(m, load, moment):
    n = load*1000
    ref = resistance(m, pi/2, n, count=120)[0]
    actual = values(m, dict(n=n, my=moment*1e6), "strain compatibility")["my"]
    print(m["b"], load, f'CLI {moment*1e6/actual:.6f} fibres {moment*1e6/ref:.6f}')
    return abs(actual/ref-1) < .001


def face(side, d, force, moment, beta=None):
    m = json.loads(Path("docs/examples/pad.json").read_text())["member"]
    m.update(column=[side]*2, size=[1500]*2, section=dict(h=d+70, fck=25, fyk=500))
    for axis in ("x", "y"):
        m[axis]["d"] = d
    load = dict(n=force, my=moment, mx=0, hx=0, hy=0, z=0)
    return values(m, dict(pad=dict(load, stability=load, beta=beta)), "column face")


def checkpoints():
    # JRC B2, two reinforcement layers with four H20 per face.
    m = section(500, 500, 46, 200*pi, 30)
    capacity = values(m, dict(n=4384000, my=214.82e6), "strain compatibility")["my"]
    print("B2 MRd", capacity/1e6)
    assert capacity >= 214.82e6
    assert bending(m, 4384, 214.82)
    row = face(500, 164, 705000, 0, 1.15)
    assert abs(row["ved"]-2.47) < .005 and abs(row["vrd_max"]-3.6) < 1e-9


def transfer():
    # Integrate |x| over one quadrant of the rounded perimeter.
    a = 560
    step = pi/20000
    arc = sum((150+a*cos((i+.5)*step))*a*step for i in range(10000))
    w = 4*(150**2/2+arc+150*(150+a))
    u = 1200+2*pi*a
    expected = 1+.6*50*u/w
    actual = face(300, 280, 400000, 20e6)["beta"]
    print("face", actual, expected)
    return abs(actual-expected) < 1e-9


if __name__ == "__main__":
    results = [bending(section(200, 200, 35, 36*pi, 24), n, 10) for n in range(300, 801, 100)]
    results.append(bending(section(300, 400, 50, 490.87, 30), 2700, 15))
    results.append(bending(section(250, 250, 35, 36*pi, 24), 900, 10))
    results.append(transfer())
    checkpoints()
    assert all(results)
