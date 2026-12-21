// S275 circular shells with BC1/BC2 restraints.
// See docs/validation.md for independent stresses and interaction values.
use aich_codecheck::{check, Report};
use serde_json::{json, Value};
use std::f64::consts::PI;

fn tube(d: f64, t: f64, action: Value) -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../docs/examples/steel.json")).unwrap();
    let area = PI * t * (d - t);
    let i = PI * (d.powi(4) - (d - 2. * t).powi(4)) / 64.;
    v["member"] = json!({
        "code":"steel","shape":{"Chs":{"dt":d/t}},"shell":{"d":d,"t":t,"length":3000},
        "area":area,"iy":i,"iz":i,"wy":2.*i/d,"wz":2.*i/d,"avy":area/2.,"avz":area/2.,
        "fy":275,"lengths":[3000,3000],"alpha":[0.21,0.21],"lateral":"Restrained",
        "method":{"A":{"cmy":1,"cmz":1,"cmlt":1}}
    });
    v["actions"] = json!([action]);
    v
}

fn run(v: Value) -> Report {
    check(&serde_json::from_value(v).unwrap()).unwrap()
}

fn close(value: f64, expected: f64) {
    assert!((value - expected).abs() < 1e-6, "{value} != {expected}");
}

#[test]
fn s275_examples() {
    for (d, t, critical, rd, shear, torque, combined) in [
        (
            101.6,
            1.2,
            194.03299923,
            83.47953465,
            0.63297294,
            0.31522557,
            1.16797390,
        ),
        (
            168.3,
            2.,
            248.37663283,
            96.15090749,
            0.19906939,
            0.05985249,
            0.08978205,
        ),
    ] {
        for (action, name, expected) in [
            (json!({"vy":6000,"vz":-8000}), "shell shear", shear),
            (json!({"t":-500000}), "shell shear", torque),
            (
                json!({"vz":10000,"t":500000,"my":1e6}),
                "shell interaction",
                combined,
            ),
        ] {
            let report = run(tube(d, t, action));
            let row = |name: &str| report.checks.iter().find(|c| c.name == name).unwrap();
            close(row("shell shear").values["tau_cr"], critical);
            close(row("shell shear").values["tau_rd"], rd);
            close(row(name).utilisation, expected);
        }
    }
}

#[test]
fn monotonic_loads_and_wall() {
    for (d, t) in [(101.6, 1.2), (168.3, 2.)] {
        let mut previous = [0., 0., f64::MAX];
        for i in 0..=40 {
            let f = f64::from(i) / 40.;
            let cases = [
                tube(d, t, json!({"vz":-40000.*f,"t":250000,"my":500000})),
                tube(d, t, json!({"vy":5000,"t":-4000000.*f,"my":500000})),
                tube(
                    d,
                    t * (0.5 + 0.5 * f),
                    json!({"vy":10000,"t":500000,"my":1e6}),
                ),
            ];
            let next = cases.map(|v| run(v).utilisation);
            assert!(next[0] >= previous[0] && next[1] >= previous[1] && next[2] <= previous[2]);
            previous = next;
        }
    }
}

#[test]
fn quality_and_tension() {
    let mut previous = 0.;
    for quality in ["C", "B", "A"] {
        let mut v = tube(168.3, 2., json!({"n":-10000,"vy":10000}));
        v["member"]["quality"] = json!(quality);
        let report = run(v);
        let row = |name: &str| report.checks.iter().find(|c| c.name == name).unwrap();
        let shear = row("shell shear");
        assert!(shear.values["tau_rd"] > previous);
        previous = shear.values["tau_rd"];
        let combined = row("shell interaction");
        close(
            combined.utilisation,
            shear.utilisation.powf(combined.values["k_tau"]),
        );
    }
}

#[test]
fn nominal_geometry_required() {
    for field in ["d", "t", "length"] {
        let mut v = tube(101.6, 1.2, json!({"vy":1000}));
        v["member"]["shell"].as_object_mut().unwrap().remove(field);
        assert!(aich_codecheck::json(&v.to_string()).is_err());
        v["member"]["shell"][field] = json!(0);
        assert!(aich_codecheck::json(&v.to_string()).is_err());
    }
    let mut v = tube(101.6, 1.2, json!({"vy":1000}));
    v["member"]["shell"]["d"] = json!(103);
    assert!(aich_codecheck::json(&v.to_string()).is_err());
}

#[test]
fn classical_torsion() {
    // NASA SP-8007 (1968) §4.2.4 (26), theoretical curve with gamma = 1.
    let r: f64 = 83.15;
    let nasa = 0.747 * 210000. / (r / 2.).powf(1.25) / (3000. / r).sqrt();
    let report = run(tube(168.3, 2., json!({"t":500000})));
    let shear = report
        .checks
        .iter()
        .find(|c| c.name == "shell shear")
        .unwrap();
    close(nasa, 247.38312630);
    close(shear.values["tau_cr"] / nasa, 0.75 / 0.747);
}

#[test]
fn nominal_shell_refuses_a_bending_modulus_off_the_tube() {
    let mut v = tube(168.3, 2., json!({"vy":10000,"mz":1000000}));
    let w = v["member"]["wz"].as_f64().unwrap();
    v["member"]["wy"] = json!(1.009 * w);
    v["member"]["wz"] = json!(1.018 * w);
    assert!(check(&serde_json::from_value(v).unwrap()).is_err());
}
