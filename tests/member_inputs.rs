// Independent member-input checks. Sources and scope in CHANGELOG.md.
// All forces in N and lengths in mm.
use aich_codecheck::{check, Report};
use serde_json::{json, Value};
use std::f64::consts::PI;

fn steel() -> Value {
    serde_json::from_str(include_str!("../docs/examples/steel.json")).unwrap()
}

fn run(v: &Value) -> Result<Report, String> {
    check(&serde_json::from_value(v.clone()).map_err(|e| e.to_string())?)
}

fn value(r: &Report, row: &str, key: &str) -> f64 {
    r.checks.iter().find(|c| c.name == row).unwrap().values[key]
}

#[test]
fn independent_a() {
    // Concrete Centre 5.6.1.4. Ac fcd = 3 MN, n = 0.3 and C = 0.7.
    let mut v: Value =
        serde_json::from_str(include_str!("../docs/examples/concrete.json")).unwrap();
    v["actions"] = json!([{"n":900000,"my":60000000}]);
    v["member"]["column"] = json!({"lengths":[6000,4000],"creep":2,"rm":1,"dz":250,"factor_a":0.7});
    let r = run(&v).unwrap();
    let expected = 9.8 * ((1. + 2. / 3.45) / 0.3_f64).sqrt();
    assert!((value(&r, "curvature y", "limit") - expected).abs() < 1e-10);
    v["member"]["column"]["creep"] = json!(0);
    let other = run(&v).unwrap();
    assert_eq!(
        value(&other, "curvature y", "limit"),
        value(&r, "curvature y", "limit")
    );
    assert!(value(&other, "curvature y", "second") < value(&r, "curvature y", "second"));
    v["member"]["column"]["factor_a"] = json!(1.1);
    assert!(run(&v).unwrap_err().contains("5.13N"));
}

#[test]
fn elastic_b1() {
    // Elastic B.1 identity with zero axial force reduces to 0.8 Cmy.
    for shape in [json!({"Rhs":{"flange":12,"web":20}}), json!("Solid")] {
        let mut v = steel();
        v["member"]["shape"] = shape;
        v["member"]["method"] = json!({"B1":{"cmy":0.9,"cmz":1}});
        v["member"]["lateral"] = json!({"General":{"alpha":0.34,"critical":{"Input":1e7}}});
        v["actions"] = json!([{"my":20000000}]);
        let r = run(&v).unwrap();
        assert!((value(&r, "interaction z", "kzy") - 0.72).abs() < 1e-12);
        assert!(r.checks.iter().any(|c| c.name == "lateral" && !c.pass));
        v["actions"][0]["n"] = json!(50000);
        let r = run(&v).unwrap();
        assert!(
            (value(&r, "interaction z", "kzy") - 0.8 * value(&r, "interaction y", "kyy")).abs()
                < 1e-12
        );
        v["member"]["shape"] = json!({"I":{"flange":9,"web":30}});
        assert!(run(&v).unwrap_err().contains("B.1"));
    }
}

#[test]
fn free_end() {
    // Andrade Eq. 2. Check the positive root via the original quadratic.
    let mut v = steel();
    v["actions"] = json!([{"my":5000000}]);
    for z in [100., 0., -100.] {
        let load = json!({"FreeEnd":{"hs":200,"factor":2.1,"c2":0.8,"zg":z}});
        let data = json!({"length":3000,"k":2,"kw":1,"it":200000,"iw":1.2e11,"load":load});
        v["member"]["lateral"] = json!({"General":{"critical":{"Computed":data},"alpha":0.34}});
        let r = run(&v).unwrap();
        let p = PI.powi(2) * 210000. * 4e6 / 36e6;
        let x = value(&r, "lateral", "mcr") / (2.1 * p);
        assert!((x * (x + 1.6 * z) - 120000. - 81000. * 2e5 / p).abs() < 1e-8);
    }
    v["actions"][0]["mz"] = json!(100);
    assert!(run(&v).unwrap_err().contains("6.3.2"));
    v["actions"][0]["mz"] = json!(0);
    v["member"]["lateral"]["General"]["critical"]["Computed"]["k"] = json!(1);
    assert!(run(&v).unwrap_err().contains("6.3.2"));
}

#[test]
fn class_four_chs_refuses_shear_and_torsion() {
    // Rounded catalogue values for a 139.7 x 1 mm tube. No shear capacity is inferred.
    let mut v = steel();
    let m = &mut v["member"];
    m["shape"] = json!({"Chs":{"dt":139.7}});
    m["area"] = json!(436);
    m["iy"] = json!(1050000);
    m["iz"] = json!(1050000);
    m["wy"] = json!(15000);
    m["wz"] = json!(15000);
    m["method"] = json!({"A":{"cmy":1,"cmz":1,"cmlt":1}});
    let expected = "EN1993-1-6 D.1.4: class 4 CHS shear or torsion requires separate verification";
    for action in [
        json!({"vy":1}),
        json!({"vz":-1}),
        json!({"t":2983282.83214}),
        json!({"vy":5162.133235,"vz":-6882.844314,"t":1789969.69928,"my":10000}),
    ] {
        v["actions"] = json!([action]);
        assert_eq!(run(&v).unwrap_err(), expected);
        assert_eq!(aich_codecheck::json(&v.to_string()).unwrap_err(), expected);
    }
}

#[test]
fn free_end_rejects_adjacent_restraint() {
    // Andrade Eq. 2 excludes adjacent-span stiffness.
    let mut v = steel();
    for key in ["backspan", "adjacent_span_restraint", "backspan_stiffness"] {
        let load = json!({"FreeEnd":{"hs":200,"factor":2.1,"c2":0.8,"zg":100,(key):5000}});
        let data = json!({"length":3000,"k":2,"kw":1,"it":200000,"iw":1.2e11,"load":load});
        v["member"]["lateral"] = json!({"General":{"critical":{"Computed":data},"alpha":0.34}});
        let error = aich_codecheck::json(&v.to_string()).unwrap_err();
        assert!(
            error.contains("6.3.2") && error.contains("backspan"),
            "{error}"
        );
    }
}
