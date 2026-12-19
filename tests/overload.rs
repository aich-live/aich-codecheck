// Regression cases for discontinuous section resistance and unstable members.
// Hollow profiles use nominal dimensions with sharp corners for the square.
use aich_codecheck::{check, Input};
use serde_json::json;
use std::f64::consts::PI;

#[test]
fn bar_crossing() {
    for my in [-5.5e6, -5.585e6, -5.586e6] {
        let input = serde_json::from_value(json!({
            "member":{"code":"concrete","b":300,"h":300,"d":270,"fck":25,"fyk":500,
                "bars":[[-120,-120,225],[120,-120,225],[-120,120,225],[120,120,225]]},
            "actions":[{"n":220492,"my":my,"mz":2.158e7}]
        }))
        .unwrap();
        let report = check(&input).unwrap();
        let row = report
            .checks
            .iter()
            .find(|r| r.name == "strain compatibility")
            .unwrap();
        assert!((0.30..0.32).contains(&row.utilisation));
    }
}

fn tube(round: bool, d: f64, t: f64, length: f64, n: f64) -> Input {
    let inner = d - 2. * t;
    let area = (d * d - inner * inner) * if round { PI / 4. } else { 1. };
    let i = (d.powi(4) - inner.powi(4)) * if round { PI / 64. } else { 1. / 12. };
    let shape = if round {
        json!({"Chs":{"dt":d/t}})
    } else {
        json!({"Rhs":{"flange":inner/t,"web":inner/t}})
    };
    let method = if round { "A" } else { "B" };
    serde_json::from_value(json!({
        "member":{"code":"steel","shape":shape,"area":area,"iy":i,"iz":i,
            "wy":2.*i/d,"wz":2.*i/d,"avy":area/2.,"avz":area/2.,"fy":235,
            "lengths":[length,length],"alpha":[0.34,0.34],
            "lateral":{"General":{"alpha":0.34,"critical":{"Input":1e7}}},
            "method":{(method):{"cmy":1,"cmz":1,"cmlt":1}}},
        "actions":[{"n":n,"my":100000}]
    }))
    .unwrap()
}

fn fails(input: &Input) {
    let report = check(input).unwrap();
    assert!(!report.pass && report.utilisation >= 1.);
    assert!(report
        .checks
        .iter()
        .any(|r| r.name == "flexural" && r.utilisation >= 1.));
}

#[test]
fn supercritical_chs() {
    fails(&tube(true, 48.3, 3., 2700., 40000.));
}

#[test]
fn negative_cross_factor() {
    let mut input = tube(false, 25., 2., 3000., 100000.);
    input.actions[0].my = 0.;
    fails(&input);
}

fn random(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 11) as f64 / (1_u64 << 53) as f64
}

#[test]
fn steel_overload_sweep() {
    let mut seed = 271828;
    let mut min = f64::MAX;
    for j in 0..5000 {
        let t = 2. + 4. * random(&mut seed);
        let d = t * (10. + 20. * random(&mut seed));
        let length = 1500. + 4500. * random(&mut seed);
        let mut input = tube(j % 2 == 0, d, t, length, 1.);
        let report = check(&input).unwrap();
        let row = report.checks.iter().find(|r| r.name == "flexural").unwrap();
        let nb = row.values["ny"].min(row.values["nz"]);
        input.actions[0].n = nb * (1. + 60. * random(&mut seed));
        input.actions[0].mz = 1e6 * random(&mut seed);
        let result = check(&input).unwrap();
        assert!(!result.pass && result.utilisation >= 1.);
        min = min.min(result.utilisation);
    }
    println!("5000 steel overloads, minimum utilisation {min}");
}
