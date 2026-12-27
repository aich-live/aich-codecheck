// One assertion for each rule that no published example reaches.
use super::input::*;
use serde_json::{json, Value};

fn value(v: &Value, name: &str, key: &str) -> f64 {
    row(&run(v), name).values[key]
}

#[test]
fn larger_height_counts() {
    let lambda = |hef: f64| {
        let mut v = wall(1000.);
        set(&mut v, &[("member.hef", json!(hef))]);
        value(&v, "facing wall", "lambda")
    };
    let of = |h: f64| h / 150. * 0.001_f64.sqrt();
    near(lambda(2000.), of(2800.), 1e-12);
    near(lambda(3500.), of(3500.), 1e-12);
}

#[test]
fn forces_below_the_roof_and_above_it() {
    // The bond ends where the joint opens. A force in the middle of the height may stand for wind all over
    // it, so its moment grows evenly from the roof.
    let opens = |arm: f64, force: f64| {
        let mut v = push(wall(2000.), force);
        set(
            &mut v,
            &[
                ("in_plane.arm", json!(arm)),
                ("in_plane.service", Value::Null),
            ],
        );
        value(&v, "in-plane shear", "height")
    };
    near(opens(1400., 17400.), opens(2800., 8700.), 1e-6);
    // With twice the height as arm half of the moment enters at the roof, where the load is least.
    let mut v = push(loaded(3000., 3., 150.), 4000.);
    set(&mut v, &[("in_plane.arm", json!(5600))]);
    let r = run(&v);
    let turning = row(&r, "overturning");
    assert_eq!(turning.values["height"], 2800.);
    near(turning.values["m"], 4000. * 2800., 1e-6);
}

#[test]
fn largest_force_presses_and_bends_the_facing_wall() {
    let mut v = blow(wall(1000.), 0.0003, "pinned");
    set(&mut v, &[("facing.e_top", json!(40))]);
    let least = row(&run(&v), "facing wall").utilisation;
    set(&mut v, &[("in_plane.n_max", json!(15560 + 60000))]);
    let r = run(&v);
    let f = row(&r, "facing wall");
    let x = 1. - f.values["height"] / 2800.;
    assert!(f.utilisation > least);
    near(f.values["n"], 68000. + 7560. * x, 1e-6);
    let m = (68000. * 40. + 0.3 * 2800. * 2800. / 2. * x) * (1. - x);
    near(f.values["m"], m, 1e-6 * m);
    // Shear counts the least force.
    set(&mut v, &[("in_plane.v", json!(1000))]);
    set(&mut v, &[("in_plane.service", json!({"v":700,"n":15560}))]);
    assert_eq!(value(&v, "in-plane shear", "n"), 8000.);
}

#[test]
fn strain_limit() {
    // 2 N/(lc t E) (L/lc - 1) at the base of a 2 m piece, just below 10⁻⁴ and just above it.
    let strain = |v: f64| {
        let lc = 3. * (1000. - v * 2800. / 31120.);
        2. * 31120. / (lc * 150. * 2500.) * (2000. / lc - 1.)
    };
    let shear = |service: f64| {
        let mut v = push(wall(2000.), 9000.);
        set(
            &mut v,
            &[("in_plane.service", json!({"v":service,"n":31120}))],
        );
        row(&run(&v), "in-plane shear").values.clone()
    };
    assert!((0.94e-4..1e-4).contains(&strain(6700.)) && (1e-4..1.03e-4).contains(&strain(6800.)));
    let held = shear(6700.);
    assert_eq!([held["height"], held["bond"]], [0., 0.2]);
    near(held["strain"], strain(6700.), 1e-12);
    assert_eq!(shear(6800.)["bond"], 0.);
}

#[test]
fn service_force_at_the_height_of_the_joint() {
    // The joint below the roof carries 8 of the 15.56 kN/m.
    let mut v = push(wall(3000.), 2000.);
    set(&mut v, &[("in_plane.m", json!(15e6))]);
    let s = row(&run(&v), "in-plane shear").values.clone();
    assert_eq!(s["height"], 2800.);
    let lc = 3. * (1500. - 15e6 / 24000.);
    let strain = 2. * 24000. / (lc * 150. * 2500.) * (3000. / lc - 1.);
    near(s["strain"], strain, 1e-12);
    // A moment without shear raises the point without a moment and with it the factor.
    near(s["c"], 1.5, 1e-12);
}

#[test]
fn initial_eccentricity_at_the_base() {
    // Equation (6.5) adds h/450 to the eccentricity of the restraint.
    let r = run(&push(blow(wall(3000.), 0.00075, "bears"), 19140.));
    let s = &row(&r, "overturning").values;
    assert_eq!(s["height"], 0.);
    let e = s["mb"] / s["n"] + 2800. / 450.;
    near(s["phi"], 1. - 2. * e / 150., 1e-12);
}

#[test]
fn crushing_limits_the_restraint() {
    // At 63 % of the strength the resultant with h/450 can move by t/2 (1 - 0.63) only, less than t/3.
    let v = blow(loaded(1000., 80., 150.), 0.004, "bears");
    let (n, squash) = (87560., 150e3 * 2.5 / 2.7);
    let most = n * (75. * (1. - n / squash) - 2800. / 450.);
    let mb = value(&v, "facing wall", "mb");
    let steps = mb / most * 4.;
    near(steps, steps.round(), 1e-9);
    assert!(most < n * 50. && steps.round() >= 1.);
}

#[test]
fn section_near_the_roof() {
    // With hardly any load from the roof the resultant is farthest out above the first of 60 sections.
    let mut v = blow(loaded(1000., 0.001, 300.), 0.0001, "pinned");
    set(
        &mut v,
        &[("member.fk", json!(10)), ("member.modulus", json!(10000))],
    );
    let r = run(&v);
    let f = row(&r, "facing wall");
    let x = 1. - f.values["height"] / 2800.;
    assert!(x > 0.001 && x < 1. / 60., "{x}");
    let e = |x: f64| 392e3 * x * (1. - x) / (1. + 15120. * x);
    near(f.values["e"], e(x), 1e-6);
    assert!((1..1000).all(|i| e(f64::from(i) / 1000.) <= e(x)));
}

#[test]
fn creep_takes_room() {
    let mut v = blow(wall(1000.), 0.0005, "pinned");
    near(row(&run(&v), "facing wall").utilisation, 0.9309, 0.0005);
    set(&mut v, &[("member.creep", json!(1.5))]);
    let r = run(&v);
    let f = row(&r, "facing wall");
    let k = 0.002 * 1.5 * 2800. / 150.;
    let em = f.values["e"] + f.values["ei"];
    near(f.values["ek"], k * (150. * em).sqrt(), 1e-9);
    // At the limit load, bow and creep together reach the limit.
    let most = f.values["e"] / f.utilisation + f.values["ei"];
    near(most + k * (150. * most).sqrt(), f.values["limit"], 1e-6);
    near(f.utilisation, 1.0377, 0.0005);
}
