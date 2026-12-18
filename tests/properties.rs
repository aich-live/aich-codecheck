// Metamorphic tests on single-action rays in the supported domain.
// Force and moment signs are reflected only for symmetric sections.
use aich_codecheck::{check, Report};
use serde_json::{json, Value};

fn sample(kind: &str) -> Value {
    let text = std::fs::read_to_string(format!("docs/examples/{kind}.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn solve(v: &Value) -> Report {
    check(&serde_json::from_value(v.clone()).unwrap()).unwrap()
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8 * a.abs().max(1.), "{a} vs {b}");
}

#[test]
fn action_rays() {
    for name in ["steel", "timber", "concrete"] {
        let mut v = sample(name);
        for key in ["n", "my", "mz", "vy", "vz"] {
            if key == "vy" && name == "concrete" {
                continue;
            }
            for sign in [-1., 1.] {
                let mut previous = 0.;
                for i in 0..=12 {
                    let scale = if key.starts_with('m') { 1e7 } else { 15000. };
                    let force = sign * scale * f64::from(i);
                    v["actions"] = json!([{(key):force}]);
                    let current = solve(&v).utilisation;
                    assert!(current >= previous);
                    previous = current;
                    if key != "n" {
                        v["actions"] = json!([{(key):-force}]);
                        near(solve(&v).utilisation, current);
                    }
                }
            }
        }
    }
}

#[test]
fn similar_members_at_equal_stress() {
    for kind in ["steel", "timber"] {
        let mut v = sample(kind);
        v["actions"] = json!([{"n":15000,"my":12000000,"mz":2000000,"vy":15000,"vz":3000}]);
        let original = solve(&v);
        let scale = 0.001_f64;
        for (key, value) in v["member"].as_object_mut().unwrap() {
            let exponent = match key.as_str() {
                "b" | "h" | "ly" | "lz" | "effective_lt" => 1,
                "area" | "avy" | "avz" => 2,
                "wy" | "wz" => 3,
                "iy" | "iz" => 4,
                _ => continue,
            };
            *value = json!(value.as_f64().unwrap() * scale.powi(exponent));
        }
        if kind == "steel" {
            v["member"]["lengths"] = json!([3, 3]);
        }
        v["actions"] = json!([{"n":0.015,"my":0.012,"mz":0.002,"vy":0.015,"vz":0.003}]);
        let scaled = solve(&v);
        assert_eq!(scaled.checks.len(), original.checks.len());
        for (a, b) in scaled.checks.iter().zip(original.checks) {
            near(a.utilisation, b.utilisation);
        }
    }
}

#[test]
fn elastic_transitions() {
    let mut v = sample("steel");
    v["actions"] = json!([{"n":300000,"my":40000000}]);
    for boundary in [9., 10.] {
        let base = solve(&v).utilisation;
        for side in [-1., 1.] {
            v["member"]["shape"]["I"]["flange"] = json!(boundary + side * 1e-9);
            near(solve(&v).utilisation, base);
        }
    }
    for lambda in [0.2, 1.] {
        let l = lambda * std::f64::consts::PI * (210000. * 4e6 / 940000_f64).sqrt();
        v["member"]["lengths"] = json!([l, l]);
        let base = solve(&v).utilisation;
        for side in [-1., 1.] {
            v["member"]["lengths"] = json!([l, l + side * 1e-8]);
            near(solve(&v).utilisation, base);
        }
    }
}

#[test]
fn square_axes() {
    for kind in ["steel", "timber"] {
        let mut v = sample(kind);
        let m = &mut v["member"];
        if kind == "steel" {
            m["shape"] = json!({"Rhs":{"flange":24,"web":24}});
            m["iy"] = m["iz"].clone();
            m["wy"] = m["wz"].clone();
            m["avy"] = m["avz"].clone();
            m["alpha"] = json!([0.34, 0.34]);
            m["method"] = json!({"A":{"cmy":1,"cmz":1,"cmlt":1}});
        } else {
            m["h"] = json!(100);
            m["ly"] = m["lz"].clone();
            m["effective_lt"] = json!(100);
        }
        for i in 1..=12 {
            let moment = 1e6 * f64::from(i);
            v["actions"] = json!([{"my":moment,"mz":800000,"vy":12000,"vz":2000}]);
            let base = solve(&v).utilisation;
            v["actions"] = json!([{"mz":moment,"my":800000,"vz":12000,"vy":2000}]);
            near(solve(&v).utilisation, base);
        }
    }
}

#[test]
fn signed_torque() {
    let mut v = sample("steel");
    v["member"]["shape"] = json!({"Rhs":{"flange":24,"web":30}});
    v["member"]["wt"] = json!(175000);
    let mut prior = 0.;
    for i in 0..=20 {
        let t = 2e6 * f64::from(i);
        v["actions"] = json!([{"t":t,"vz":35000}]);
        let u = solve(&v).utilisation;
        assert!(u >= prior);
        v["actions"][0]["t"] = json!(-t);
        near(u, solve(&v).utilisation);
        prior = u;
    }
}
