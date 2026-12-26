// End moments with imperfections: M02 = M + N ei and M01 = rm M + N ei, or |rm| M + N ei alone.
// Published numbers, the far end in double curvature and sweeps over rising moments. N, mm.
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

#[test]
fn far_end_in_double_curvature() {
    // 400 x 400 mm with 1 % steel, l0 = 6 m and M = 89.6 and -89.6 kNm at the ends. The trial with
    // the imperfection in the other plane governs. M02 = 89.6, M0e = 35.84 and M2 = 70.45 kNm here.
    // The far end carries 89.6 + 70.45/2 = 124.83 kNm as in Concise Eurocode 2 for Bridges,
    // Figure 5.8. A signed M01 would leave 35.84 + 70.45 = 106.29 kNm and a utilisation of 0.935.
    let bars: Vec<[f64; 3]> = [[-1., -1.], [1., -1.], [-1., 1.], [1., 1.]]
        .map(|[x, y]| [150. * x, 150. * y, 400.])
        .to_vec();
    let member = json!({"code":"concrete","b":400,"h":400,"d":350,"fck":30,"fyk":500,"bars":bars,
        "column":{"lengths":[6000,6000],"creep":0,"rm":-1,"dz":350,"factor_a":0.7}});
    let out = check(&member, &json!({"n":2.24e6,"my":89.6e6}));
    assert_eq!(get(&out, "curvature y", "ei"), 0.);
    let second = get(&out, "curvature y", "second");
    assert!((second - 70.453e6).abs() < 1e3);
    assert!((get(&out, "curvature y", "total") - 89.6e6 - second / 2.).abs() < 1e-3);
    assert!((out["utilisation"].as_f64().unwrap() - 1.013).abs() < 0.0005);
    assert_eq!(out["pass"], false);
}

#[test]
fn far_end_with_adverse_imperfection() {
    // How to Design Concrete Structures using Eurocode 2 (2018), p. 41 and Figure 4. 900 x 250 mm,
    // 2700 kN, M = 121.5 and -121.5 kNm. N ei = 2700 x 4.1/400 = 27.675 kNm bends the far end
    // further: 121.5 + 27.675 = 149.175 kNm plus half of M2 = 85.557 kNm gives 191.95 kNm.
    // Against the far end moment, N ei would leave 93.825 + 42.78 = 136.60 kNm there.
    let bars = [[-400, -75], [400, -75], [-400, 75], [400, 75]].map(|[x, y]| json!([x, y, 804.2]));
    let member = json!({"code":"concrete","b":900,"h":250,"d":200,"fck":30,"fyk":500,"bars":bars,
        "column":{"lengths":[4100,2700],"creep":0,"rm":-1,"dz":850,"factor_a":0.7}});
    let out = check(&member, &json!({"n":2.7e6,"my":121.5e6,"mz":-5.4e6}));
    let [ei, second, total] = ["ei", "second", "total"].map(|key| get(&out, "curvature y", key));
    assert_eq!(ei, 10.25);
    assert!((second - 85.557e6).abs() < 1e3);
    assert!((total - 149.175e6 - second / 2.).abs() < 1e-3);
    assert!((out["utilisation"].as_f64().unwrap() - 1.0117).abs() < 0.0005);
    assert_eq!(out["pass"], false);
}

#[test]
fn far_end_of_a_wall() {
    // double-curvature.json: 200 mm, l0 = 3.8 m, 2000 kN at 40 mm. M = 80 and N l0/400 = 19 kNm.
    // The minimum N x 20 mm = 40 kNm governs M0e, and M2 = 82.903 kNm. At rm = -1 the far end has
    // 80 + 19 + 82.9/2 = 140.45 kNm, above M0e + M2 = 122.90 kNm.
    let input: Value =
        serde_json::from_str(include_str!("../docs/examples/double-curvature.json")).unwrap();
    let run = |rm: f64| {
        let mut member = input["member"].clone();
        member["design"]["reinforced"]["rm"] = json!(rm);
        check(&member, &input["actions"][0])
    };
    let out = run(-1.);
    let [second, total] = ["second", "total"].map(|key| get(&out, "curvature y", key));
    assert!((second - 82.903e6).abs() < 1e3);
    assert!((total - 99e6 - second / 2.).abs() < 1e-3);
    assert!((out["utilisation"].as_f64().unwrap() - 1.082).abs() < 0.0005);
    assert_eq!(out["pass"], false);
    // At rm = -0.1 mid-height governs: M01 = 11 kNm and M0e = 0.6 x 99 + 0.4 x 11 = 63.8 kNm.
    let out = run(-0.1);
    let [second, total] = ["second", "total"].map(|key| get(&out, "curvature y", key));
    assert!((total - 63.8e6 - second).abs() < 1e-3);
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
