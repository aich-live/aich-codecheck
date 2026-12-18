// Clause-level regressions for combined actions and strength editions.
// Inputs use N, mm and MPa.
use serde_json::{json, Value};

fn row(member: Value, action: Value, name: &str) -> Value {
    let mut input: Value = serde_json::from_str(match member["code"].as_str() {
        Some("timber") => include_str!("../docs/examples/timber.json"),
        Some("concrete") => include_str!("../docs/examples/concrete.json"),
        _ => include_str!("../docs/examples/steel.json"),
    })
    .unwrap();
    input["member"]
        .as_object_mut()
        .unwrap()
        .extend(member.as_object().unwrap().clone());
    input["actions"][0] = action;
    let report: Value =
        serde_json::from_str(&aich_codecheck::json(&input.to_string()).unwrap()).unwrap();
    report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap()
        .clone()
}

fn close(actual: &Value, expected: f64) {
    assert!(
        (actual.as_f64().unwrap() - expected).abs() < 1e-9,
        "{actual} vs {expected}"
    );
}

#[test]
fn tension_area() {
    let mut member = json!({"shape":{"I":{"flange":20,"web":50}}, "plates":{"tf":10,"tw":5},
        "area":9350,"iy":135000000,"iz":202500000,"wy":1000000,"wz":1000000});
    let a = json!({"n":-100000});
    close(
        &row(member.clone(), a.clone(), "axial")["values"]["nr"],
        9350. * 235.,
    );
    member["net"] = json!([9000, 250]);
    close(
        &row(member, a, "axial")["values"]["nr"],
        0.9 * 9000. * 250. / 1.25,
    );
}

#[test]
fn bending_axes() {
    let a = json!({"my":28200000,"mz":3760000});
    close(&row(json!({}), a.clone(), "bending")["utilisation"], 0.3);
    close(&row(json!({}), a, "combined")["utilisation"], 0.5);
}

#[test]
fn reduced_strength() {
    let a = json!({"my":28200000,"vz":0.75*1500.*235./3_f64.sqrt()});
    close(&row(json!({}), a, "combined")["utilisation"], 0.4);
}

#[test]
fn circular_resultant() {
    let m = json!({"shape":{"Chs":{"dt":30}},"plastic":{"wy":400000,"wz":400000}});
    let a = json!({"n":-235000,"my":28200000,"mz":37600000});
    close(&row(m, a, "combined")["utilisation"], 2. / 3.);
}

#[test]
fn hollow_shear() {
    let m = json!({"shape":{"Rhs":{"flange":20,"web":20}},"wt":150000});
    let a =
        json!({"my":28200000,"vz":0.4*1500.*235./3_f64.sqrt(),"t":0.2*150000.*235./3_f64.sqrt()});
    close(&row(m, a, "shear with torsion")["utilisation"], 0.5);
}

#[test]
fn grade_strengths() {
    for (grade, ft, gamma) in [
        ("C16", 8.5, 1.3),
        ("C24", 14.5, 1.3),
        ("C30", 19., 1.3),
        ("GL28h", 22.3, 1.25),
    ] {
        let m = json!({"code":"timber","grade":grade});
        close(
            &row(m, json!({"n":-1000}), "parallel")["values"]["nrd"],
            30000. * 0.8 * ft / gamma,
        );
    }
    let m = json!({"code":"timber","grade":"C30"});
    close(
        &row(m, json!({"n":1000}), "parallel")["values"]["nrd"],
        30000. * 0.8 * 24. / 1.3,
    );
}

#[test]
fn orthogonal_shear() {
    let m = json!({"code":"timber"});
    let r = row(m, json!({"vy":-3000,"vz":4000}), "shear");
    close(
        &r["utilisation"],
        5000. / r["values"]["vrd"].as_f64().unwrap(),
    );
}

#[test]
fn torsion_and_normal_stress() {
    let m = json!({"shape":{"Rhs":{"flange":20,"web":20}},"wt":150000});
    let a = json!({"my":75200000,"t":0.75*150000.*235./3_f64.sqrt()});
    let r = row(m, a, "elastic stress");
    close(&r["utilisation"], 0.8_f64.hypot(0.75));
}
