// Published numerical checkpoints and deterministic property sweeps.
// Source links, rounding and scope are in docs/plates.md.
use aich_codecheck::{check, Check, Report};
use serde_json::{json, Value};

fn slab() -> Value {
    serde_json::from_str(include_str!("../docs/examples/slab.json")).unwrap()
}

fn pad() -> Value {
    serde_json::from_str(include_str!("../docs/examples/pad.json")).unwrap()
}

fn run(v: &Value) -> Report {
    check(&serde_json::from_value(v.clone()).unwrap()).unwrap()
}

fn row<'a>(r: &'a Report, name: &str) -> &'a Check {
    r.checks.iter().find(|c| c.name == name).unwrap()
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() < tolerance,
        "{actual} vs {expected}"
    );
}

#[test]
fn structville_edge_b1() {
    let mut v = slab();
    v["annex"] = json!({"vrd_max_factor":0.5});
    let r = run(&v);
    let face = &row(&r, "column face").values;
    near(face["u0"], 869., 0.01);
    near(face["ved"], 3.025, 0.002);
    near(face["vrd_max"], 5.28, 0.001);
    let basic = row(&r, "basic punching");
    near(basic.values["u"], 2468., 1.);
    near(basic.values["ved"], 1.065, 0.002);
    near(basic.values["vrd_c"], 0.613, 0.002);
    assert!(!basic.pass);
}

#[test]
fn structville_square_footing() {
    let r = run(&pad());
    near(row(&r, "bearing").values["qeff"], 0.2748, 1e-6);
    near(row(&r, "flexure").values["med"], 173.89e6, 10000.);
    let shear = &row(&r, "one-way shear").values;
    near(shear["v"], 162400., 100.);
    near(shear["ved"], 0.304, 0.001);
    // Structville quotes the steel-dependent term. EN 6.2.2 vmin governs.
    near(shear["vrd_steel"], 0.33, 0.002);
    near(shear["vrd_c"], 0.392, 0.001);
    let basic = row(&r, "basic punching");
    near(basic.values["u"], 7710., 1.);
    near(basic.values["net"], 422000., 1000.);
    near(basic.values["ved"], 0.102, 0.001);
    let inner = row(&r, "inner punching");
    assert!(inner.values["a"] < 1068. && inner.utilisation > basic.utilisation);
}

#[test]
fn structville_biaxial_da1_combination_one() {
    let mut v = pad();
    v["member"]["size"] = json!([1500, 1500]);
    v["member"]["section"]["h"] = json!(500);
    for axis in ["x", "y"] {
        v["member"][axis]["d"] = json!(430);
    }
    let a = &mut v["actions"][0]["pad"];
    a["n"] = json!(1.35 * (650000. + 2.25 * 28300.) + 1.5 * 135000.);
    a["my"] = json!(1.35 * 25e6 + 1.5 * 13e6);
    a["mx"] = json!(1.35 * 21e6 + 1.5 * 11e6);
    a.as_object_mut().unwrap().remove("beta");
    a["stability"] = a.clone();
    let r = run(&v);
    let bearing = &row(&r, "bearing").values;
    near(bearing["area"], 2.005e6, 1000.);
    near(bearing["qeff"], 0.5816, 0.0002);
    near(bearing["ey"], 38., 0.5);
    near(row(&r, "overturning").values["ex"], 46., 0.5);
}

#[test]
fn horizontal_actions_and_contact_loss() {
    let mut v = pad();
    let a = &mut v["actions"][0]["pad"];
    a["n"] = json!(1000000);
    a["hx"] = json!(350000);
    a["hy"] = json!(500000);
    a["z"] = json!(1000);
    a["stability"] = json!({"n":500000,"hx":150000,"hy":200000,"mx":0,"my":0,"z":1000});
    let r = run(&v);
    near(row(&r, "sliding").utilisation, 1.25, 1e-9);
    near(row(&r, "overturning").utilisation, 0.32, 1e-9);
    assert!(!row(&r, "full contact").pass);
    assert!(r.checks.iter().all(|c| c.name != "flexure"));
}

