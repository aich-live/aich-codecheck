// Full reports are hashed in their canonical serialization order.
// Independent numerical checks use the worked examples.
use aich_codecheck::{check, json, Input};
const CASES: [&str; 3] = [
    include_str!("../docs/examples/steel.json"),
    include_str!("../docs/examples/timber.json"),
    include_str!("../docs/examples/concrete.json"),
];
#[test]
fn examples() {
    for (case, expected) in CASES
        .iter()
        .zip([0.5, 13. / 24., 120000. / (405. * 500. / 1.15)])
    {
        let model = serde_json::from_str(case).unwrap();
        let report = check(&model).unwrap();
        println!(
            "{} {}",
            report.checks[report.governing].name, report.utilisation
        );
        assert!((report.utilisation - expected).abs() < 1e-10);
    }
}
#[test]
fn digests() {
    let hashes = CASES.map(|case| {
        json(case)
            .unwrap()
            .bytes()
            .fold(14695981039346656037u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(1099511628211)
            })
    });
    assert_eq!(
        hashes,
        [
            6269912527514031362,
            16558294105353715081,
            7144544301366408496
        ]
    );
}
#[test]
fn increasing_moment() {
    for case in CASES {
        let mut model: Input = serde_json::from_str(case).unwrap();
        let mut previous = 0.;
        for i in 0..80 {
            model.actions[0].my = f64::from(i) * 3000000.;
            let u = check(&model).unwrap().utilisation;
            assert!(u >= previous);
            previous = u;
        }
    }
}
#[test]
fn proportional_demands() {
    for case in CASES {
        let mut model: Input = serde_json::from_str(case).unwrap();
        let mut previous = 0.;
        for i in 0..100 {
            let factor = f64::from(i) / 40.;
            let a = &mut model.actions[0];
            a.vz = 120000. * factor;
            a.my = 20000000. * factor;
            a.mz = 5000000. * factor;
            let u = check(&model).unwrap().utilisation;
            assert!(u >= previous);
            previous = u;
        }
    }
}
