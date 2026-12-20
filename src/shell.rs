// Unstiffened circular cylinders under meridional compression.
// EN 1993-1-6:2007 8.5 and D.1.2, BC1 or BC2 at both ends.
use crate::steel::Steel;
use crate::*;
use libm::{pow, sqrt};

#[derive(Clone, Default, Deserialize)]
pub enum Quality {
    A,
    B,
    #[default]
    C,
}

fn reduction(lambda: f64, alpha: f64) -> f64 {
    let plastic = sqrt(alpha / 0.4);
    if lambda <= 0.2 {
        1.
    } else if lambda < plastic {
        1. - 0.6 * (lambda - 0.2) / (plastic - 0.2)
    } else {
        alpha / (lambda * lambda)
    }
}

impl Steel {
    fn curve(&self, rt: f64, cx: f64, gamma: f64) -> [f64; 6] {
        let q = match self.quality {
            Quality::A => 40.,
            Quality::B => 25.,
            Quality::C => 16.,
        };
        let amplitude = sqrt(rt) / q;
        let alpha = 0.62 / (1. + 1.91 * pow(amplitude, 1.44));
        let critical = 0.605 * 210000. * cx / rt;
        let lambda = sqrt(self.fy / critical);
        let chi = reduction(lambda, alpha);
        let resistance = chi * self.fy / gamma;
        [amplitude, alpha, critical, lambda, chi, resistance]
    }

    fn cylinder(&self, dt: f64) -> Result {
        require(dt > 2., "invalid cylinder diameter ratio")?;
        let diameter = 2. * self.iy / self.wy;
        let t = diameter / dt;
        let area = std::f64::consts::PI * t * (diameter - t);
        let inertia = area * ((diameter - t) * (diameter - t) + t * t) / 8.;
        let close = |x: f64, y: f64| (x / y - 1.).abs() <= 0.01;
        require(
            close(self.area, area)
                && close(self.iy, inertia)
                && close(self.iz, inertia)
                && close(self.wz, self.wy),
            "inconsistent cylinder properties",
        )
    }

    pub(super) fn shell(
        &self,
        dt: f64,
        a: &Action,
        g: &Annex,
        r: &mut Rows,
    ) -> Result<(Self, f64)> {
        self.cylinder(dt)?;
        require(
            a.vy == 0. && a.vz == 0. && a.t == 0.,
            "EN1993-1-6 D.1.4: class 4 CHS shear or torsion requires separate verification",
        )?;
        let gamma = g.m1.max(1.1);
        let rt = (dt - 1.) / 2.;
        // D.2-D.10 lower envelope for all cylinder lengths.
        let [_, _, critical, lambda, chi, resistance] = self.curve(rt, 0.6, gamma);
        positive(&[resistance])?;
        let stress = a.n / self.area + a.my.abs() / self.wy + a.mz.abs() / self.wz;
        r.add(
            "shell",
            "EN1993-1-6 8.5, D.1.2",
            stress.max(0.) / resistance,
            &[
                ("sigma_cr", critical),
                ("lambda", lambda),
                ("chi_w", chi),
                ("sigma_rd", resistance),
            ],
        )?;
        // Keep gross Euler stiffness and bound both section and member strengths.
        let factor = chi * g.m0.min(g.m1) / gamma;
        let mut section = self.clone();
        section.area *= factor;
        section.wy *= factor;
        section.wz *= factor;
        Ok((section, chi * self.area))
    }
}

#[test]
fn sol_alpha_medium_length() {
    // https://sol-alpha.com/en/solved-problems/cylinder-ec3c (worked example, steps 1-5).
    let mut input: Input =
        serde_json::from_str(include_str!("../docs/examples/steel.json")).unwrap();
    let Member::Steel(section) = &mut input.member else {
        unreachable!()
    };
    section.quality = Quality::B;
    let [amplitude, alpha, critical, _, chi, rd] = section.curve(100., 1., 1.1);
    assert!((amplitude * 10. - 4.).abs() < 1e-10);
    assert!((critical - 1270.5).abs() < 1e-10);
    assert!((alpha - 0.410).abs() < 0.001);
    assert!((chi - 0.830).abs() < 0.001);
    assert!((rd - 177.4).abs() < 0.2);
}
