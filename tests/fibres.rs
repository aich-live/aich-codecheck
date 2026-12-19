// Independent line-fibre integration for biaxial rectangular sections.
// Split at the two edge intercepts so Gauss quadrature integrates each quadratic exactly.
use aich_codecheck::{check, concrete::Concrete, Action, Input, Member};
use libm::{cos, hypot, sin, sqrt};

fn fibres(c: &Concrete, s: f64, t: f64, depth: f64) -> [f64; 3] {
    let edge = 0.8 * depth;
    let stress = 0.9 * c.fck / 1.5;
    let full = ((edge - t * c.h) / s).clamp(0., c.b);
    let end = (edge / s).min(c.b);
    let mut sum = [0.; 3];
    for (lo, hi) in [(0., full), (full, end)] {
        let half = (hi - lo) / 2.;
        for offset in [-half / sqrt(3.), half / sqrt(3.)] {
            let x = lo + half + offset;
            let height = ((edge - s * x) / t).clamp(0., c.h);
            let force = half * height * stress;
            sum[0] += force;
            sum[1] += force * (c.h - height) / 2.;
            sum[2] += force * (c.b / 2. - x);
        }
    }
    let width = c.b * s + c.h * t;
    let gradient = if depth <= width {
        700. / depth
    } else {
        400. / (depth - 3. * width / 7.)
    };
    let yield_stress = c.fyk / 1.15;
    for &[x, y, area] in &c.bars {
        let distance = (c.b / 2. - x) * s + (c.h / 2. - y) * t;
        let steel = ((depth - distance) * gradient).clamp(-yield_stress, yield_stress);
        let removed = if distance <= edge { stress } else { 0. };
        let force = area * (steel - removed);
        sum[0] += force;
        sum[1] += force * y;
        sum[2] += force * x;
    }
    sum
}

fn reference(c: &Concrete, a: &Action) -> (f64, bool) {
    let mut angles = [0., std::f64::consts::FRAC_PI_2];
    let mut limits = [0.; 2];
    for _ in 0..40 {
        let angle = (angles[0] + angles[1]) / 2.;
        let (s, t) = (sin(angle), cos(angle));
        let mut depths = [0., 1e6 * c.h.max(c.b)];
        let mut forces = [0.; 3];
        for _ in 0..64 {
            let d = (depths[0] + depths[1]) / 2.;
            forces = fibres(c, s, t, d);
            depths[usize::from(forces[0] > a.n)] = d;
        }
        let [n, my, mz] = forces;
        assert!((n - a.n).abs() < 0.01);
        let side = usize::from(mz * a.my.abs() > my * a.mz.abs());
        angles[side] = angle;
        limits[side] = hypot(my, mz);
    }
    let low = limits[0].min(limits[1]);
    assert!(low > 0.);
    (
        hypot(a.my, a.mz) / low,
        (limits[0] - limits[1]).abs() > low * 1e-6,
    )
}

struct Random(u64);
impl Random {
    fn draw(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (hi - lo) * (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn section(&mut self, pairs: usize) -> (Concrete, Action) {
        let b = self.draw(200., 600.);
        let h = self.draw(200., 600.);
        let cover = self.draw(30., 45.);
        let fck = self.draw(20., 50.);
        let area = self.draw(0.008, 0.025) * b * h;
        let mut bars = vec![];
        for i in 0..pairs {
            let x =
                (b / 2. - cover) * (2 * i as i32 + 1 - pairs as i32) as f64 / (pairs - 1) as f64;
            for y in [h / 2. - cover, cover - h / 2.] {
                bars.push([x, y, area / (2 * pairs) as f64]);
            }
        }
        let c = Concrete {
            b,
            h,
            d: h - cover,
            fck,
            fyk: 500.,
            bars,
            links: None,
            column: None,
            span: None,
        };
        let nr = (b * h - area) * fck / 1.5 + 400. * area;
        let a = Action {
            n: self.draw(-0.8 * area * 500. / 1.15, 0.8 * nr),
            my: self.draw(-1e8, 1e8),
            mz: self.draw(-1e8, 1e8),
            ..Default::default()
        };
        (c, a)
    }
}

#[test]
fn biaxial_sweep() {
    let mut rng = Random(0x123456789abcdef);
    let mut max_error = 0_f64;
    let mut jumps = 0;
    for i in 0..5000 {
        let (c, a) = rng.section(2 + i % 5);
        let (expected, jump) = reference(&c, &a);
        let input = Input {
            member: Member::Concrete(c),
            actions: vec![a],
            annex: Default::default(),
        };
        let result = check(&input).unwrap();
        let row = result
            .checks
            .iter()
            .find(|r| r.name == "strain compatibility")
            .unwrap();
        let error = (row.utilisation / expected - 1.).abs();
        assert!(
            error <= 0.01,
            "state {i}: {} vs {expected}",
            row.utilisation
        );
        if jump {
            jumps += 1;
            assert!(row.utilisation >= expected * (1. - 1e-7));
        }
        max_error = max_error.max(error);
    }
    assert!(jumps > 0);
    println!("5000 RC states, {jumps} jumps, maximum relative error {max_error:e}");
}

#[test]
fn bar_crossing() {
    for alpha in [1., 0.85] {
        for my in [-5.586e6, -5.585e6, -5.55e6, -5.5e6, -5.0e6, -5.6e6] {
            let input: Input = serde_json::from_value(serde_json::json!({
                "annex":{"alpha_cc":alpha},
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
            let Member::Concrete(c) = &input.member else {
                unreachable!()
            };
            let mut section = c.clone();
            section.fck *= alpha;
            let (expected, jump) = reference(&section, &input.actions[0]);
            println!(
                "alpha={alpha} my={my} ratio={} reference={expected} jump={jump}",
                row.utilisation
            );
            assert!((row.utilisation / expected - 1.).abs() < 1e-7);
        }
    }
}
