// The same request from Rust types as from JSON.
use super::input::{blow, near, run, wall};
use aich_codecheck::{check, walls::*, Action, Input, Member};

fn wind() -> Wind {
    Wind {
        in_plane: InPlane {
            v: 0.,
            arm: 2800.,
            m: 0.,
            n: 15560.,
            n_max: 15560.,
            offset: 0.,
            service: Some(Service { v: 0., n: 15560. }),
        },
        facing: Facing {
            q: 0.00075,
            width: 1000.,
            h: 2800.,
            n_top: 8000.,
            weight: 7560.,
            e_top: 0.,
            top: Top::Tied,
            base: Base::Bears,
        },
    }
}

#[test]
fn typed_input() {
    let member = Masonry {
        t: 150.,
        length: 1000.,
        hef: 2800.,
        modulus: 2500.,
        gamma_m: 2.7,
        gamma_v: 2.5,
        group: 1,
        fb: 5.,
        fk: Some(2.5),
        mortar: None,
        fvk0: 0.2,
        fvk0_above: None,
        tested_friction: Some(0.6),
        tested_friction_above: None,
        creep: Some(0.),
        fxk1: None,
        bearing: None,
    };
    let masonry = MasonryLoad {
        n: [15560.; 3],
        e: [0.; 3],
        beam: 0.,
        under: None,
        wind: Some(wind()),
    };
    let input = Input {
        member: Member::Masonry(member),
        actions: vec![Action {
            masonry: Some(masonry),
            ..Default::default()
        }],
        annex: Default::default(),
    };
    let same = run(&blow(wall(1000.), 0.00075, "bears"));
    near(check(&input).unwrap().utilisation, same.utilisation, 1e-12);
}
