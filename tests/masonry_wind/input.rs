// Requests for one wall piece under wind, built from a plain wall.
// A change names its group and field, for example facing.q.
use aich_codecheck::{check, json as report, Check, Report};
use serde_json::{json, Value};

/// A 150 mm wall of 18 kN/m³ without creep, 2.8 m high, with 8 kN/m from the roof and nothing else.
pub fn wall(length: f64) -> Value {
    let (n_top, weight) = (8. * length, 18e-6 * 150. * 2800. * length);
    let n = n_top + weight;
    json!({
        "member": {"code":"masonry","t":150,"length":length,"hef":2800,"modulus":2500,
            "gamma_m":2.7,"gamma_v":2.5,"group":1,"fb":5,"fk":2.5,"fvk0":0.2,
            "tested_friction":0.6,"creep":0},
        "actions": [{"masonry":{"n":[n,n,n],"e":[0,0,0],"beam":0,"wind":{
            "in_plane":{"v":0,"arm":2800,"m":0,"n":n,"n_max":n,"offset":0,
                "service":{"v":0,"n":n}},
            "facing":{"q":0,"width":length,"h":2800,"n_top":n_top,"weight":weight,"e_top":0,
                "top":"tied","base":"pinned"}}}}]
    })
}

pub fn set(v: &mut Value, changes: &[(&str, Value)]) {
    for (path, value) in changes {
        let (parent, key) = path.split_once('.').unwrap();
        let target = match parent {
            "member" => &mut v["member"],
            group => &mut v["actions"][0]["masonry"]["wind"][group],
        };
        target[key] = value.clone();
    }
}

/// The same piece with another force from the roof and thickness.
pub fn loaded(length: f64, roof: f64, t: f64) -> Value {
    let mut v = wall(length);
    let (n_top, weight) = (roof * length, 18e-6 * t * 2800. * length);
    set(
        &mut v,
        &[
            ("member.t", json!(t)),
            ("facing.n_top", json!(n_top)),
            ("facing.weight", json!(weight)),
            ("in_plane.n", json!(n_top + weight)),
            ("in_plane.n_max", json!(n_top + weight)),
            ("in_plane.service", json!({"v":0,"n":n_top + weight})),
        ],
    );
    v
}

pub fn push(mut v: Value, force: f64) -> Value {
    let n = v["actions"][0]["masonry"]["wind"]["in_plane"]["n"].clone();
    let service = json!({"v":force / 1.5,"n":n});
    set(
        &mut v,
        &[("in_plane.v", json!(force)), ("in_plane.service", service)],
    );
    v
}

pub fn blow(mut v: Value, q: f64, base: &str) -> Value {
    set(
        &mut v,
        &[("facing.q", json!(q)), ("facing.base", json!(base))],
    );
    v
}

pub fn run(v: &Value) -> Report {
    check(&serde_json::from_value(v.clone()).unwrap()).unwrap()
}

pub fn row<'a>(r: &'a Report, name: &str) -> &'a Check {
    r.checks.iter().find(|c| c.name == name).unwrap()
}

pub fn near(actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "{actual} versus {expected}"
    );
}

pub fn refused(v: &Value, reason: &str) {
    let err = report(&v.to_string()).unwrap_err();
    assert!(
        err.starts_with("not assessed") && err.contains(reason),
        "{err}"
    );
}
