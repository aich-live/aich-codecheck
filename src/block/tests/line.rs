// Both limits of the moments against a scan of many directions, and the steps where the stress law changes.
use super::super::line::Line;
use super::Random;
use crate::{concrete::Concrete, Action, Check, Rows};
use serde_json::json;
use std::f64::consts::TAU;

const FC: f64 = 25. / 1.5;
const FS: f64 = 500. / 1.15;

/// A beam with 0.3 to 1.5 % of steel below and none to 80 % of it above.
fn beam(r: &mut Random) -> Concrete {
    let b = r.pick(&[200., 250., 300., 400.]);
    let h = r.pick(&[300., 400., 500., 600.]);
    let (cover, area) = (r.between(30., 50.), r.between(0.003, 0.015) * b * h);
    let (x, y) = (b / 2. - cover, h / 2. - cover);
    let mut bars = vec![[-x, -y, area / 2.], [x, -y, area / 2.]];
    let top = r.pick(&[0., 0.2, 0.5, 0.8]) * area;
    if top > 0. {
        bars.extend([[-x, y, top / 2.], [x, y, top / 2.]]);
    }
    serde_json::from_value(json!({"b":b,"h":h,"d":h - cover,"fck":25,"fyk":500,"bars":bars}))
        .unwrap()
}

fn tension(c: &Concrete) -> f64 {
    -FS * c.bars.iter().map(|bar| bar[2]).sum::<f64>()
}

/// 1 kN m about an axis `direction` from that of my.
fn action(n: f64, direction: f64) -> Action {
    Action {
        n,
        my: 1e6 * libm::cos(direction),
        mz: 1e6 * libm::sin(direction),
        ..Default::default()
    }
}

fn crossings(c: &Concrete, a: &Action) -> Option<[f64; 2]> {
    let found = Line::new(c, a, FC, FS).crossings()?;
    Some(found.map(|p| p.along))
}

fn row(c: &Concrete, a: &Action) -> Check {
    let mut checks = vec![];
    let mut rows = Rows {
        station: 0,
        checks: &mut checks,
    };
    c.capacity(a, FC, FS, &mut rows).unwrap();
    checks.remove(0)
}

/// Least and largest multiple between neighbours out of `count` directions.
fn scan(line: &Line, count: usize) -> Option<[f64; 2]> {
    let points: Vec<_> = (0..count)
        .map(|i| line.at(1e-4 + TAU * i as f64 / count as f64))
        .collect();
    let mut limits: Option<[f64; 2]> = None;
    for (i, p) in points.iter().enumerate() {
        let q = points[(i + 1) % count];
        if (p.across > 0.) != (q.across > 0.) {
            let along = p.along + (q.along - p.along) * p.across / (p.across - q.across);
            let [low, high] = limits.unwrap_or([along; 2]);
            limits = Some([low.min(along), high.max(along)]);
        }
    }
    limits
}

/// Aim at a point of the curve and turn away a little, so that many lines only touch the curve.
#[test]
fn crossings_match_a_scan() {
    let mut r = Random(12);
    let (mut found, mut largest) = ([0; 2], 0_f64);
    for _ in 0..60 {
        let c = beam(&mut r);
        let n = r.between(0.01, 0.98) * tension(&c);
        let edge = Line::new(&c, &action(n, 0.), FC, FS).at(r.between(0., TAU));
        let aim = libm::atan2(edge.state.f[2], edge.state.f[1]);
        for turn in [-0.01, 1e-6, 0.01] {
            let a = action(n, aim + turn);
            let expected = scan(&Line::new(&c, &a, FC, FS), 720);
            let limits = crossings(&c, &a);
            // The search may find a chord between two directions of the scan, but never the reverse.
            assert!(
                limits.is_some() || expected.is_none(),
                "{} {} {} {expected:?}",
                a.n,
                a.my,
                a.mz
            );
            found[usize::from(limits.is_some())] += 1;
            if let (Some([near, far]), Some([low, high])) = (limits, expected) {
                let gap = (near - low).abs().max((far - high).abs()) / (high - low);
                if gap > 0.01 {
                    let fine = scan(&Line::new(&c, &a, FC, FS), 100_000);
                    println!("EXPLORE gap n {n} aim {aim} turn {turn} search {near} {far} scan {low} {high} fine {fine:?} {:?}", c.bars);
                }
                largest = largest.max(gap);
            }
        }
    }
    println!("[none, some] lines {found:?}, largest gap over the chord {largest:e}");
    assert!(found[1] > 100, "{found:?}");
    assert!(largest < 0.01);
}

