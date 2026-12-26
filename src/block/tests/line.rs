// Both limits of the moments against a scan of many directions, and the step where the law changes.
use super::super::line::Line;
use super::Random;
use crate::{concrete::Concrete, Action, Rows};
use serde_json::json;

const FC: f64 = 25. / 1.5;
const FS: f64 = 500. / 1.15;

/// A beam with 0.3 to 1.5 % of steel below and none, some or as much above.
fn beam(r: &mut Random) -> Concrete {
    let (b, h) = (
        r.pick(&[200., 250., 300., 400.]),
        r.pick(&[300., 400., 500., 600.]),
    );
    let (cover, area) = (r.between(30., 50.), r.between(0.003, 0.015) * b * h);
    let (x, y) = (b / 2. - cover, h / 2. - cover);
    let top = r.pick(&[0., 0., 0.2, 0.5, 0.8]) * area;
    let mut bars = vec![[-x, -y, area / 2.], [x, -y, area / 2.]];
    if top > 0. {
        bars.extend([[-x, y, top / 2.], [x, y, top / 2.]]);
    }
    serde_json::from_value(json!({"b":b,"h":h,"d":h - cover,"fck":25,"fyk":500,"bars":bars}))
        .unwrap()
}

fn steel(c: &Concrete) -> f64 {
    c.bars.iter().map(|bar| bar[2]).sum()
}

fn action(n: f64, moment: f64, direction: f64) -> Action {
    Action {
        n,
        my: moment * libm::cos(direction),
        mz: moment * libm::sin(direction),
        ..Default::default()
    }
}

/// Least and largest multiple from `count` directions, with the reach of the curve on both sides of the line.
fn scan(line: &Line, count: usize) -> (Option<[f64; 2]>, [f64; 2]) {
    let points: Vec<_> = (0..count)
        .map(|i| line.at(1e-4 + std::f64::consts::TAU * i as f64 / count as f64))
        .collect();
    let mut limits: Option<[f64; 2]> = None;
    let mut reach = [f64::MAX, f64::MIN];
    for (i, p) in points.iter().enumerate() {
        let q = points[(i + 1) % count];
        reach = [reach[0].min(p.across), reach[1].max(p.across)];
        if (p.across > 0.) != (q.across > 0.) {
            let along = p.along + (q.along - p.along) * p.across / (p.across - q.across);
            let [low, high] = limits.unwrap_or([along; 2]);
            limits = Some([low.min(along), high.max(along)]);
        }
    }
    (limits, reach)
}

fn utilisation(c: &Concrete, a: &Action) -> f64 {
    let mut checks = vec![];
    let mut rows = Rows {
        station: 0,
        checks: &mut checks,
    };
    c.capacity(a, FC, FS, &mut rows).unwrap();
    checks[0].utilisation
}

fn percentiles(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
    println!(
        "EXPLORE {name}: {} cases, 0/1/10/50/90/99/100 % {:?}",
        v.len(),
        [0., 0.01, 0.1, 0.5, 0.9, 0.99, 1.].map(|p| (at(p) * 1e4).round() / 1e4)
    );
}

#[test]
fn explore() {
    let mut r = Random(12);
    let count: usize = std::env::var("COUNT").map_or(40, |v| v.parse().unwrap());
    // Search against scan, with lines aimed close to the border of the curve.
    let (mut missed, mut extra, mut total, mut gaps) = (0, 0, 0, vec![]);
    for _ in 0..count {
        let c = beam(&mut r);
        let tension = steel(&c) * FS;
        let squash = (c.b * c.h - steel(&c)) * FC + steel(&c) * 400.;
        let n = r.pick(&[-0.02, -0.1, -0.5, -0.95, 0.1, 0.5, 0.9, 0.99]);
        let n = n * r.between(0.8, 1.) * if n < 0. { tension } else { squash };
        let probe = action(n, 1e6, r.between(-3., 3.));
        let line = Line::new(&c, &probe, FC, FS);
        // Aim at a point of the curve and turn a little to either side.
        let p = line.at(r.between(0., 6.28)).state;
        let aim = libm::atan2(p.f[2], p.f[1]);
        for turn in [1e-3] {
            for sign in [-1., 1.] {
                let a = action(n, 1e6, aim + sign * turn);
                let line = Line::new(&c, &a, FC, FS);
                let (expected, reach) = scan(&line, 2000);
                total += 1;
                match (line.crossings(), expected) {
                    (None, Some(e)) => {
                        missed += 1;
                        println!(
                            "EXPLORE missed {n} {aim} {turn} {e:?} {reach:?} {:?}",
                            c.bars
                        );
                    }
                    (Some(_), None) => extra += 1,
                    (Some([near, far]), Some(e)) => {
                        let size = e[1] - e[0];
                        gaps.push((near.along - e[0]).abs().max((far.along - e[1]).abs()) / size);
                    }
                    (None, None) => {}
                }
            }
        }
    }
    println!("EXPLORE {total} lines, {missed} missed, {extra} found by the search alone");
    percentiles("gap over the length inside", gaps);
    border(&mut r, count);
}

