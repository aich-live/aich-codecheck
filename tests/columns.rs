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
    println!("high {}", out["utilisation"]);
    assert_eq!(out["pass"], false);
    assert!((out["utilisation"].as_f64().unwrap() - 1.285).abs() < 0.01);
    // Audit fibre.py, rectangular grid with and without reduction, ±0.01 for cell boundaries.
    // Isolate the old 20 MPa block stress.
    let mut section = column();
    section["column"] = Value::Null;
    section["fck"] = json!(30. / 0.9);
    let y = out["checks"][3]["values"]["total"].as_f64().unwrap();
    let z = out["checks"][4]["values"]["total"].as_f64().unwrap();
    let old_block = check(&section, 2.4e6, y, z);
    assert!((old_block["utilisation"].as_f64().unwrap() - 0.970).abs() < 0.01);
}

fn house() -> Value {
    let area = 36. * std::f64::consts::PI;
    json!({"code":"concrete","b":200,"h":200,"d":165,"fck":24,"fyk":500,
        "bars":[[-65,-65,area],[65,-65,area],[-65,65,area],[65,65,area]],
        "column":{"lengths":[2700,2700],"creep":1,"rm":1,"dz":165}})
}

#[test]
fn house_column() {
    let member = house();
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
        let first = if row["ei"] == 0. {
            [15e6, 0.][index - 3]
        } else {
            48e6
        };
        assert!((total - 0.8 * first - second).abs() < 1e-6);
    }
}

#[test]
fn stocky() {
    let mut member = column();
    member["column"]["lengths"] = json!([500, 500]);
    let out = check(&member, 1.6e6, 33e6, 33e6);
    let governing = out["governing"].as_u64().unwrap() as usize;
    assert_eq!(out["checks"][governing]["name"], "axial");
    let squash = 120000. * 20. + 4. * 490.87 * 380.;
    assert!((out["utilisation"].as_f64().unwrap() - 1.6e6 / squash).abs() < 1e-12);
    assert_eq!(out["pass"], true);
}

#[test]
fn one_minimum() {
    let out = check(&house(), 4e5, 5e6, 0.);
    assert_eq!(out["checks"][3]["values"]["m02"], 5e6);
    assert_eq!(out["checks"][4]["values"]["m02"], 8e6);
    // Audit rectangular fibres, ±0.01 for discretisation.
    assert!((out["utilisation"].as_f64().unwrap() - 1.024).abs() < 0.01);
}

#[test]
fn compression_transition() {
    let mut previous = 0.;
    for n in 700..=813 {
        let force = f64::from(n) * 1000.;
        let out = check(&house(), force, 5e6, 0.);
        let balance = out["checks"][5]["values"]["n"].as_f64().unwrap();
        assert!((balance - force).abs() < 0.01, "{n} {balance}");
        let ratio = out["utilisation"].as_f64().unwrap();
        assert!(ratio >= previous, "{n} {ratio} after {previous}");
        previous = ratio;
        assert!(ratio < 1e6);
        if n == 800 {
            // Parabola–rectangle fibres, allow 10% for the transition secant.
            assert!((ratio / 10.651 - 1.).abs() < 0.1);
        }
    }
}

#[test]
fn axial_limit() {
    let mut previous = 0.;
    let squash = check(&house(), 4e5, 5e6, 0.)["checks"][2]["values"]["nr"]
        .as_f64()
        .unwrap();
    let at_limit = check(&house(), squash, 5e6, 0.);
    assert_eq!(at_limit["pass"], false);
    assert_eq!(at_limit["checks"][5]["name"], "axial limit");
    for n in [700., 750., 800., 813., 814., 900.] {
        let out = check(&house(), n * 1000., 5e6, 0.);
        let ratio = out["utilisation"].as_f64().unwrap();
        assert!(ratio >= previous, "{n} {ratio}");
        previous = ratio;
        if n >= 814. {
            assert_eq!(out["checks"][2]["pass"], false);
            assert_eq!(out["checks"][5]["name"], "axial limit");
        }
    }
}

#[test]
fn uniaxial_section_at_high_compression() {
    let mut section = house();
    section["column"] = Value::Null;
    for (my, mz) in [(10e6, 0.), (0., -10e6)] {
        let out = check(&section, 700000., my, mz);
        let row = out["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == "strain compatibility")
            .unwrap();
        // Midpoint fibre reference in tools/independent/sections.py.
        assert!((row["utilisation"].as_f64().unwrap() - 1.125046).abs() < 0.001);
        assert_eq!(out["pass"], false);
    }
}
