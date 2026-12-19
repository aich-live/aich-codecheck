// Braced column regressions for the first-order minimum and corner compression.
// Loads are in N and N mm.
use serde_json::{json, Value};

fn check(member: &Value, n: f64, my: f64, mz: f64) -> Value {
    let input = json!({"member":member,"actions":[{"n":n,"my":my,"mz":mz}]});
    serde_json::from_str(&aich_codecheck::json(&input.to_string()).unwrap()).unwrap()
}

fn column() -> Value {
    json!({"code":"concrete","b":300,"h":400,"d":350,"fck":30,"fyk":500,
        "bars":[[-100,-150,490.87],[100,-150,490.87],[-100,150,490.87],[100,150,490.87]],
        "column":{"lengths":[4000,4000],"creep":1.2,"rm":1,"dz":250}})
}

#[test]
fn conc_col_high_n() {
    let out = check(&column(), 2.4e6, 15e6, 0.);
    assert_eq!(out["pass"], false);
    assert!((out["utilisation"].as_f64().unwrap() - 1.47904141).abs() < 1e-8);
    // Isolate the floor change at the old 20 MPa block stress.
    let mut section = column();
    section["column"] = Value::Null;
    section["fck"] = json!(30. / 0.9);
    let y = out["checks"][3]["values"]["total"].as_f64().unwrap();
    let z = out["checks"][4]["values"]["total"].as_f64().unwrap();
    let old_block = check(&section, 2.4e6, y, z);
    assert!((old_block["utilisation"].as_f64().unwrap() - 1.121).abs() < 0.001);
}

#[test]
fn house_column() {
    let area = 36. * std::f64::consts::PI;
    let member = json!({"code":"concrete","b":200,"h":200,"d":165,"fck":24,"fyk":500,
        "bars":[[-65,-65,area],[65,-65,area],[-65,65,area],[65,65,area]],
        "column":{"lengths":[2700,2700],"creep":1,"rm":1,"dz":165}});
    for n in (300..=900).step_by(100) {
        let out = check(&member, f64::from(n) * 1000., 5e6, 0.);
        println!("{n} {}", out["utilisation"]);
        assert_eq!(out["pass"], n == 300);
    }
    assert_eq!(check(&member, 5e5, 5e6, 0.)["pass"], false);
}

#[test]
fn unequal_end_moments() {
    let mut member = column();
    member["column"]["rm"] = json!(0.5);
    let out = check(&member, 2.4e6, 15e6, 0.);
    for index in [3, 4] {
        let row = &out["checks"][index]["values"];
        let second = row["second"].as_f64().unwrap();
        let total = row["total"].as_f64().unwrap();
        assert!((total - 0.8 * 48e6 - second).abs() < 1e-6);
    }
}

#[test]
fn stocky() {
    let mut member = column();
    member["column"]["lengths"] = json!([500, 500]);
    let out = check(&member, 1.6e6, 33e6, 33e6);
    let governing = out["governing"].as_u64().unwrap() as usize;
    assert_eq!(out["checks"][governing]["name"], "axial");
    assert!((out["utilisation"].as_f64().unwrap() - 0.508562540351259).abs() < 1e-12);
    assert_eq!(out["pass"], true);
}