fn border(r: &mut Random, count: usize) {
    let mut steps: Vec<Vec<f64>> = vec![vec![]; 8];
    let mut zero = vec![vec![]; 2];
    let (mut exact, mut flips) = (vec![vec![]; 2], vec![]);
    for _ in 0..count {
        let c = beam(r);
        let tension = -steel(&c) * FS;
        let squash = (c.b * c.h - steel(&c)) * FC + steel(&c) * 400.;
        for (side, end) in [tension, squash].into_iter().enumerate() {
            let outside = |n: f64| {
                let a = action(n, 1e6, 0.);
                let limits = Line::new(&c, &a, FC, FS).crossings();
                limits.is_none_or(|[near, far]| near.along > 0. || far.along < 0.)
            };
            let (mut low, mut high) = (0., end * (1. - 1e-6));
            if !outside(high) {
                continue;
            }
            for _ in 0..50 {
                let middle = (low + high) / 2.;
                if outside(middle) {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            let [low, high] = [low * (1. - 1e-7), high * (1. + 1e-7)];
            let all: Vec<[f64; 3]> = (0..72)
                .map(|i| {
                    let direction = 0.0123 + f64::from(i) * std::f64::consts::TAU / 72.;
                    let [inside, beyond] =
                        [low, high].map(|n| 1. / utilisation(&c, &action(n, 1e6, direction)));
                    [direction, inside, beyond]
                })
                .collect();
            for direction in [0., std::f64::consts::PI] {
                let [inside, beyond] =
                    [low, high].map(|n| 1. / utilisation(&c, &action(n, 1e6, direction)));
                if inside.max(beyond) > 1e-3 {
                    exact[side].push(inside / beyond - 1.);
                }
            }
            // The other choice keeps the block for the far limit as long as it has one.
            if side == 0 {
                for share in [0.1, 0.3, 0.6, 0.9] {
                    let n = high + share * (end - high);
                    let far = |direction: f64| {
                        let a = action(n, 1e6, direction);
                        let (state, bracketed) = c.limiting_state(&a, FC, FS, false);
                        let along = state.f[1] * a.my + state.f[2] * a.mz;
                        (bracketed && along > 0.).then(|| state.moment() / 1e6)
                    };
                    let mut before = far(0.);
                    for i in 1..=720 {
                        let direction = f64::from(i) * std::f64::consts::TAU / 720.;
                        let now = far(direction);
                        if before.is_some() != now.is_some() {
                            let a = action(n, 1e6, direction);
                            if let Some([_, p]) = Line::new(&c, &a, FC, FS).crossings() {
                                if p.along > 0. {
                                    flips.push(before.or(now).unwrap() / p.along - 1.);
                                }
                            }
                        }
                        before = now;
                    }
                }
            }
            let size = all.iter().map(|v| v[1].max(v[2])).fold(0., f64::max);
            for [direction, inside, beyond] in all {
                if inside.max(beyond) > 0.05 * size {
                    let from_axis = direction.sin().abs().asin().to_degrees();
                    let class = [5., 30., 60., 90.1].iter().position(|&d| from_axis < d);
                    let step = inside / beyond.max(1e-9) - 1.;
                    steps[4 * side + class.unwrap()].push(step);
                    if !(-0.05..0.05).contains(&step) {
                        println!(
                            "EXPLORE step n {low} of {end}, {from_axis} from my, {} resists {inside} {beyond} of {size}",
                            direction.cos().signum()
                        );
                    }
                }
            }
        }
        for i in 0..72 {
            let direction = 0.0123 + f64::from(i) * std::f64::consts::TAU / 72.;
            let a = action(-1e-3, 1e6, direction);
            let inside = utilisation(&c, &a);
            let [_, far] = Line::new(&c, &a, FC, FS).crossings().unwrap();
            zero[usize::from(direction.cos() < 0.)].push(1. / far.along / inside - 1.);
        }
    }
    percentiles("block lost inside the zone", flips);
    for (name, v) in ["my alone, tension", "my alone, compression"]
        .into_iter()
        .zip(exact)
    {
        percentiles(name, v);
    }
    for (k, v) in steps.into_iter().enumerate() {
        let from = ["below 5", "5 to 30", "30 to 60", "60 to 90"][k % 4];
        let side = ["tension", "compression"][k / 4];
        percentiles(&format!("border in {side}, {from} degrees from my"), v);
    }
    for (name, v) in ["no axial force, sagging", "no axial force, hogging"]
        .into_iter()
        .zip(zero)
    {
        percentiles(name, v);
    }
}
