// Public component checkpoints and analytical limits in docs/walls.md.
// Compare unrounded reports except where the publication rounds inputs.
use aich_codecheck::{check, Report};
use serde_json::{json, Value};

fn model(name: &str) -> Value {
    let file = std::fs::read_to_string(format!("docs/examples/{name}.json")).unwrap();
    serde_json::from_str(&file).unwrap()
}

fn run(v: &Value) -> Report {
    check(&serde_json::from_value(v.clone()).unwrap()).unwrap()
}

fn get(r: &Report, name: &str, key: &str) -> f64 {
    r.checks.iter().find(|c| c.name == name).unwrap().values[key]
}

fn near(actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "{actual} versus {expected}"
    );
}

#[test]
fn structville_vertical() {
    let r = run(&model("masonry"));
    near(get(&r, "slenderness", "fk"), 2.182, 0.001);
    near(get(&r, "middle", "nrd"), 88786., 100.);
    for face in ["top", "bottom"] {
        near(get(&r, face, "phi"), 0.9, 1e-12);
    }
    near(get(&r, "in-plane shear", "vrd"), 10800., 1e-8);
}

#[test]
fn porotherm_strength() {
    let mut v = model("masonry");
    v["member"]["fb"] = json!(10.2);
    v["member"]["group"] = json!(2);
    v["member"]["mortar"] = json!({"fm":5,"k":0.45});
    near(get(&run(&v), "slenderness", "fk"), 3.7, 0.05);
}

#[test]
fn ytong_beam() {
    let mut v = model("masonry");
    let m = &mut v["member"];
    m.as_object_mut().unwrap().remove("mortar");
    m["fk"] = json!(1.8);
    m["gamma_m"] = json!(1.6);
    m["t"] = json!(100);
    m["length"] = json!(3000);
    m["bearing"] = json!({"width":240,"hc":3800,"a1":500,"lefm":1840});
    v["actions"][0]["masonry"]["beam"] = json!(32300);
    v["actions"][0]["masonry"]["under"] = json!({"n":60000,"e":6});
    near(get(&run(&v), "beam bearing", "nrd"), 35530., 5.);
    v["member"]["group"] = json!(2);
    near(get(&run(&v), "beam bearing", "beta"), 1., 1e-12);
}

#[test]
fn strip_under_beam() {
    // A 3 m wall that passes on its whole length while the 1.1 m below the beam is overloaded.
    let mut v = model("masonry");
    v["member"] = json!({"code":"masonry","t":100,"length":3000,"hef":2600,"modulus":3000,
        "gamma_m":3,"gamma_v":2.5,"group":1,"fb":7,"fk":3,"fvk0":0.1,
        "bearing":{"width":300,"a1":50,"hc":2600,"lefm":1100.56}});
    v["actions"][0]["masonry"] = json!({"n":[119000,125000,131000],"e":[6,6,6],"beam":35000,
        "v":0,"compression":0,"lc":3000});
    let err = aich_codecheck::json(&v.to_string()).unwrap_err();
    assert!(err.contains("not assessed") && err.contains("under the beam"));
    v["actions"][0]["masonry"]["under"] = json!({"n":68016.8,"e":6});
    let r = run(&v);
    let rows = |name: &str| r.checks.iter().find(|c| c.name == name).unwrap();
    assert!(rows("middle").pass && rows("beam bearing").pass);
    near(rows("middle under beam").utilisation, 1.361, 0.001);
    v["member"]["bearing"]["lefm"] = json!(1200);
    let err = aich_codecheck::json(&v.to_string()).unwrap_err();
    assert!(err.contains("60 degree"));
}

#[test]
fn imperfection_moment_is_uniform() {
    // EN1992-1-1 5.8.3.1(1): the caller's rm cannot relieve a wall bent mainly by imperfection.
    let mut v = model("wall");
    v["member"] = json!({"code":"wall","t":150,"l0":2800,"design":{"reinforced":{"fck":25,
        "fyk":500,"d":110,"vertical":500,"horizontal":200,"creep":1.5,"rm":0}}});
    v["actions"][0]["wall"] = json!({"n":200000,"e":5});
    let single = run(&v);
    near(get(&single, "curvature y", "limit"), 41., 1.);
    near(get(&single, "curvature y", "total"), 11.3e6, 0.3e6);
    v["member"]["design"]["reinforced"]["rm"] = json!(1);
    assert_eq!(
        serde_json::to_string(&single).unwrap(),
        serde_json::to_string(&run(&v)).unwrap()
    );
    // A real end moment keeps the declared ratio.
    v["actions"][0]["wall"]["e"] = json!(40);
    let uniform = get(&run(&v), "curvature y", "limit");
    v["member"]["design"]["reinforced"]["rm"] = json!(0);
    assert!(get(&run(&v), "curvature y", "limit") > uniform);
}

