// Additional section models and directional reinforcement.
// Compare independent capacities and reflected load cases.
use aich_codecheck::{check, Report};
use serde_json::{json, Value};

fn solve(model: Value) -> Report {
    check(&serde_json::from_value(model).unwrap()).unwrap()
}

fn steel() -> Value {
    serde_json::from_str(include_str!("../docs/examples/steel.json")).unwrap()
}

#[test]
fn thin_plates() {
    for shape in ["I", "Rhs"] {
        let mut v = steel();
        v["member"]["shape"] = json!({(shape):{"flange":8,"web":60}});
        v["member"]["wy"] = json!(250000);
        v["member"]["wz"] = json!(8000000. / if shape == "I" { 165. } else { 90. });
        v["member"]["plates"] = json!({"tf":10,"tw":5});
        v["actions"] = json!([{"n":50000,"my":2000000}]);
        let out = solve(v);
        let lambda = 60. / 56.8;
        let loss = 1500. * (1. - (lambda - 0.22) / (lambda * lambda));
        let webs = if shape == "I" { 1. } else { 2. };
        assert!((out.checks[0].values["nr"] - (4000. - webs * loss) * 235.).abs() < 1e-6);
    }
}

#[test]
fn plastic_section() {
    let mut v = steel();
    v["member"]["plastic"] = json!({"wy":460000,"wz":110000,"a":0.4});
    v["actions"] = json!([{"my":108100000}]);
    assert_eq!(solve(v).utilisation, 1.);
}

#[test]
fn hollow_torque() {
    let mut v = steel();
    v["member"]["shape"] = json!({"Rhs":{"flange":20,"web":33}});
    v["member"]["wt"] = json!(200000);
    v["actions"] = json!([{"t":-20000000}]);
    assert!((solve(v).utilisation - 3_f64.sqrt() * 100. / 235.).abs() < 1e-12);
}

#[test]
fn reverse_face() {
    let mut v: Value =
        serde_json::from_str(include_str!("../docs/examples/concrete.json")).unwrap();
    v["member"]["bars"] = json!([[0, -200, 500], [0, 200, 1200]]);
    v["actions"] = json!([{"my":-50000000,"n":20000}]);
    let first = solve(v.clone());
    assert_eq!(first.checks[0].values["area"], 1200.);
    v["member"]["bars"] = json!([[0, 200, 500], [0, -200, 1200]]);
    v["actions"][0]["my"] = json!(50000000);
    assert_eq!(first.utilisation, solve(v).utilisation);
}
