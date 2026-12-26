// A beam with bars on one face under a tension close to what it can hold without a moment.
// Issue 12. The references come from an independent equilibrium: plane sections, parabola-rectangle concrete
// without tension and without the part that the bars displace, elastic-plastic bars, 600 chords parallel to the neutral axis and 2,880 directions.
use aich_codecheck::{check, Check, Input};
use serde_json::{json, Value};

/// N in kN, moments in kN m, then the use and the multiples between which the moments are in equilibrium.
type Case = ([f64; 3], f64, Option<[f64; 2]>);
const CASES: [Case; 5] = [
    ([-10.880, -0.121, -0.968], 0.0634161, None),
    (
        [-12.637, -0.045667, -1.124766],
        0.1483238,
        Some([0.0316729, 6.742008]),
    ),
    (
        [-13.981, -0.655, -1.317],
        0.2499634,
        Some([0.2499634, 12.201785]),
    ),
    ([-15.402, -0.020, -0.700], f64::MAX, None),
    (
        [-13.981, -0.131, -0.263],
        1.2497479,
        Some([1.2497479, 61.107377]),
    ),
];

/// `face` 1 puts the bars at the top and -1 at the bottom.
fn section(face: f64, [n, my, mz]: [f64; 3]) -> Check {
    let input: Value = json!({
        "member": {"code": "concrete", "b": 200, "h": 300, "d": 265.73, "fck": 25, "fyk": 500,
            "bars": [[-65.73, face * 115.73, 265.7], [65.73, face * 115.73, 265.7]],
            "links": {"area_per_mm": 0.16, "cot": 2.5}},
        "actions": [{"n": n * 1e3, "my": my * 1e6, "mz": mz * 1e6}],
        "annex": {"alpha_cc": 0.85}});
    let input: Input = serde_json::from_value(input).unwrap();
    let checks = check(&input).unwrap().checks;
    let mut found = checks
        .into_iter()
        .filter(|c| c.name == "strain compatibility");
    found.next().unwrap()
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual / expected - 1.).abs() < tolerance,
        "{actual} versus {expected}"
    );
}

#[test]
fn both_limits() {
    for (load, utilisation, limits) in CASES {
        let row = section(1., load);
        println!("{load:?}: {} {:?}", row.utilisation, row.values);
        assert_eq!(row.pass, utilisation <= 1.);
        near(row.utilisation, utilisation, 2e-4);
        let Some([least, most]) = limits else {
            assert_eq!(row.clause, "EN1992-1-1 3.1.7 / 6.1");
            assert!(!row.values.contains_key("least"));
            continue;
        };
        assert_eq!(row.clause, "EN1992-1-1 3.1.7(1) / 6.1");
        // Close to zero the near limit is a small difference of large forces.
        assert!((row.values["least"] - least).abs() < 3e-4);
        near(row.values["most"], most, 1e-4);
    }
}

#[test]
fn turned_round() {
    for ([n, my, mz], ..) in CASES {
        let [top, bottom] = [section(1., [n, my, mz]), section(-1., [n, -my, -mz])];
        assert_eq!(top.clause, bottom.clause);
        near(top.utilisation, bottom.utilisation, 1e-12);
    }
}

/// Scaled moments fail below the near limit, pass between the limits and fail beyond the far one.
#[test]
fn proportional_moments() {
    let [n, my, mz] = [-13.981, -0.131, -0.263];
    let at = |factor: f64| section(1., [n, my * factor, mz * factor]);
    for (factor, pass) in [
        (0.01, false),
        (1.24, false),
        (1.26, true),
        (10., true),
        (60., true),
        (61.5, false),
    ] {
        assert_eq!(at(factor).pass, pass, "{factor}");
    }
    near(at(0.01).utilisation, 124.97, 1e-3);
}