#[test]
fn facade_wall() {
    let mut v = model("wall");
    let r = run(&v);
    near(get(&r, "wall steel", "min"), 480., 1e-8);
    near(get(&r, "curvature y", "ei"), 8.75, 1e-8);
    near(get(&r, "curvature y", "lambda"), 50.5, 0.05);
    assert!(get(&r, "curvature y", "second") > 0.);
    assert!(get(&r, "strain compatibility", "my") > 0.);
    v["member"]["design"]["reinforced"]["horizontal"] = json!(100);
    assert!(!run(&v).checks[0].pass);
}

#[test]
fn clay_strip() {
    let r = run(&model("footing"));
    near(get(&r, "bearing", "qeff"), 0.2305, 1e-10);
    near(get(&r, "flexure", "med"), 34.9e6, 50000.);
    near(get(&r, "one-way shear", "v"), 27660., 1e-8);
}

#[test]
fn structville_slab_shear() {
    let mut v = model("footing");
    v["member"]["design"]["reinforced"]["x"] = json!({"d":119,"bottom":119000.*0.003798});
    near(
        get(&run(&v), "one-way shear", "vrd_c") * 119.,
        60.476,
        0.001,
    );
}

#[test]
fn eccentric_plain_strip() {
    let mut v = model("plain-footing");
    let r = run(&v);
    near(get(&r, "bearing", "qeff"), 0.125, 1e-12);
    near(get(&r, "full contact", "qmax"), 0.16, 1e-12);
    near(get(&r, "plain flexure", "med"), 11520000., 1e-7);
    near(get(&r, "plain shear", "v"), 54400., 1e-7);
    near(get(&r, "projection", "limit"), 340. / 0.48_f64.sqrt(), 1e-8);
    v["actions"][0]["footing"]["e"] = json!(-100);
    assert_eq!(
        serde_json::to_string(&r).unwrap(),
        aich_codecheck::json(&v.to_string()).unwrap()
    );
}

#[test]
fn resistance_order() {
    for (file, load, row, height) in [
        ("masonry", "masonry", "middle", "hef"),
        ("plain-wall", "wall", "plain wall", "l0"),
    ] {
        let mut v = model(file);
        let nr = |v: &Value| get(&run(v), row, "nrd");
        for i in 0..30 {
            v["member"][height] = json!(2000 + 40 * i);
            v["member"]["t"] = json!(150 + i);
            let e = 10 + i;
            v["actions"][0][load]["e"] = if load == "wall" {
                json!(e)
            } else {
                json!([e, e, e])
            };
            let base = nr(&v);
            v["member"][height] = json!(2100 + 40 * i);
            assert!(nr(&v) <= base);
            v["member"][height] = json!(2000 + 40 * i);
            v["member"]["t"] = json!(160 + i);
            assert!(nr(&v) >= base);
            v["member"]["t"] = json!(150 + i);
            v["actions"][0][load]["e"] = if load == "wall" {
                json!(e + 1)
            } else {
                json!([e, e + 1, e])
            };
            assert!(nr(&v) <= base);
        }
    }
}

#[test]
fn named_refusals() {
    for (file, path, value, reason) in [
        ("masonry", "/member/hef", 5000, "slenderness"),
        ("masonry", "/actions/0/masonry/beam", 100, "bearing"),
        ("masonry", "/actions/0/masonry/e/1", 75, "eccentricity"),
        ("plain-wall", "/member/l0", 6000, "slenderness"),
        ("wall", "/member/design/reinforced/d", 500, "d < t"),
        ("footing", "/actions/0/footing/e", 300, "partial contact"),
        (
            "plain-footing",
            "/member/design/plain/fcvd",
            2,
            "tensile strength",
        ),
    ] {
        let mut v = model(file);
        *v.pointer_mut(path).unwrap() = json!(value);
        let err = aich_codecheck::json(&v.to_string()).unwrap_err();
        assert!(
            err.contains("not assessed") && err.contains(reason),
            "{err}"
        );
    }
    for name in ["wall", "masonry", "footing"] {
        let mut v = model(name);
        v["actions"][0][name].as_object_mut().unwrap().remove("e");
        let err = aich_codecheck::json(&v.to_string()).unwrap_err();
        assert!(err.contains("not assessed") && err.contains("missing field `e`"));
    }
}

#[test]
fn general_purpose_limits() {
    for (group, limit) in [(1, 75), (2, 35), (3, 15), (4, 15)] {
        let mut v = model("masonry");
        v["member"]["group"] = json!(group);
        v["member"]["fb"] = json!(limit);
        assert!(get(&run(&v), "slenderness", "fk") > 0.);
        v["member"]["fb"] = json!(limit + 1);
        let err = aich_codecheck::json(&v.to_string()).unwrap_err();
        assert!(err.contains("formula range"));
    }
}
