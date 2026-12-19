// Independent calculations for shell, column and lateral buckling.
// All actions use N and mm.
use aich_codecheck::{check, Report};
use serde_json::{json, Value};
use std::f64::consts::PI;

fn example(name: &str) -> Value {
    let file = std::fs::read_to_string(format!("docs/examples/{name}.json")).unwrap();
    serde_json::from_str(&file).unwrap()
}

fn run(v: &Value) -> Report {
    check(&serde_json::from_value(v.clone()).unwrap()).unwrap()
}

fn value(report: &Report, name: &str, key: &str) -> f64 {
    report
        .checks
        .iter()
        .find(|r| r.name == name)
        .unwrap()
        .values[key]
}

#[test]
fn shells() {
    for (d, t, q) in [(168.3_f64, 2., 16.), (101.6, 1.2, 40.)] {
        let mut v = example("steel");
        let area = PI * t * (d - t);
        let inertia = PI / 64. * (d.powi(4) - (d - 2. * t).powi(4));
        let w = 2. * inertia / d;
        let m = &mut v["member"];
        m["shape"] = json!({"Chs":{"dt":d/t}});
        m["area"] = json!(area);
        m["iy"] = json!(inertia);
        m["iz"] = json!(inertia);
        m["wy"] = json!(w);
        m["wz"] = json!(w);
        m["fy"] = json!(355);
        m["method"] = json!({"A":{"cmy":1,"cmz":1,"cmlt":1}});
        if q == 40. {
            m["quality"] = json!("A");
        }
        v["actions"] = json!([{"n":40000,"my":1000000}]);
        let out = run(&v);
        let rt = (d - t) / (2. * t);
        let alpha = 0.62 / (1. + 1.91 * (rt / (q * q)).powf(0.72));
        let lambda = (355. * rt / 76230.).sqrt();
        let chi = 1. - 0.6 * (lambda - 0.2) / ((2.5 * alpha).sqrt() - 0.2);
        let stress = (40000. / area + 1e6 / w) * 1.1 / (chi * 355.);
        assert!((value(&out, "shell", "chi_w") - chi).abs() < 1e-10);
        let row = out.checks.iter().find(|r| r.name == "shell").unwrap();
        assert!((row.utilisation - stress).abs() < 1e-10);
        assert!(out.utilisation > stress);
        let euler = PI.powi(2) * 210000. * inertia / 3000_f64.powi(2);
        let expected = (area * chi * 355. / euler).sqrt();
        assert!((value(&out, "flexural", "lambda_y") - expected).abs() < 1e-10);
        let u = out.utilisation;
        println!("D={d} chi={chi} shell={stress} utilisation={u}");
    }
}

#[test]
fn column() {
    let mut v = example("concrete");
    v["actions"] = json!([{"n":900000,"my":60000000,"mz":20000000}]);
    v["member"]["column"] = json!({"lengths":[6000,4000],"rm":1,"dz":250});
    assert!(serde_json::from_value::<aich_codecheck::Input>(v.clone()).is_err());
    for creep in [0., 2.] {
        v["member"]["column"]["creep"] = json!(creep);
        let out = run(&v);
        let total = value(&out, "curvature y", "total");
        let u = out.utilisation;
        let mut section = v.clone();
        section["member"]["column"] = Value::Null;
        let y = 60e6 + value(&out, "curvature y", "second");
        let z = 20e6 + value(&out, "curvature z", "second");
        let mut trial = |my: f64, mz: f64| {
            section["actions"] = json!([{"n":900000,"my":my,"mz":mz}]);
            run(&section).utilisation
        };
        let expected = trial(y + 13.5e6, z).max(trial(y, z + 9e6));
        assert!((u - expected).abs() < 1e-12);
        let both = trial(y + 13.5e6, z + 9e6);
        assert!(both > 0.5258136552049595);
        if creep == 2. {
            assert!(both > 0.5509499023170771);
        }
        println!("creep={creep} total={total} utilisation={u}");
    }
    let out = run(&v);
    v["member"]["column"]["creep"] = json!(0);
    assert!(out.utilisation > run(&v).utilisation);
    let beta = 0.5 - 6000. * 12_f64.sqrt() / 500. / 150.;
    let e2 = 6000_f64.powi(2) / 10. * (1. + 2. * beta) / (460. * 0.45 * 450.);
    let ei = value(&out, "curvature y", "ei");
    assert!((value(&out, "curvature y", "total") - 60e6 - 9e5 * (ei + e2)).abs() < 1e-6);
}

