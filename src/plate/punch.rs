// Rectangular column perimeters. Uniform net soil reaction also gives
// the exact integral of a linear pressure over a centred control area.
use super::*;
use std::f64::consts::PI;

pub(super) struct Punch {
    pub column: [f64; 2],
    pub d: f64,
    pub force: f64,
    pub beta: f64,
    pub edge: bool,
}

impl Punch {
    pub fn check(&self, design: &Design, rho: f64, soil: Option<f64>, r: &mut Rows) -> Result {
        let [x, y] = self.column;
        positive(&[x, y, self.beta, rho])?;
        require(self.force >= 0. && self.beta >= 1., "invalid punching load")?;
        let u0 = if self.edge {
            y + (3. * self.d).min(2. * x)
        } else {
            2. * (x + y)
        };
        let f = design.mat.fck;
        let fc = design.g.alpha_cc * f / design.g.gamma_c;
        let vmax = 0.5 * 0.6 * (1. - f / 250.) * fc;
        let ved = self.beta * self.force / (u0 * self.d);
        r.add(
            "column face",
            "EN1992-1-1 6.4.5 (6.53)",
            ved / vmax,
            &[("u0", u0), ("ved", ved), ("vrd_max", vmax)],
        )?;
        let vrd = design.shear(self.d, rho);
        self.control(2. * self.d, soil.unwrap_or_default(), vrd, r)?;
        if let Some(q) = soil {
            self.control(self.critical(q), q, vrd, r)?;
        }
        Ok(())
    }

    // Maximise a*(N-q*A)/u. Its derivative has the sign of
    // u0*(N-q*A) - q*a*u², strictly decreasing for positive q.
    fn critical(&self, q: f64) -> f64 {
        let [x, y] = self.column;
        let u0 = 2. * (x + y);
        let mut lo = 0.;
        let mut hi = 2. * self.d;
        for _ in 0..60 {
            let a = (lo + hi) / 2.;
            let u = u0 + 2. * PI * a;
            let area = x * y + a * (u0 + PI * a);
            if u0 * (self.force - q * area) > q * a * u * u {
                lo = a;
            } else {
                hi = a;
            }
        }
        hi
    }

    fn control(&self, a: f64, q: f64, vrd: f64, r: &mut Rows) -> Result {
        let [x, y] = self.column;
        let u = if self.edge {
            y + 2. * x + PI * a
        } else {
            2. * (x + y + PI * a)
        };
        let area = x * y + a * (2. * (x + y) + PI * a);
        let net = self.force - q * area;
        let ved = self.beta * net / (u * self.d);
        let capacity = vrd * (2. * self.d / a);
        r.add(
            if a == 2. * self.d {
                "basic punching"
            } else {
                "inner punching"
            },
            "EN1992-1-1 6.4.3-6.4.4",
            ved / capacity,
            &[
                ("a", a),
                ("u", u),
                ("net", net),
                ("ved", ved),
                ("vrd_c", capacity),
            ],
        )
    }
}
