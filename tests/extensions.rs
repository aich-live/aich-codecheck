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
        let (b, webs) = if shape == "I" {
            (165_f64, 1.)
        } else {
            (90_f64, 2.)
        };
        let area = 20. * b + 1500. * webs;
        let iy = (b * 320_f64.powi(3) - (b - 5. * webs) * 300_f64.powi(3)) / 12.;
        let core = if shape == "I" {
            125.
        } else {
            b.powi(3) - 80_f64.powi(3)
        };
        let iz = (20. * b.powi(3) + 300. * core) / 12.;
        v["member"]["area"] = json!(area);
        v["member"]["iy"] = json!(iy);
        v["member"]["iz"] = json!(iz);
        v["member"]["wy"] = json!(iy / 160.);
        v["member"]["wz"] = json!(2. * iz / b);
        v["member"]["plates"] = json!({"tf":10,"tw":5});
        v["actions"] = json!([{"n":50000,"my":2000000}]);
        let out = solve(v);
        let lambda = 60. / 56.8;
        let loss = 1500. * (1. - (lambda - 0.22) / (lambda * lambda));
        assert!((out.checks[0].values["nr"] - (area - webs * loss) * 235.).abs() < 1e-6);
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

#[test]
fn asymmetric_biaxial_reflection() {
    let mut v: Value =
        serde_json::from_str(include_str!("../docs/examples/concrete.json")).unwrap();
    v["member"]["bars"] = json!([
        [-100, -200, 520],
        [100, -200, 680],
        [-100, 200, 370],
        [100, 200, 490]
    ]);
    v["actions"] = json!([{"my":42000000,"mz":-9000000,"n":250000}]);
    let first = solve(v.clone());
    v["actions"][0]["mz"] = json!(9000000);
    v["member"]["bars"] = json!([
        [100, -200, 520],
        [-100, -200, 680],
        [100, 200, 370],
        [-100, 200, 490]
    ]);
    let second = solve(v);
    let capacity = |r: &Report| {
        r.checks
            .iter()
            .find(|row| row.name == "strain compatibility")
            .unwrap()
            .utilisation
    };
    assert_eq!(capacity(&first), capacity(&second));
}
