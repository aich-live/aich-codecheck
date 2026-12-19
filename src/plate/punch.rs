// Rectangular column perimeters. Uniform net soil reaction also gives
// the exact integral of a linear pressure over a centred control area.
use super::*;
use std::f64::consts::PI;

pub(super) struct Punch {
    pub column: [f64; 2],
    pub d: f64,
    pub force: f64,
    pub beta: Option<f64>,
    pub moments: [f64; 2],
    pub edge: bool,
}

impl Punch {
    pub fn check(
        &self,
        design: &Design,
        rho: f64,
        soil: Option<(f64, f64)>,
        r: &mut Rows,
    ) -> Result {
        let [x, y] = self.column;
        positive(&[x, y, rho])?;
        require(self.force >= 0., "invalid punching load")?;
        let u0 = if self.edge {
            y + (3. * self.d).min(2. * x)
        } else {
            2. * (x + y)
        };
        let f = design.mat.fck;
        let fc = design.g.alpha_cc * f / design.g.gamma_c;
        let vmax = design.g.vrd_max_factor * 0.6 * (1. - f / 250.) * fc;
        let basic = 2. * self.d;
        let (q, clearance) = soil.unwrap_or((0., basic));
        let (beta, clause) = self.face(u0, soil.is_some(), clearance)?;
        let ved = beta * self.force / (u0 * self.d);
        r.add(
            "column face",
            clause,
            ved / vmax,
            &[("u0", u0), ("ved", ved), ("vrd_max", vmax), ("beta", beta)],
        )?;
        let (vrd, _) = design.shear(self.d, rho);
        if clearance >= basic {
            self.control(basic, q, vrd, Some(r))?;
        }
        if soil.is_some() {
            let limit = basic.min(clearance);
            let a = self.critical(q, limit, self.beta.is_none());
            if self.beta.is_some() && self.moments != [0., 0.] {
                // Also validate the supplied multiplier at peak derived demand.
                let peak = self.critical(q, limit, true);
                self.control(peak, q, vrd, None)?;
            }
            if a < basic {
                self.control(a, q, vrd, Some(r))?;
            }
        }
        Ok(())
    }

    fn face(&self, u0: f64, pad: bool, clearance: f64) -> Result<(f64, &'static str)> {
        let a = 2. * self.d;
        let (offset, clause) = if !pad {
            (0., "EN1992-1-1 6.4.5 (6.53)")
        } else if clearance >= a && self.moments.contains(&0.) {
            (a, "EN1992-1-1 6.4.5 / 6.4.3(3) beta u1/W1")
        } else {
            (0., "EN1992-1-1 6.4.5 conservative beta u0/W0")
        };
        let beta = self.factor(offset, u0 + 2. * PI * offset, self.force)?;
        Ok((beta, clause))
    }

    // Eq. 6.39 integrated over the rounded rectangle. Sum absolute
    // contributions for biaxial transfer. Also return d(a*k*M/W)/da.
    fn transfer(&self, a: f64) -> (f64, f64) {
        let [x, y] = self.column;
        let mut value = 0.;
        let mut slope = 0.;
        for ((c, b), m) in [(x, y), (y, x)].into_iter().zip(self.moments) {
            let ratio = (c / b).clamp(0.5, 3.);
            let k = if ratio < 1. {
                0.45 + 0.3 * (ratio - 0.5)
            } else {
                0.6 + 0.1 * (ratio - 1.)
            };
            let w0 = c * (c / 2. + b);
            let w = w0 + a * (2. * b + PI * c + 4. * a);
            value += k * m / w;
            slope += k * m * (w0 - 4. * a * a) / (w * w);
        }
        (value, slope)
    }

    fn factor(&self, a: f64, u: f64, net: f64) -> Result<f64> {
        let transfer = self.transfer(a).0;
        let derived = if transfer == 0. {
            1.
        } else {
            1. + transfer * u / net
        };
        let beta = self.beta.unwrap_or(derived);
        require(beta >= derived, "beta below derived punching factor")?;
        Ok(beta)
    }

    // Differentiate a*(N-q*A)/u plus the moment terms for derived beta.
    fn critical(&self, q: f64, mut hi: f64, derived: bool) -> f64 {
        let [x, y] = self.column;
        let u0 = 2. * (x + y);
        let mut lo = 0.;
        for _ in 0..60 {
            let a = (lo + hi) / 2.;
            let u = u0 + 2. * PI * a;
            let area = x * y + a * (u0 + PI * a);
            let mut slope = u0 * (self.force - q * area) / (u * u) - q * a;
            if derived {
                slope += self.transfer(a).1;
            }
            if slope > 0. {
                lo = a;
            } else {
                hi = a;
            }
        }
        hi
    }

    fn control(&self, a: f64, q: f64, vrd: f64, r: Option<&mut Rows>) -> Result {
        let [x, y] = self.column;
        let u = if self.edge {
            y + 2. * x + PI * a
        } else {
            2. * (x + y + PI * a)
        };
        let area = x * y + a * (2. * (x + y) + PI * a);
        let net = self.force - q * area;
        let beta = self.factor(a, u, net)?;
        let Some(r) = r else {
            return Ok(());
        };
        let ved = beta * net / (u * self.d);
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
                ("beta", beta),
                ("u", u),
                ("net", net),
                ("ved", ved),
                ("vrd_c", capacity),
            ],
        )
    }
}
