// Unstiffened circular cylinders under meridional compression and shear.
// EN 1993-1-6:2007 8.5 and D.1.2, D.1.4, D.1.6, BC1 or BC2 at both ends.
use crate::steel::Steel;
use crate::*;
use libm::{hypot, pow, sqrt};
use std::f64::consts::PI;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shell {
    pub d: f64,
    pub t: f64,
    pub length: f64,
}

#[derive(Clone, Default, Deserialize)]
pub enum Quality {
    A,
    B,
    #[default]
    C,
}

// 8.5.2 (8.13–8.16), beta = 0.60 and eta = 1 for both curves.
fn reduction(lambda: f64, alpha: f64, plateau: f64) -> f64 {
    let plastic = sqrt(alpha / 0.4);
    if lambda <= plateau {
        1.
    } else if lambda < plastic {
        1. - 0.6 * (lambda - plateau) / (plastic - plateau)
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
        let chi = reduction(lambda, alpha, 0.2);
        let resistance = chi * self.fy / gamma;
        [amplitude, alpha, critical, lambda, chi, resistance]
    }

    fn cylinder(&self, dt: f64) -> Result {
        require(dt > 2., "invalid cylinder diameter ratio")?;
        let (diameter, t) = if let Some(shell) = &self.shell {
            positive(&[shell.d, shell.t, shell.length])?;
            require(
                (shell.d / shell.t / dt - 1.).abs() <= 1e-9,
                "inconsistent nominal D/t",
            )?;
            (shell.d, shell.t)
        } else {
            // Legacy meridional consistency check only.
            let diameter = 2. * self.iy / self.wy;
            (diameter, diameter / dt)
        };
        let area = std::f64::consts::PI * t * (diameter - t);
        let inertia = area * ((diameter - t) * (diameter - t) + t * t) / 8.;
        let close = |x: f64, y: f64| (x / y - 1.).abs() <= 0.01;
        let modulus = 2. * inertia / diameter;
        let nominal = |w: f64| self.shell.is_none() || close(w, modulus);
        require(
            close(self.area, area)
                && close(self.iy, inertia)
                && close(self.iz, inertia)
                && nominal(self.wy)
                && nominal(self.wz)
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
        let gamma = g.m1.max(1.1);
        let rt = (dt - 1.) / 2.;
        // D.2-D.10 lower envelope for all cylinder lengths.
        let [_, _, critical, lambda, chi, resistance] = self.curve(rt, 0.6, gamma);
        positive(&[resistance])?;
        let stress = a.n / self.area + a.my.abs() / self.wy + a.mz.abs() / self.wz;
        let x = stress.max(0.) / resistance;
        r.add(
            "shell",
            "EN1993-1-6 8.5, D.1.2",
            x,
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
        if a.vy != 0. || a.vz != 0. || a.t != 0. {
            let shell = self.shell.as_ref().ok_or(
                "EN1993-1-6 D.1.4: class 4 CHS shear or torsion requires separate verification",
            )?;
            let (wt, shear, chi_tau) = shell.shear(self, a, gamma, r)?;
            section.wt = Some(self.wt.unwrap_or(wt).min(wt));
            // 8.5.3 (8.18–8.19), D.1.6 (D.46–D.49). Zero hoop stress cancels two terms.
            let kx = 1.25 + 0.75 * chi;
            let ktau = 1.75 + 0.25 * chi_tau;
            r.add(
                "shell interaction",
                "EN1993-1-6 8.5.3, D.1.6",
                pow(x, kx) + pow(shear, ktau),
                &[("kx", kx), ("k_tau", ktau)],
            )?;
        }
        section.area *= factor;
        section.wy *= factor;
        section.wz *= factor;
        Ok((section, chi * self.area))
    }
}

// D.1.4.1 (D.31–D.38), BC1/BC2 segment length.
fn shear_coefficient(omega: f64, rt: f64) -> f64 {
    if omega < 10. {
        sqrt(1. + 42. / (omega * omega * omega))
    } else if omega > 8.7 * rt {
        sqrt(omega / rt) / 3.
    } else {
        1.
    }
}

impl Shell {
    fn shear(
        &self,
        steel: &Steel,
        a: &Action,
        gamma: f64,
        rows: &mut Rows,
    ) -> Result<(f64, f64, f64)> {
        let r = (self.d - self.t) / 2.;
        let rt = r / self.t;
        let omega = self.length / sqrt(r * self.t);
        let c = shear_coefficient(omega, rt);
        let critical = 0.75 * 210000. * c / sqrt(omega) / rt;
        // D.1.4.2 Table D.6, (D.39–D.40) and 8.5.2 (8.11–8.17).
        let alpha = match steel.quality {
            Quality::A => 0.75,
            Quality::B => 0.65,
            Quality::C => 0.50,
        };
        let yield_stress = steel.fy / sqrt(3.);
        let lambda = sqrt(yield_stress / critical);
        let chi = if rt <= 0.16 * pow(210000. / steel.fy, 0.67) {
            1.
        } else {
            reduction(lambda, alpha, 0.4)
        };
        let rd = chi * yield_stress / gamma;
        // Model the transverse peak plus uniform torsion as uniform membrane shear.
        let av = PI * r * self.t;
        let wt = 2. * r * av;
        positive(&[rd, wt, critical])?;
        let stress = hypot(a.vy, a.vz) / av + a.t.abs() / wt;
        rows.add(
            "shell shear",
            "EN1993-1-6 8.5.3, D.1.4",
            stress / rd,
            &[
                ("omega", omega),
                ("c_tau", c),
                ("tau_cr", critical),
                ("lambda_tau", lambda),
                ("chi_tau", chi),
                ("tau_rd", rd),
                ("tau_ed", stress),
            ],
        )?;
        Ok((wt, stress / rd, chi))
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

#[test]
fn shear_length_limits() {
    assert_eq!(shear_coefficient(10., 40.), 1.);
    assert_eq!(shear_coefficient(8.7 * 40., 40.), 1.);
    assert_eq!(shear_coefficient(5., 40.), sqrt(1. + 42. / 125.));
    assert_eq!(shear_coefficient(1440., 40.), 2.);
}
