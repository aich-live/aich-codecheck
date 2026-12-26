// Masonry under wind: inputs that would pass wrongly, and refusals.
// Published checkpoints are in the module below.
use serde_json::{json, Value};
#[path = "masonry_wind/input.rs"]
mod input;
#[path = "masonry_wind/published.rs"]
mod published;
#[path = "masonry_wind/rules.rs"]
mod rules;
#[path = "masonry_wind/sliding.rs"]
mod sliding;
#[path = "masonry_wind/typed.rs"]
mod typed;
use input::*;

/// The input that leaves something out passes. The complete one must not.
fn caught(name: &str, wrong: &Value, right: &Value, ratios: [f64; 2]) {
    let (w, r) = (run(wrong), run(right));
    near(row(&w, name).utilisation, ratios[0], 0.0005);
    near(row(&r, name).utilisation, ratios[1], 0.0005);
    assert!(w.pass && !row(&r, name).pass && !r.pass);
}

#[test]
fn weight_left_out() {
    let p = |v| push(v, 8700.);
    let two = p(wall(2000.));
    // Half of the roof load may be absent.
    caught(
        "overturning",
        &two,
        &p(loaded(2000., 4., 150.)),
        [0.9441, 1.1720],
    );
    // A lintel brings the load 200 mm off the middle.
    let mut off = two.clone();
    set(&mut off, &[("in_plane.offset", json!(-200))]);
    caught("overturning", &two, &off, [0.9441, 1.1457]);
    // The largest force crushes the toe.
    let three = push(loaded(3000., 8., 150.), 17400.);
    let mut toe = three.clone();
    set(&mut toe, &[("in_plane.n_max", json!(246680))]);
    assert!(run(&three).pass && !row(&run(&toe), "overturning").pass);
}

#[test]
fn bond_left_out() {
    let long = push(loaded(4000., 2., 150.), 8700.);
    let mut membrane = long.clone();
    set(
        &mut membrane,
        &[("member.fvk0", json!(0)), ("member.fvk0_above", json!(0.2))],
    );
    caught("in-plane shear", &long, &membrane, [0.1765, 1.4219]);
    // An opened joint keeps no bond without the characteristic forces.
    let two = push(wall(2000.), 8700.);
    let mut unknown = two.clone();
    set(&mut unknown, &[("in_plane.service", Value::Null)]);
    caught("in-plane shear", &two, &unknown, [0.8216, 3.2344]);
    assert!(!row(&run(&unknown), "in-plane shear")
        .values
        .contains_key("strain"));
}

/// Height, stated strength and use of the joint that governs the shear.
fn joint(v: &Value) -> [f64; 3] {
    let r = run(v);
    let shear = row(&r, "in-plane shear");
    let use_ = shear.utilisation;
    [shear.values["height"], shear.values["fvk0"], use_]
}

#[test]
fn joint_below_the_roof() {
    // 8 m of wall. The joint at the base passes with 0.970, the one below the roof does not.
    let mut v = push(wall(8000.), 64000.);
    set(&mut v, &[("member.fvk0", json!(0.1))]);
    let [height, fvk0, top] = joint(&v);
    assert_eq!([height, fvk0], [2800., 0.1]);
    near(top, 64000. * 2.5 / (0.1 * 1.2e6 + 0.4 * 64000.), 1e-12);
    assert!((1.05..1.15).contains(&top) && !run(&v).pass);
    // The value holds for a membrane at the base. The joints above it are stronger.
    set(&mut v, &[("member.fvk0_above", json!(0.2))]);
    let [height, fvk0, base] = joint(&v);
    assert_eq!([height, fvk0], [0., 0.1]);
    near(base, 0.9697, 0.0005);
    assert!(run(&v).pass);
    // A weaker joint above the base governs again.
    let weaker = [
        ("member.fvk0", json!(0.2)),
        ("member.fvk0_above", json!(0.1)),
    ];
    set(&mut v, &weaker);
    assert_eq!(joint(&v), [2800., 0.1, top]);
    // Where the joint opens, the first one above the base has the shortest pressed length.
    set(&mut v, &[("in_plane.v", json!(90000))]);
    let [height, fvk0, first] = joint(&v);
    assert_eq!([height, fvk0], [0., 0.1]);
    set(&mut v, &[("member.fvk0_above", Value::Null)]);
    set(&mut v, &[("member.fvk0", json!(0.1))]);
    assert_eq!(joint(&v), [0., 0.1, first]);
}

