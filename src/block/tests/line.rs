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

/// Largest distance between the two pairs of limits as a share of the chord.
fn gap([near, far]: [f64; 2], [low, high]: [f64; 2]) -> f64 {
    (near - low).abs().max((far - high).abs()) / (high - low)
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
            let expected = |count: usize| scan(&Line::new(&c, &a, FC, FS), count);
            let limits = crossings(&c, &a);
            found[usize::from(limits.is_some())] += 1;
            // Two directions of a coarse scan can miss a short chord or cut its ends off.
            let Some(limits) = limits else {
                assert!(expected(20_000).is_none(), "{n} {aim} {turn}");
                continue;
            };
            let fits = |count: usize| expected(count).map(|e| gap(limits, e));
            let coarse = fits(360).filter(|&g| g < 1e-3);
            largest = largest.max(coarse.or_else(|| fits(20_000)).unwrap());
        }
    }
    println!("[none, some] lines {found:?}, largest gap over the chord {largest:e}");
    assert!(found[0] > 0 && found[1] > 100);
    assert!(largest < 2e-3);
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
    for _ in 0..200 {
        let [near, far] = crossings(&beam(&mut r), &action(0., r.between(0., TAU))).unwrap();
        assert!(near < 0. && far > 0., "{near} {far}");
    }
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

/// The short way must never contradict the search, and it must decide most stations. Close to the far limit it
/// may not, because a use near 1 leaves no room between the limits.
#[test]
fn short_way_agrees_with_the_search() {
    let mut r = Random(6);
    let (mut decided, mut total) = (0, 0);
    for _ in 0..60 {
        let c = beam(&mut r);
        let n = border(&c);
        for share in [0.1, 0.5, 0.9, 0.99, 1., 1.01, 1.1, 1.5, 3.] {
            let direction = r.between(0., TAU);
            let Some([near, far]) = crossings(&c, &action(share * n, direction)) else {
                continue;
            };
            if far <= 0. {
                continue;
            }
            for factor in [0.01, 0.1, 0.5, 0.9, 1.5] {
                // Moments of `factor` times the far limit.
                let mut a = action(share * n, direction);
                [a.my, a.mz] = [a.my, a.mz].map(|m| m * factor * far);
                let governs = Line::new(&c, &a, FC, FS).far_governs(1. / factor);
                assert!(
                    !governs || near / (factor * far) < factor,
                    "{share} {factor}"
                );
                decided += usize::from(governs);
                total += 1;
            }
        }
    }
    println!("{decided} of {total} decided the short way");
    assert!(decided > total / 2);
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
            // Only moments that the section resists by more than 1 N m. A line about the vertical axis runs
            // along the edge of the curve, and its ends move far with a small change of the tension.
            if before < 1e3 && libm::cos(direction).abs() > 0.05 {
                largest = largest.max((after / before - 1.).abs());
            }
        }
    }
    println!("largest step {largest:e}");
    assert!(largest < 1e-3, "{largest}");
}

/// The far limit at 1 kN m in a direction, and whether the block gives it.
fn far(c: &Concrete, n: f64, direction: f64) -> Option<(f64, bool)> {
    let a = action(n, direction);
    let (state, bracketed) = c.limiting_state(&a, FC, FS, false);
    let along = (state.f[1] * a.my + state.f[2] * a.mz) / 1e12;
    if bracketed && along > 0. {
        return Some((along, true));
    }
    let [_, along] = crossings(c, &a)?;
    (along > 0.).then_some((along, false))
}

/// Beyond the border the line can leave the curve of the stress block and still meet the other one.
#[test]
fn step_where_the_block_ends() {
    let mut r = Random(7);
    let mut steps = vec![];
    for _ in 0..25 {
        let c = beam(&mut r);
        let n = border(&c);
        for share in [0.1, 0.3, 0.6, 0.9] {
            let n = n + share * (tension(&c) - n);
            let block = |angle: f64| far(&c, n, angle).is_some_and(|(_, block)| block);
            for i in 0..48 {
                let [mut p, mut q] = [i, i + 1].map(|i| 0.01 + f64::from(i) * TAU / 48.);
                if block(p) == block(q) {
                    continue;
                }
                for _ in 0..24 {
                    let middle = (p + q) / 2.;
                    if block(middle) == block(p) {
                        p = middle;
                    } else {
                        q = middle;
                    }
                }
                let ends = if block(p) { [p, q] } else { [q, p] };
                if let [Some((with, _)), Some((without, _))] = ends.map(|d| far(&c, n, d)) {
                    steps.push(with / without - 1.);
                }
            }
        }
    }
    steps.sort_by(f64::total_cmp);
    let share = [0., 0.01, 0.5, 0.99, 1.].map(|p| steps[((steps.len() - 1) as f64 * p) as usize]);
    println!(
        "change of the use at {} places, 0/1/50/99/100 %: {share:?}",
        steps.len()
    );
    assert!(steps.len() > 100 && steps.iter().all(|s| s.abs() < 0.25));
}
