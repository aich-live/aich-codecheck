// Published pieces and strips. Sources are listed in docs/masonry-wind.md.
use super::input::{near, row, run};
use aich_codecheck::Report;
use serde_json::{json, Value};

struct Published {
    member: Value,
    force: [f64; 3],
    service: f64,
    e: f64,
    lc: f64,
}

/// The published joint is the one at the base, so nearly all of the force comes from above.
fn piece(p: &Published) -> Report {
    let ([v, arm, n], length) = (p.force, p.member["length"].as_f64().unwrap());
    run(
        &json!({"member":p.member,"actions":[{"masonry":{"n":[n,n,n],"e":[0,0,0],"beam":0,
        "wind":{"in_plane":{"v":v,"arm":arm,"m":0,"n":n,"n_max":n,"offset":0,
                "service":{"v":p.service,"n":n}},
            "facing":{"q":0,"width":length,"h":2600,"n_top":n - 1.,"weight":1,"e_top":0,
                "top":"tied","base":"pinned"}}}}]}),
    )
}

/// JRC wall W2, a brick wall, a calcium silicate wall and a 4 m wall with its opened joint.
fn pieces() -> [Published; 4] {
    let member = |t: u32, length: u32, fk: f64, fb: f64, gamma: f64, fvk0: f64, stiffness: f64| {
        json!({"code":"masonry","t":t,"length":length,"hef":2600,"modulus":stiffness * fk,
            "gamma_m":gamma,"gamma_v":gamma,"group":1,"fb":fb,"fk":fk,"fvk0":fvk0,
            "tested_friction":0.6})
    };
    let jaeger = Published {
        member: member(240, 2240, 3.94, 15., 1.7, 0.2, 1000.),
        force: [29610., 77.031e6 / 29610., 135182.],
        service: 29610. / 1.5,
        e: 570.,
        lc: 1650.,
    };
    let brick = Published {
        member: member(240, 3000, 4.7, 15., 1.5, 0.11, 1100.),
        force: [90000., 2625., 270000.],
        service: 60000.,
        e: 875.,
        lc: 1875.,
    };
    let block = Published {
        member: member(240, 2880, 12.9, 25., 1.5, 0.11, 1000.),
        force: [72470., 622e6 / 72470., 604000.],
        service: 72470. / 1.5,
        e: 1030.,
        // The handbook rounds e/l and prints 1210.
        lc: 1231.,
    };
    // The page takes a block of 2200 mm, 2 (L/2 - e), without a check of the opened edge.
    let page = Published {
        member: member(250, 4000, 3.7, 10.2, 1.7, 0.2, 1000.),
        force: [18000., 4000., 80000.],
        service: 12000.,
        e: 900.,
        lc: 3300.,
    };
    [jaeger, brick, block, page]
}

#[test]
fn published_pieces() {
    let all = pieces();
    for p in &all {
        let r = piece(p);
        let shear = &row(&r, "in-plane shear").values;
        near(shear["lc"], p.lc, 1.);
        // The published eccentricity gives the same length.
        near(
            shear["lc"],
            3. * (p.member["length"].as_f64().unwrap() / 2. - p.e),
            1.,
        );
    }
    // The slide takes the strength on the whole 2.24 m, 106.7 kN. The pressed 1.65 m give 78.4.
    let r = piece(&all[0]);
    let shear = &row(&r, "in-plane shear").values;
    near(shear["fvk"], 0.336, 0.001);
    near(
        shear["vrd"] * shear["c"] * 2240. / shear["lc"],
        106.7e3,
        400.,
    );
    near(shear["vrd"] * shear["c"], 78.41e3, 10.);
    near(
        row(&piece(&all[1]), "in-plane shear").values["strain"],
        1.4e-5,
        0.05e-5,
    );
}

#[test]
fn published_strip() {
    // A 175 mm wall under 0.96 kPa over 2.6 m: 0.81 kN m/m at mid-height when pinned.
    let v = json!({"member":{"code":"masonry","t":175,"length":1000,"hef":2600,"modulus":12900,
            "gamma_m":1.5 / 0.85,"gamma_v":1.5,"group":1,"fb":25,"fk":12.9,"fvk0":0,
            "tested_friction":0.6,"creep":0},
        "actions":[{"masonry":{"n":[9210,13760,18310],"e":[0,0,0],"beam":0,"wind":{
            "in_plane":{"v":0,"arm":0,"m":0,"n":18310,"n_max":18310,"offset":0},
            "facing":{"q":0.00096,"width":1000,"h":2600,"n_top":9210,"weight":9100,"e_top":0,
                "top":"tied","base":"pinned"}}}}]});
    let r = run(&v);
    let f = &row(&r, "facing wall").values;
    let x = f["height"] / 2600.;
    near(f["m"] / (4. * x * (1. - x)), 0.81e6, 0.005e6);
    // In the governing section the Annex G factor at the limit carries exactly the force.
    let e = f["limit"] / 175.;
    let u = (f["lambda"] - 0.063) / (0.73 - 1.17 * e);
    let carried = (1. - 2. * e) * (-u * u / 2.).exp() * 175e3 * 12.9 * 0.85 / 1.5;
    near(carried, f["n"], 1e-6 * f["n"]);
    near(
        row(&r, "facing wall").utilisation,
        f["m"] / (f["n"] * (f["limit"] - f["ei"])),
        1e-12,
    );
    // Friction alone holds the joint below the roof against 1.25 kN with 2.46 kN.
    let s = &row(&r, "sliding across").values;
    assert_eq!([s["height"], s["n"]], [2600., 9210.]);
    near(s["v"], 1.25e3, 5.);
    near(s["vrd"], 2.46e3, 5.);
}

#[test]
fn published_creep() {
    // A 115 mm wall with hef 1.95 m and a final creep coefficient of 1.5: 1 mm beside the 4 mm of h/450.
    let v = json!({"member":{"code":"masonry","t":115,"length":1000,"hef":1950,"modulus":7000,
            "gamma_m":1.7,"gamma_v":1.5,"group":1,"fb":20,"fk":7.31,"fvk0":0.2,
            "tested_friction":0.6,"creep":1.5},
        "actions":[{"masonry":{"n":[353e3,357e3,360e3],"e":[0,0,0],"beam":0,"wind":{
            "in_plane":{"v":0,"arm":0,"m":0,"n":360e3,"n_max":360e3,"offset":0},
            "facing":{"q":0,"width":1000,"h":1950,"n_top":353e3,"weight":7e3,"e_top":0,
                "top":"tied","base":"pinned"}}}}]});
    let r = run(&v);
    let f = &row(&r, "facing wall").values;
    near(f["ei"], 4., 0.5);
    near(f["ek"], 1., 0.2);
}
