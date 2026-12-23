// End moments with imperfections: M02 = M + N ei and M01 = rm M + N ei.
// Published numbers and sweeps over rising first-order moments. N, mm.
use serde_json::{json, Value};

fn check(member: &Value, action: &Value) -> Value {
    let input = json!({"member":member,"actions":[action]});
    serde_json::from_str(&aich_codecheck::json(&input.to_string()).unwrap()).unwrap()
}

fn column(b: f64, area: f64, lengths: [f64; 2], rm: f64) -> Value {
    let x = b / 2. - 35.;
    json!({"code":"concrete","b":b,"h":b,"d":b - 35.,"fck":30,"fyk":500,
        "bars":[[-x,-x,area],[x,-x,area],[-x,x,area],[x,x,area]],
        "column":{"lengths":lengths,"creep":1,"rm":rm,"dz":b - 35.}})
}

fn get(out: &Value, name: &str, key: &str) -> f64 {
    let rows = out["checks"].as_array().unwrap();
    let row = rows.iter().find(|r| r["name"] == name).unwrap();
    row["values"][key].as_f64().unwrap()
}

#[test]
fn concrete_centre_ratio() {
    // Concrete Centre column lecture, slides 20-21: 1620 kN, ei = 2290/400 mm and end moments of
    // 38.5 and -38.5 kNm give M02 = 47.8 and M01 = -29.2 kNm, so C = 1.7 + 29.2/47.8 = 2.31.
    let action = json!({"n":1.62e6,"my":38.5e6});
    let double = check(&column(300., 491., [2290.; 2], -1.), &action);
    let uniform = check(&column(300., 491., [2290.; 2], 1.), &action);
    let limit = |out: &Value| get(out, "curvature y", "limit");
    assert!((0.7 * limit(&double) / limit(&uniform) - 2.31).abs() < 0.005);
}

#[test]
fn imperfection_at_both_ends() {
    // N ei = 200 kN x 17.5 mm = 3.5 kNm and M = 6 kNm with rm = -0.5. The end moments are
    // 9.5 and 0.5 kNm. M0e = 0.6 x 9.5 + 0.4 x 0.5 = 5.9 kNm, above the 4 kNm minimum.
    let out = check(
        &column(200., 113.1, [7000., 500.], -0.5),
        &json!({"n":2e5,"my":6e6}),
    );
    assert_eq!(get(&out, "curvature y", "ei"), 17.5);
    let second = get(&out, "curvature y", "second");
    assert!(second > 0.);
    assert!((get(&out, "curvature y", "total") - second - 5.9e6).abs() < 1e-3);
}

/// Utilisation may fall as M rises only where the slenderness limit drops a second-order moment.
fn rising(label: &str, curves: &[&str], run: impl Fn(f64) -> Value) {
    let mut before: Option<Value> = None;
    for step in 0..=120 {
        let out = run(f64::from(step) * 0.5 + 0.001);
        if let Some(old) = &before {
            let dropped = curves
                .iter()
                .any(|c| get(old, c, "second") > 0. && get(&out, c, "second") == 0.);
            let [u, v] = [old, &out].map(|r| r["utilisation"].as_f64().unwrap());
            assert!(dropped || v >= u * (1. - 1e-9), "{label} {step} {u} {v}");
        }
        before = Some(out);
    }
}

#[test]
fn utilisation_rises_with_moment() {
    for rm in [-1., -0.5, 0., 0.5, 1.] {
        for length in [2000., 4000., 7000., 9000.] {
            for n in [1e5, 2.5e5, 4e5] {
                let member = column(200., 201., [length, 3000.], rm);
                let label = format!("column {rm} {length} {n}");
                rising(&label, &["curvature y", "curvature z"], |e| {
                    check(&member, &json!({"n":n,"my":n * e}))
                });
                let wall = json!({"code":"wall","t":200,"l0":length,"design":{"reinforced":{
                    "fck":30,"fyk":500,"d":165,"vertical":1000,"horizontal":400,"creep":1,"rm":rm}}});
                rising(&format!("wall {rm} {length} {n}"), &["curvature y"], |e| {
                    check(&wall, &json!({"wall":{"n":n,"e":e}}))
                });
            }
        }
    }
}
