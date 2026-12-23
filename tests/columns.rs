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
    // N ei is 24 kNm and the 20 mm minimum is a uniform 48 kNm. At 60 kNm and rm = 0.5 the end
    // moments are 84 and 54 kNm, so M0e = 0.6 x 84 + 0.4 x 54 = 72 kNm with the imperfection
    // and 0.8 x 60 = 48 kNm without it. At 15 kNm the minimum exceeds 0.6 x 39 + 0.4 x 31.5.
    let mut member = column();
    member["column"]["rm"] = json!(0.5);
    for (my, without, with) in [(15e6, 12e6, 48e6), (60e6, 48e6, 72e6)] {
        let out = check(&member, 2.4e6, my, 0.);
        for (index, without, with) in [(3, without, with), (4, 0., 48e6)] {
            let row = &out["checks"][index]["values"];
            let second = row["second"].as_f64().unwrap();
            let total = row["total"].as_f64().unwrap();
            let first = if row["ei"] == 0. { without } else { with };
            assert!((total - first - second).abs() < 1e-6);
        }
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

#[test]
fn imperfection_keeps_second_order_moments() {
    // EN 1992-1-1 5.8.3.1(1) takes C = 1.7 - 1 here. The declared rm of -1 gives a limit of
    // 77.3 above lambda = 69.3, which omits second-order moments in both planes.
    let text = include_str!("../docs/examples/column.json");
    let out: Value = serde_json::from_str(&aich_codecheck::json(text).unwrap()).unwrap();
    for index in [3, 4] {
        // The trial has its imperfection in one plane. The rule holds in the other plane too.
        let row = &out["checks"][index]["values"];
        assert!((row["limit"].as_f64().unwrap() - 20.05).abs() < 0.01);
        // N l0^2/10 Kr Kphi fyd/(0.45 d Es) with Kr = 0.838125 and Kphi = 1.00812.
        assert!((row["second"].as_f64().unwrap() - 13.853e6).abs() < 5e3);
    }
    assert_eq!(out["pass"], false);
}

#[test]
fn end_moment_ratio_by_plane() {
    // N ei uses 20 mm at 8 m, 13.3 mm with the height reduction and 6.75 mm at 2.7 m.
    let n = 4e5;
    for (length, height, ei, eccentricity, imperfect) in [
        (8000, None, 20., [19., 21.], [true, false]),
        (8000, None, 20., [21., 0.], [false, true]),
        (8000, Some(9000), 40. / 3., [13., 15.], [true, false]),
        // The 20 mm minimum governs up to 13.25 mm.
        (2700, None, 6.75, [13., 14.], [true, false]),
    ] {
        let mut member = column();
        member["column"]["lengths"] = json!([length, length]);
        member["column"]["height"] = json!(height);
        let [y, z] = eccentricity.map(|e| e * n);
        let uniform = check(&member, n, y, z);
        member["column"]["rm"] = json!(0);
        let out = check(&member, n, y, z);
        for (plane, mainly) in imperfect.into_iter().enumerate() {
            let limit = |v: &Value| v["checks"][3 + plane]["values"]["limit"].as_f64().unwrap();
            // With rm = 0 the smaller end keeps only the imperfection.
            let end = ei / (eccentricity[plane] + ei);
            let expected = if mainly { 1. } else { (1.7 - end) / 0.7 };
            let ratio = limit(&out) / limit(&uniform);
            assert!((ratio - expected).abs() < 1e-12, "{length} {plane} {ratio}");
        }
    }
}

#[test]
fn imperfection_moment_is_not_reduced() {
    // Plane z has no applied moment, so rm = -1 cannot reduce 350 kN x 20 mm = 7 kNm.
    // Plane y has 1 kNm at one end and -1 kNm at the other. M0e is 0.4 kNm.
    let text = include_str!("../docs/examples/column.json");
    let out: Value = serde_json::from_str(&aich_codecheck::json(text).unwrap()).unwrap();
    for (index, first) in [(3, 0.4e6), (4, 7e6)] {
        let total = out["checks"][index]["values"]["total"].as_f64().unwrap();
        assert!((total - first - 13.853e6).abs() < 5e3);
    }
}