/// With the moments on an axis of symmetry the first direction lies on the line itself, and rounding alone
/// puts it to one side. Both crossings must be found all the same.
#[test]
fn moments_on_an_axis_of_symmetry() {
    let mut r = Random(4);
    for _ in 0..200 {
        let c = beam(&mut r);
        for share in [0., 0.001, 0.01] {
            for my in [1e6, -1e6] {
                let limits = |mz: f64| {
                    let n = share * tension(&c);
                    let a = Action {
                        n,
                        my,
                        mz,
                        ..Default::default()
                    };
                    crossings(&c, &a).unwrap()
                };
                let [near, far] = limits(0.);
                let [next, last] = limits(1.);
                assert!((near - next).abs() + (far - last).abs() < 1e-3 * (far - near));
            }
        }
    }
}

#[test]
fn zero_lies_inside_without_axial_force() {
    let mut r = Random(3);
    let mut short = 0;
    for _ in 0..200 {
        let c = beam(&mut r);
        let direction = r.between(0., TAU);
        let [near, far] = crossings(&c, &action(0., direction)).unwrap();
        assert!(near < 0. && far > 0., "{near} {far}");
        // The short way must never contradict the search.
        let a = action(r.between(0., 1.) * tension(&c), direction);
        let holds = Line::new(&c, &a, FC, FS).holds_alone(1.);
        assert!(!holds || crossings(&c, &a).unwrap()[0] < 0.);
        short += usize::from(holds);
    }
    println!("{short} of 200 decided the short way");
}

/// The tension at which zero reaches the edge of the curve.
fn border(c: &Concrete) -> f64 {
    let inside = |n: f64| crossings(c, &action(n, 0.)).is_some_and(|[near, _]| near < 0.);
    let (mut low, mut high) = (0., tension(c));
    for _ in 0..50 {
        let middle = (low + high) / 2.;
        if inside(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    high
}

/// The near limit grows from zero, so nothing steps where the section stops holding the tension alone.
#[test]
fn no_step_at_the_border() {
    let mut r = Random(5);
    let mut largest = 0_f64;
    for _ in 0..20 {
        let c = beam(&mut r);
        let n = border(&c);
        for i in 0..36 {
            let direction = 0.01 + f64::from(i) * TAU / 36.;
            let [before, after] =
                [1. - 1e-7, 1. + 1e-7].map(|f| row(&c, &action(n * f, direction)).utilisation);
            // Only moments that the section resists by more than 1 N m.
            if before < 1e3 {
                let step = (after / before - 1.).abs();
                if step > 1e-3 {
                    for f in [1. - 1e-7, 1. + 1e-7] {
                        let a = action(n * f, direction);
                        println!("EXPLORE step n {n} direction {direction} uses {before} {after} search {:?} fine {:?} {} {:?}", crossings(&c, &a), scan(&Line::new(&c, &a, FC, FS), 100_000), row(&c, &a).clause, c.bars);
                    }
                }
                largest = largest.max(step);
            }
        }
    }
    println!("largest step {largest:e}");
    assert!(largest < 1e-3, "{largest}");
}

/// Beyond the border the line can leave the curve of the stress block and still meet the other one.
#[test]
fn step_where_the_block_ends() {
    let mut r = Random(7);
    let mut steps = vec![];
    for _ in 0..40 {
        let c = beam(&mut r);
        let n = border(&c);
        for share in [0.1, 0.3, 0.6, 0.9] {
            let n = n + share * (tension(&c) - n);
            // The far limit in use, and whether the block gives it.
            let far = |i: i32| {
                let a = action(n, f64::from(i) * TAU / 720.);
                let (state, bracketed) = c.limiting_state(&a, FC, FS, false);
                let along = (state.f[1] * a.my + state.f[2] * a.mz) / 1e12;
                if bracketed && along > 0. {
                    return Some((along, true));
                }
                let [_, far] = crossings(&c, &a)?;
                (far > 0.).then_some((far, false))
            };
            let all: Vec<_> = (0..=720).map(far).collect();
            for pair in all.windows(2) {
                if let [Some((p, true)), Some((q, false))] | [Some((q, false)), Some((p, true))] =
                    pair
                {
                    steps.push(p / q - 1.);
                }
            }
        }
    }
    steps.sort_by(f64::total_cmp);
    let share = [0., 0.01, 0.5, 0.99, 1.].map(|p| steps[((steps.len() - 1) as f64 * p) as usize]);
    println!("{} places, 0/1/50/99/100 %: {share:?}", steps.len());
    assert!(steps.len() > 100 && steps.iter().all(|s| s.abs() < 0.2));
}
