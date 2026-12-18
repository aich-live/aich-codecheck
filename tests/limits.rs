// Verify resistance branches at and around transitions.
// Fixtures are also consumable by the command line interface.
use aich_codecheck::{check, Input, Report};
use serde_json::{json, Value};
fn model(name: &str) -> Value {
    let text = std::fs::read_to_string(format!("docs/examples/{name}.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}
fn run(v: &Value) -> Result<Report, String> {
    let input: Input = serde_json::from_value(v.clone()).unwrap();
    check(&input)
}
#[test]
fn class_limits() {
    let mut v = model("steel");
    v["actions"] = json!([{"n":1}]);
    for (shape, key, limits) in [
        ("I", "flange", [9., 10., 14.]),
        ("Rhs", "web", [33., 38., 42.]),
        ("Chs", "dt", [50., 70., 90.]),
    ] {
        for (i, x) in limits.into_iter().enumerate() {
            let mut section = if shape == "Chs" {
                json!({})
            } else {
                json!({"flange":8,"web":30})
            };
            section[key] = json!(x);
            v["member"]["shape"] = json!({(shape):section});
            assert_eq!(run(&v).unwrap().checks[0].values["class"], (i + 1) as f64);
            v["member"]["shape"][shape][key] = json!(x + 0.00001);
            if i == 2 {
                assert!(run(&v).is_err())
            } else {
                assert_eq!(run(&v).unwrap().checks[0].values["class"], (i + 2) as f64);
            }
        }
    }
}
#[test]
fn buckling_and_lateral() {
    let mut v = model("steel");
    v["actions"] = json!([{"n":50000,"my":3000000,"mz":500000,"vz":130000}]);
    for method in ["A", "B"] {
        v["member"]["method"] = json!({(method):{"cmy":1,"cmz":1,"cmlt":1}});
        for name in ["General", "Rolled"] {
            for load in [
                json!("UniformMoment"),
                json!({"Distributed":50}),
                json!({"Midpoint":0}),
            ] {
                let critical = json!({"Computed":
 {"length":4000,"k":1,"kw":1,"it":200000,"iw":1e10,"load":load}});
                v["member"]["lateral"] = json!({(name):{"critical":critical,"alpha":0.34}});
                let out = run(&v).unwrap();
                let m = out
                    .checks
                    .iter()
                    .find(|c| c.name == "lateral")
                    .unwrap()
                    .values["mcr"];
                v["member"]["lateral"][name]["critical"] = json!({"Input":m});
                assert!((run(&v).unwrap().utilisation - out.utilisation).abs() < 1e-12);
            }
        }
    }
}
#[test]
fn envelope_and_override() {
    let mut v = model("steel");
    v["actions"] = json!([{},{"n":-940000}]);
    let out = run(&v).unwrap();
    assert!(out.pass);
    assert_eq!(out.checks[out.governing].station, 1);
    v["annex"] = json!({"m0":1.1});
    assert!(!run(&v).unwrap().pass);
    v["actions"] = json!([{"t":1}]);
    assert!(run(&v).is_err());
    v["actions"] = json!([]);
    assert!(run(&v).is_err());
}
#[test]
fn column_length() {
    let mut v = model("concrete");
    v["member"]["links"] = Value::Null;
    v["actions"] = json!([{"n":400000,"my":40000000,"mz":20000000}]);
    for length in [100., 10000.] {
        v["member"]["column"] = json!({"lengths":[length,length],"creep":1,"rm":1,"dz":250});
        let out = run(&v).unwrap();
        let row = out.checks.iter().find(|c| c.name == "curvature y").unwrap();
        assert_eq!(row.values["second"] > 0., length > 500.);
        assert!(out.checks.iter().any(|c| c.name == "strain compatibility"));
    }
}
#[test]
fn timber_limits() {
    let mut v = model("timber");
    for l in [0.299999, 0.300001] {
        let length = l * 100. * std::f64::consts::PI / libm::sqrt(12. * 21. / 7400.);
        v["member"]["lz"] = json!(length);
        v["member"]["ly"] = json!(length);
        let out = run(&v).unwrap();
        assert_eq!(out.checks.iter().any(|c| c.name == "buckling"), l > 0.3);
    }
}
#[test]
fn creep_and_span() {
    let mut v = model("timber");
    v["member"]["grade"] = json!("GL24h");
    v["member"]["service"] = json!(3);
    v["member"]["deflection"] = json!({"permanent":10,"variable":5,"psi2":0.5,"limit":20});
    assert_eq!(run(&v).unwrap().utilisation, 2.);
    let mut v = model("concrete");
    v["member"]["span"] = json!({"length":6000,"k":1,"required":800,"compression":0,"stress":310});
    assert!(run(&v)
        .unwrap()
        .checks
        .iter()
        .any(|c| c.name == "span depth"));
}
#[test]
fn single_layer_block() {
    let mut v = model("concrete");
    v["member"]["bars"] = json!([[-100, -200, 500], [100, -200, 500]]);
    let out = run(&v).unwrap();
    let row = out
        .checks
        .iter()
        .find(|c| c.name == "strain compatibility")
        .unwrap();
    let tension = 1000. * 500. / 1.15;
    let depth = tension / (300. * 20.);
    let resistance = tension * (450. - depth / 2.);
    assert!((row.values["my"] / resistance - 1.).abs() < 1e-10);
}
#[test]
fn elastic_cross_factor() {
    let mut v = model("steel");
    v["actions"] = json!([{"n":20000,"mz":1000000}]);
    let out = run(&v).unwrap();
    let y = out
        .checks
        .iter()
        .find(|c| c.name == "interaction y")
        .unwrap();
    let z = out
        .checks
        .iter()
        .find(|c| c.name == "interaction z")
        .unwrap();
    assert_eq!(y.values["kyz"], z.values["kzz"]);
}
