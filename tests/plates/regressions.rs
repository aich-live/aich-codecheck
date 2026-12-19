// Compact pad geometry, load combinations and national annex limits.
// Reuse the published input fixtures and report helpers.
use super::*;

fn house(h: i32) -> Value {
    let mut v = pad();
    v["member"]["size"] = json!([1500, 1500]);
    v["member"]["column"] = json!([300, 300]);
    v["member"]["section"]["h"] = json!(h);
    v["member"]["x"]["d"] = json!(h - 65);
    v["member"]["y"]["d"] = json!(h - 75);
    v["actions"][0]["pad"] = json!({"n":400000,"beta":1,"mx":0,"my":0,"hx":0,"hy":0,"z":0});
    v
}

#[test]
fn thickening_retains_checks() {
    for h in [350, 370, 371, 450, 640] {
        let r = run(&house(h));
        assert!(r.pass);
        assert!(row(&r, "inner punching").values["a"] <= 600.);
        assert_eq!(
            r.checks.iter().any(|c| c.name == "basic punching"),
            h <= 370
        );
    }
}

#[test]
fn no_overhang_retains_other_checks() {
    let mut v = house(450);
    v["member"]["column"] = json!([1500, 1500]);
    let r = run(&v);
    for name in [
        "bearing",
        "one-way shear",
        "flexure",
        "punching not applicable",
    ] {
        assert!(row(&r, name).pass);
    }
}

#[test]
fn eccentric_transfer() {
    let mut v = house(350);
    v["member"]["section"]["fck"] = json!(25);
    v["member"]["x"]["bottom"] = json!(785);
    v["member"]["y"]["bottom"] = json!(785);
    let base = row(&run(&v), "inner punching").utilisation;
    near(base, 0.388, 0.002);
    v["actions"][0]["pad"]["my"] = json!(20e6);
    v["actions"][0]["pad"]["stability"] = json!({"n":300000,"mx":0,"my":15e6,"hx":0,"hy":0,"z":0});
    assert!(aich_codecheck::json(&v.to_string()).is_err());
    v["actions"][0]["pad"]
        .as_object_mut()
        .unwrap()
        .remove("beta");
    let u = row(&run(&v), "inner punching").utilisation;
    near(u, 0.446, 0.002);
    v["actions"][0]["pad"]["beta"] = json!(2);
    near(row(&run(&v), "inner punching").utilisation, base * 2., 1e-9);
}

#[test]
fn conservative_face_default() {
    near(
        row(&run(&slab()), "column face").values["vrd_max"],
        4.224,
        1e-9,
    );
}

#[test]
fn corner_is_explicitly_refused() {
    let mut v = slab();
    v["member"]["position"] = json!("corner");
    let err = aich_codecheck::json(&v.to_string()).unwrap_err();
    assert!(err.contains("corner punching not supported"));
}

#[test]
fn span_caps() {
    let mut v = slab();
    v["member"]["x"]["span"] =
        json!({"length":4000,"k":2,"required":500,"compression":0,"stress":155});
    let r = run(&v);
    assert_eq!(row(&r, "span depth").values["caps_applied"], 0.);
    let limit = row(&r, "span depth").values["limit"];
    v["annex"] = json!({"max_stress_factor":1.5});
    near(
        row(&run(&v), "span depth").values["limit"],
        limit * 0.75,
        1e-8,
    );
    v["annex"]["max_span_k"] = json!(25);
    near(row(&run(&v), "span depth").values["limit"], 50., 1e-8);
}

#[test]
fn single_basic_at_boundary() {
    let mut v = pad();
    v["member"]["size"] = json!([20000, 20000]);
    let r = run(&v);
    assert_eq!(
        r.checks
            .iter()
            .filter(|c| c.name == "basic punching")
            .count(),
        1
    );
}

#[test]
fn missing_stability_needs_axial_only_load() {
    let r = run(&pad());
    assert!(r
        .checks
        .iter()
        .all(|c| !matches!(c.name, "sliding" | "overturning")));
    let mut v = pad();
    v["actions"][0]["pad"]["hx"] = json!(30000);
    let e = aich_codecheck::json(&v.to_string()).unwrap_err();
    assert!(e.contains("stability combination"));
}

#[test]
fn face_transfer_scope() {
    for (h, mx, method) in [
        (250, 0., "u1/W1"),
        (370, 0., "u1/W1"),
        (371, 0., "u0/W0"),
        (350, 5e6, "u0/W0"),
    ] {
        let mut v = house(h);
        let a = &mut v["actions"][0]["pad"];
        a["my"] = json!(20e6);
        a["mx"] = json!(mx);
        a.as_object_mut().unwrap().remove("beta");
        a["stability"] = a.clone();
        let r = run(&v);
        let face = row(&r, "column face");
        assert!(face.clause.contains(method));
        if h == 250 {
            near(face.values["beta"], 1.086, 0.001);
            v["actions"][0]["pad"]["beta"] = json!(1.15);
            near(row(&run(&v), "column face").values["beta"], 1.15, 1e-12);
        } else if method == "u0/W0" {
            near(face.values["beta"], 1. + (20e6 + mx) / 75e6, 1e-10);
        }
    }
}

#[test]
fn inactive_span_caps() {
    let mut v = slab();
    v["member"]["x"]["span"] =
        json!({"length":4000,"k":2,"required":500,"compression":0,"stress":155});
    for (factor, active) in [(3., 0.), (2., 0.), (1.5, 1.)] {
        v["annex"] = json!({"max_stress_factor":factor,"max_span_k":200});
        assert_eq!(row(&run(&v), "span depth").values["caps_applied"], active);
    }
}
