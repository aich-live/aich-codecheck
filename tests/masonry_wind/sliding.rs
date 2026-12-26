// Sliding across the wall, against forces and resistances worked out here from the input.
use super::input::*;
use aich_codecheck::Report;
use serde_json::{json, Value};

/// A 300 mm wall of 6 kN/m³ under a light roof, on a bearing base with a membrane without bond.
fn on_membrane(friction: f64) -> Value {
    let (length, n_top) = (1585., 5. * 1585.);
    let weight = 6e-6 * 300. * 2800. * length;
    let mut v = push(loaded(length, 5., 300.), 1000.);
    set(
        &mut v,
        &[
            ("member.fk", json!(2)),
            ("member.gamma_m", json!(2.5)),
            ("member.fvk0", json!(0)),
            ("member.fvk0_above", json!(0.2)),
            ("member.tested_friction", json!(friction)),
            ("member.tested_friction_above", json!(0.6)),
            ("facing.q", json!(0.00065)),
            ("facing.width", json!(1.5 * length)),
            ("facing.weight", json!(weight)),
            ("facing.base", json!("bears")),
            ("in_plane.n", json!(n_top + weight)),
            ("in_plane.n_max", json!(n_top + weight)),
            (
                "in_plane.service",
                json!({"v":1000. / 1.5,"n":n_top + weight}),
            ),
        ],
    );
    v
}

#[test]
fn membrane_taken_as_mortar() {
    let [mortar, membrane] = [0.6, 0.32].map(on_membrane);
    let [w, r] = [&mortar, &membrane].map(run);
    let slides = |r: &Report| row(r, "sliding across").utilisation;
    let failed: Vec<_> = r
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| c.name)
        .collect();
    assert!(w.pass && failed == ["sliding across"], "{failed:?}");
    near(slides(&w), 0.9028, 0.0005);
    near(slides(&r), 1.5932, 0.0005);
    let s = &row(&w, "sliding across").values;
    let n = 1585. * (5. + 6e-3 * 300. * 2.8);
    // The restraint at the base that all rows share adds to the wind at the base.
    let mb = row(&w, "facing wall").values["mb"];
    let v = 0.00065 * 1.5 * 1585. * 2800. / 2. + mb / 2800.;
    assert_eq!(s["height"], 0.);
    near(s["v"], v, 1e-6);
    near(slides(&w), v * 2.5 / (0.4 * n), 1e-9);
}

/// The use of a joint of the 1 m wall with bond on a pinned base, from its height.
fn expected(height: f64, [q, n_top, e_top]: [f64; 3]) -> f64 {
    let (x, h) = (1. - height / 2800., 2800.);
    let n = n_top + 7560. * x;
    // Wind from either side, so the roof load adds to both the moment and the shear.
    let m = q * 1e3 * x * h * (h - x * h) / 2. + n_top * e_top * (1. - x);
    let v = q * 1e3 * h * (0.5 - x).abs() + n_top * e_top / h;
    let tc = (3. * (75. - m / n)).min(150.);
    v * 2.5 / (0.2 / 1.5 * tc * 1e3 + 0.4 * n)
}

#[test]
fn every_joint_across() {
    // The joint with the least pressed thickness governs, not always the one at the end.
    for case in [
        [0.0004, 8000., 0.],
        [0.0004, 8000., 20.],
        [0.0002, 900., 0.],
    ] {
        let [q, n_top, e_top] = case;
        let mut v = blow(loaded(1000., n_top / 1000., 150.), q, "pinned");
        set(&mut v, &[("facing.e_top", json!(e_top))]);
        let r = run(&v);
        let s = row(&r, "sliding across");
        near(s.utilisation, expected(s.values["height"], case), 1e-9);
        let most = (0..=60)
            .map(|i| expected(2800. * f64::from(i) / 60., case))
            .fold(0., f64::max);
        near(s.utilisation, most, 1e-9);
    }
}

#[test]
fn membrane_at_the_base_only() {
    // With nothing stated for the joints above, the one below the roof counts no bond and fails first.
    let mut v = on_membrane(0.6);
    set(&mut v, &[("member.fvk0_above", Value::Null)]);
    let r = run(&v);
    let s = row(&r, "sliding across");
    assert!(!s.pass && s.values["height"] == 2800.);
    near(s.values["vrd"], 0.4 * 5. * 1585. / 2.5, 1e-9);
}

#[test]
fn length_that_the_plane_leaves() {
    // The force in the plane opens the joint at the base, and its bond is lost on the open part.
    let still = blow(wall(2000.), 0.0004, "pinned");
    let pushed = push(still.clone(), 8700.);
    let [a, b] = [&still, &pushed].map(run);
    let s = |r: &Report| row(r, "sliding across").clone();
    let (a, b) = (s(&a), s(&b));
    assert!(b.utilisation > a.utilisation);
    let mut unknown = pushed.clone();
    set(&mut unknown, &[("in_plane.service", Value::Null)]);
    let c = s(&run(&unknown));
    assert!(c.utilisation > b.utilisation);
    // A piece that turns over holds nothing across either.
    let over = run(&push(
        blow(loaded(2000., 2., 150.), 0.0004, "pinned"),
        8700.,
    ));
    assert_eq!(s(&over).utilisation, f64::MAX);
}

#[test]
fn stated_friction_is_reduced_once() {
    // Of the tested value 1/1.5 counts, and never more than the 0.4 of the code.
    let used = |friction: f64| {
        let r = run(&on_membrane(friction));
        [
            row(&r, "sliding across").values["friction"],
            row(&r, "in-plane shear").values["friction"],
        ]
    };
    for (stated, across, along) in [
        (0.3, 0.2, 0.3),
        (0.45, 0.3, 0.4),
        (0.6, 0.4, 0.4),
        (0.9, 0.4, 0.4),
    ] {
        let [a, b] = used(stated);
        near(a, across, 1e-12);
        near(b, along, 1e-12);
    }
}