#[test]
fn lateral() {
    let mut v = example("steel");
    v["actions"] = json!([{"my":50000000,"n":50000}]);
    let mut data =
        json!({"length":6000,"it":200000,"iw":1.2e11,"kw":1,"k":0.7,"load":"UniformMoment"});
    for old in [true, false] {
        if !old {
            data.as_object_mut().unwrap().remove("k");
            data.as_object_mut().unwrap().remove("kw");
        }
        v["member"]["lateral"] = json!({"General":{"alpha":0.34,"critical":{"Computed":data}}});
        let out = run(&v);
        let mcr = value(&out, "lateral", "mcr");
        let k = if old { 0.7 } else { 1. };
        let p = 210000. * 4e6 * (PI / 6000.).powi(2);
        let expected = (p * (p * 30000. + 81000. * 2e5)).sqrt() / k;
        assert!((mcr / expected - 1.).abs() < 1e-12);
        assert_eq!(out.pass, old);
        println!("old={old} mcr={mcr} utilisation={}", out.utilisation);
    }
    let base = value(&run(&v), "lateral", "mcr");
    for quarter in [30, 20, 10] {
        v["actions"] = json!([{},{"my":quarter},{"my":40},{"my":quarter},{}]);
        for (load, c1) in [
            (json!({"Stations":{"zg":0,"c2":0.454}}), 1.),
            (json!({"C1":{"factor":1.348,"zg":0,"c2":0.63}}), 1.348),
        ] {
            v["member"]["lateral"]["General"]["critical"]["Computed"]["load"] = load;
            let found = value(&run(&v), "lateral", "mcr");
            assert!((found / base - c1).abs() < 1e-12);
        }
    }
}

#[test]
fn physical_height_and_reverse_moment() {
    let mut v = example("concrete");
    v["actions"] = json!([{"n":900000,"my":-60000000}]);
    for (height, ei) in [(3000, 15.), (6250, 12.), (12000, 10.)] {
        v["member"]["column"] =
            json!({"lengths":[6000,4000],"rm":1,"dz":250,"creep":2,"height":height});
        let out = run(&v);
        let mut section = v.clone();
        section["member"]["column"] = Value::Null;
        let my = 60e6 + value(&out, "curvature y", "second");
        let mz = value(&out, "curvature z", "second");
        section["actions"] = json!([{"n":900000,"my":my + 9e5 * ei,"mz":mz}]);
        let trial_y = run(&section).utilisation;
        section["actions"] = json!([{"n":900000,"my":my,"mz":mz + 18e6}]);
        let trial_z = run(&section).utilisation;
        assert!((out.utilisation - trial_y.max(trial_z)).abs() < 1e-12);
        let selected = if trial_y >= trial_z { ei } else { 0. };
        assert!((value(&out, "curvature y", "ei") - selected).abs() < 1e-10);

        // Keep the direct height check with a short orthogonal length and its minimum supplied.
        let mut direct = v.clone();
        direct["actions"][0]["mz"] = json!(18e6);
        direct["member"]["column"]["lengths"][1] = json!(100);
        let out = run(&direct);
        let y = |key| value(&out, "curvature y", key);
        assert!((y("ei") - ei).abs() < 1e-10);
        assert!((y("total") - y("second") - 60e6 - 9e5 * ei).abs() < 1e-6);
    }
}

fn beam() -> Value {
    let mut v = example("steel");
    v["actions"] = json!([{},{"my":30},{"my":40},{"my":30},{}]);
    let data = json!({"length":6000,"it":200000,"iw":1.2e11});
    v["member"]["lateral"] = json!({"General":{"alpha":0.34,"critical":{"Computed":data}}});
    v
}

#[test]
fn missing_load() {
    assert!(serde_json::from_value::<aich_codecheck::Input>(beam()).is_err());
}

#[test]
fn load_height() {
    let mut v = beam();
    let mut mcr = |load| {
        v["member"]["lateral"]["General"]["critical"]["Computed"]["load"] = load;
        value(&run(&v), "lateral", "mcr")
    };
    for z in [-100, 0, 100] {
        let udl = mcr(json!({"Distributed":z}));
        let explicit = mcr(json!({"C1":{"factor":1.127,"zg":z,"c2":0.454}}));
        let sampled = mcr(json!({"Stations":{"zg":z,"c2":0.454}}));
        assert!((explicit / udl - 1.).abs() < 1e-12);
        assert!((udl / sampled - 1.127).abs() < 1e-12);
    }
}

#[test]
fn factor_limits() {
    for (factor, k, valid) in [(2.57, 1., true), (2.571, 1., false), (1.01, 0.9, false)] {
        let mut v = beam();
        let data = &mut v["member"]["lateral"]["General"]["critical"]["Computed"];
        data["load"] = json!({"C1":{"factor":factor,"zg":0,"c2":0}});
        data["k"] = json!(k);
        assert_eq!(check(&serde_json::from_value(v).unwrap()).is_ok(), valid);
    }
}