#[test]
fn slippery_membrane() {
    // Nothing but friction holds the joint at the base, at most 0.4 of the force in the plane.
    let mut v = push(loaded(4000., 2., 150.), 8700.);
    let strength = [("member.fvk0", json!(0)), ("member.fvk0_above", json!(0.2))];
    set(&mut v, &strength);
    let friction = |v: &Value| row(&run(v), "in-plane shear").values["friction"];
    let [height, _, code] = joint(&v);
    assert_eq!([height, friction(&v)], [0., 0.4]);
    set(&mut v, &[("member.tested_friction", json!(0.32))]);
    let [height, _, tested] = joint(&v);
    assert_eq!([height, friction(&v)], [0., 0.32]);
    near(tested, code * 1.25, 1e-12);
    // It holds for the joints above as well until theirs is stated.
    let top = |f: f64| 8700. * 2.5 / (f * 8000.);
    set(&mut v, &[("member.fvk0_above", json!(0))]);
    near(joint(&v)[2], top(0.32), 1e-12);
    set(&mut v, &[("member.tested_friction_above", json!(0.6))]);
    near(joint(&v)[2], top(0.4), 1e-12);
    assert_eq!([joint(&v)[0], friction(&v)], [2800., 0.4]);
}

#[test]
fn joint_without_weight() {
    // Nothing from the roof: the top joint holds by its bond alone, and not at all once a moment opens it.
    let mut v = push(loaded(4000., 0., 150.), 5000.);
    let [height, _, use_] = joint(&v);
    assert_eq!(height, 2800.);
    near(use_, 5000. * 2.5 / (0.2 * 6e5), 1e-12);
    set(&mut v, &[("in_plane.m", json!(1e6))]);
    assert_eq!(joint(&v)[1..], [0.2, f64::MAX]);
}

#[test]
fn joint_between_roof_and_base() {
    // Without the characteristic forces the bond ends where the joint opens, 28 % down the wall.
    let mut v = push(wall(2000.), 8700.);
    set(&mut v, &[("in_plane.service", Value::Null)]);
    let below = 16000. / (8700. * 2800. * 3. / 1000. - 15120.);
    let [height, _, use_] = joint(&v);
    near(height, 2800. * (1. - below), 1e-6);
    near(
        use_,
        8700. * 2.5 * 1.2 / (0.4 * (16000. + 15120. * below)),
        1e-6,
    );
}

#[test]
fn facing_wall_left_out() {
    let q = 0.00075;
    let bears = blow(wall(1000.), q, "bears");
    let pinned = blow(wall(1000.), q, "pinned");
    caught("facing wall", &bears, &pinned, [0.8350, 1.3963]);
    // The resultant is inside the wall, but the wall buckles.
    let r = run(&pinned);
    let f = &row(&r, "facing wall").values;
    assert!(f["e"] + f["ei"] < 75.);
    // 12.5 mm of plaster on each face is not masonry.
    let core = |t| blow(loaded(1000., 14., t), 0.00085, "bears");
    caught("facing wall", &core(150.), &core(125.), [0.6707, 1.0566]);
    // A 1 m pier takes the roof load and the wind of 1.5 m openings on both sides.
    let pier = blow(loaded(1000., 20., 150.), q, "bears");
    let mut openings = pier.clone();
    set(&mut openings, &[("facing.width", json!(2500))]);
    caught("facing wall", &pier, &openings, [0.4812, 1.4033]);
    let mut edge = bears.clone();
    set(&mut edge, &[("facing.e_top", json!(50))]);
    caught("facing wall", &bears, &edge, [0.8350, 1.4145]);
}