#[test]
fn wood_armer_both_signs() {
    for twist in [-20e6, 20e6] {
        let mut v = slab();
        let a = &mut v["actions"][0]["slab"];
        a["mx"] = json!(10e6);
        a["my"] = json!(-30e6);
        a["mxy"] = json!(twist);
        let moments: Vec<_> = run(&v)
            .checks
            .iter()
            .filter(|c| c.name == "flexure")
            .map(|c| c.values["med"])
            .collect();
        assert_eq!(moments, [30e6, 10e6, 0., 50e6]);
    }
}

#[test]
fn increasing_steel_preserves_resistance() {
    let mut v = slab();
    let mut prev = [0.; 3];
    for area in (300..10000).step_by(97) {
        for axis in ["x", "y"] {
            v["member"][axis]["bottom"] = json!(area);
            v["member"][axis]["top"] = json!(area);
        }
        let r = run(&v);
        let next = [
            row(&r, "flexure").values["mrd"],
            row(&r, "one-way shear").values["vrd_c"],
            row(&r, "basic punching").values["vrd_c"],
        ];
        assert!(next.iter().zip(prev).all(|(n, p)| *n >= p));
        prev = next;
    }
}

#[test]
fn thicker_compliantly_reinforced_strips_keep_passing() {
    let mut v = json!({
        "member":{"code":"slab","section":{"fck":30,"fyk":500},
            "x":{"bottom":900,"span":{"length":4500,"k":1,"required":750,"compression":0,"stress":310}}},
        "actions":[{"slab":{"mx":50e6,"vx":80000}}]
    });
    let mut passed = false;
    for h in 120..500 {
        v["member"]["section"]["h"] = json!(h);
        v["member"]["x"]["d"] = json!(h - 30);
        let r = run(&v);
        assert!(!passed || r.pass);
        passed = r.pass;
    }
    assert!(passed);
}

#[test]
fn rejects_missing_actions_and_unmodelled_columns() {
    let mut v = slab();
    v["actions"][0]["slab"]["beta"] = Value::Null;
    assert!(aich_codecheck::json(&v.to_string()).is_err());
    let mut v = pad();
    v["member"]["size"] = json!([200, 1500]);
    assert!(aich_codecheck::json(&v.to_string()).is_err());
    let mut v = slab();
    v["actions"][0]["n"] = json!(100);
    assert!(aich_codecheck::json(&v.to_string()).is_err());
}

#[test]
fn span_and_steel_limits() {
    let mut v = json!({
        "member":{"code":"slab","section":{"h":250,"fck":25,"fyk":500},
            "x":{"d":200,"bottom":1000,
                "span":{"length":3700,"k":1,"required":1000,"compression":0,"stress":310}}},
        "actions":[{"slab":{"mx":0,"vx":0}}]
    });
    let r = run(&v);
    near(row(&r, "span depth").values["limit"], 18.5, 1e-9);
    assert!(r.pass);
    for steel in [200, 10001] {
        v["member"]["x"]["bottom"] = json!(steel);
        assert!(!row(&run(&v), "reinforcement").pass);
    }
}

#[test]
fn interior_column_and_envelope() {
    let mut v = slab();
    v["member"]["edge"] = json!(false);
    let mut second = v["actions"][0].clone();
    second["slab"]["punching"] = json!(800000);
    v["actions"].as_array_mut().unwrap().push(second);
    let r = run(&v);
    near(row(&r, "column face").values["u0"], 1360., 1e-9);
    let u1 = 1360. + 4. * std::f64::consts::PI * 213.;
    near(row(&r, "basic punching").values["u"], u1, 1e-9);
    assert_eq!(r.checks[r.governing].station, 1);
    assert!(!r.pass);
}

#[path = "plates/regressions.rs"]
mod regressions;