#[test]
fn every_section_counts() {
    // At mid-height alone this wall would pass with 0.905: the factor carries the force at 107.14 mm.
    let (n, m) = (2000. + 18e-6 * 240e3 * 1400., 0.75 * 2800. * 2800. / 8.);
    let u = (2800. / 240. * 0.001_f64.sqrt() - 0.063) / (0.73 - 1.17 * 107.14 / 240.);
    let carried = (1. - 2. * 107.14 / 240.) * (-u * u / 2.).exp() * 240e3 * 2.5 / 2.7;
    near(carried, n, 1.);
    near(m / n / (107.14 - 2800. / 450.), 0.905, 0.0005);
    let r = run(&blow(loaded(1000., 2., 240.), 0.00075, "pinned"));
    let f = row(&r, "facing wall");
    near(f.utilisation, 1.0612, 0.0005);
    assert!(f.values["height"] > 1900.);
    // The wind across the wall presses its toe on a narrower strip.
    let along = push(blow(wall(3000.), 0., "bears"), 19140.);
    let both = blow(along.clone(), 0.00075, "bears");
    caught("overturning", &along, &both, [0.9268, 1.0680]);
}

#[test]
fn turned_over_is_a_failed_row() {
    let r = run(&push(loaded(2000., 2., 150.), 8700.));
    let turning = row(&r, "overturning");
    assert!(!turning.pass && turning.utilisation < 2. && turning.values["e"] > 1000.);
    let shear = row(&r, "in-plane shear");
    assert!(shear.utilisation == f64::MAX && shear.values["lc"] == 0.);
    let heavy = run(&loaded(1000., 150., 150.));
    assert_eq!(row(&heavy, "facing wall").utilisation, f64::MAX);
}

#[test]
fn directions_do_not_matter() {
    let mut v = push(blow(wall(3000.), 0.0005, "bears"), 8700.);
    let eccentric = [
        ("facing.e_top", json!(10)),
        ("in_plane.m", json!(1e6)),
        ("in_plane.offset", json!(50)),
    ];
    set(&mut v, &eccentric);
    let first = run(&v);
    let signs = [
        ("facing.q", json!(-0.0005)),
        ("facing.e_top", json!(-10)),
        ("in_plane.v", json!(-8700)),
        ("in_plane.m", json!(-1e6)),
        ("in_plane.offset", json!(-50)),
    ];
    for change in signs {
        set(&mut v, &[change]);
        for (a, b) in first.checks.iter().zip(&run(&v).checks) {
            assert_eq!(a.utilisation, b.utilisation);
        }
    }
}

#[test]
fn refusals() {
    let cases = [
        ("member.fxk1", json!(0.25), "carry no tension"),
        ("member.fvk0_above", json!(-0.1), "invalid fvk0"),
        ("member.tested_friction", json!(-0.1), "friction"),
        ("member.tested_friction", Value::Null, "tested value"),
        ("member.tested_friction_above", json!(40), "friction"),
        ("member.creep", json!(-1), "creep"),
        ("member.creep", Value::Null, "h/t above 12"),
        ("facing.top", json!("free"), "nothing holds the top"),
        ("facing.top", json!("open"), "unknown variant"),
        ("facing.n_top", json!(-3000), "tension"),
        ("facing.width", json!(900), "wind width"),
        ("facing.h", json!(4100), "slenderness"),
        ("facing.weight", json!(7.56), "n_top plus weight"),
        ("facing.n_top", json!(8200), "n_top plus weight"),
        ("in_plane.n", json!(0), "no permanent force"),
        ("in_plane.n_max", json!(1000), "n_max"),
    ];
    for (path, value, reason) in cases {
        let mut v = wall(1000.);
        set(&mut v, &[(path, value)]);
        refused(&v, reason);
    }
    let mut v = push(wall(1000.), 1000.);
    set(&mut v, &[("in_plane.arm", json!(0))]);
    refused(&v, "height above the base");
    let mut v = push(wall(1000.), 1000.);
    v["actions"][0]["masonry"]["wind"]["in_plane"]["service"]["v"] = json!(0);
    refused(&v, "characteristic shear");
    for (group, key) in [
        ("in_plane", "offset"),
        ("facing", "base"),
        ("facing", "e_top"),
    ] {
        let mut v = wall(1000.);
        let fields = &mut v["actions"][0]["masonry"]["wind"][group];
        fields.as_object_mut().unwrap().remove(key);
        refused(&v, &format!("missing field `{key}`"));
    }
    let mut old = wall(1000.);
    old["actions"][0]["masonry"]["lc"] = json!(1000);
    refused(&old, "unknown field `lc`");
}
