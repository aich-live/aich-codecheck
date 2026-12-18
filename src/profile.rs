// Symmetric flat plates under the uniform compression envelope.
// All dimensions exclude radii. Moduli refer to the extreme fibres.
use crate::steel::{Shape, Steel};
use crate::*;
use libm::{pow, sqrt};

impl Steel {
    pub(super) fn section(&self, a: &Action, g: &Annex, r: &mut Rows) -> Result {
        let c = self.shape.classify(self.fy, a)?;
        let f = self.fy / g.m0;
        let mut nr = self.area * f;
        if a.n < 0. {
            if let Some([area, fu]) = self.net {
                positive(&[area, fu])?;
                require(area <= self.area, "net area exceeds gross area")?;
                nr = nr.min(0.9 * area * fu / g.m2);
            }
        }
        let n = a.n.abs() / nr;
        let clause = if a.n < 0. {
            "EN1993-1-1 6.2.3"
        } else {
            "EN1993-1-1 6.2.4"
        };
        r.add("axial", clause, n, &[("class", c.into()), ("nr", nr)])?;
        let (u, w) = self.moments(a, f, c, r)?;
        let vy = self.avy * f / sqrt(3.);
        let vz = self.avz * f / sqrt(3.);
        let v = a.vy.abs() / vy + a.vz.abs() / vz;
        r.add("shear", "EN1993-1-1 6.2.6", v, &[("vy", vy), ("vz", vz)])?;
        let t = self.torque(a, f, r)?;
        if let Some(p) = &self.plastic {
            require(
                t == 0. && v <= 0.5,
                "torsion or high shear requires elastic check",
            )?;
            let ratio = a.n.abs() / (self.area * f);
            let interaction = p.interaction(&self.shape, ratio, u, w)?;
            return r.add("combined", "EN1993-1-1 6.2.9.1", interaction, &[]);
        }
        Self::elastic(n + u + w, v, t, a.n, r)
    }

    fn elastic(normal: f64, v: f64, t: f64, force: f64, r: &mut Rows) -> Result {
        let shear = if t > 0. {
            let stress = libm::hypot(normal, v + t);
            r.add("elastic stress", "EN1993-1-1 (6.1)", stress, &[])?;
            let reduced = residual_ratio(v, t);
            r.add(
                "shear with torsion",
                "EN1993-1-1 (6.28)",
                reduced,
                &[("t", t)],
            )?;
            reduced
        } else {
            v
        };
        if shear <= 0.5 {
            return r.add("combined", "EN1993-1-1 6.2.9", normal, &[]);
        }
        r.add("axial and bending", "EN1993-1-1 6.2.9", normal, &[])?;
        let excess = 2. * shear.min(1.) - 1.;
        let rho = excess * excess;
        let clause = if force == 0. {
            "EN1993-1-1 6.2.8"
        } else {
            "EN1993-1-1 6.2.10"
        };
        r.add(
            "combined",
            clause,
            residual_ratio(normal, rho),
            &[("rho", rho)],
        )
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plates {
    tf: f64,
    tw: f64,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plastic {
    pub wy: f64,
    pub wz: f64,
    a: Option<f64>,
    af: Option<f64>,
}

// Saturate a positive demand on zero residual resistance for finite JSON output.
pub(super) fn residual_ratio(demand: f64, used: f64) -> f64 {
    if demand == 0. {
        0.
    } else if used < 1. {
        demand / (1. - used)
    } else {
        f64::MAX
    }
}

impl Plastic {
    pub(super) fn interaction(&self, shape: &Shape, n: f64, y: f64, z: f64) -> Result<f64> {
        if matches!(shape, Shape::Chs { .. }) {
            let m = libm::hypot(y, z);
            return Ok(residual_ratio(m, n));
        }
        let a = self.a.ok_or("web fraction required")?;
        positive(&[a])?;
        require(a <= 0.5, "invalid web fraction")?;
        let (af, exponent) = if matches!(shape, Shape::Rhs { .. }) {
            let fraction = self.af.ok_or("flange fraction required")?;
            require(fraction > 0. && fraction <= 0.5, "invalid flange fraction")?;
            (fraction, 1.66 / (1. - 1.13 * n * n).max(1.66 / 6.))
        } else {
            (0., 2.)
        };
        if n >= 1. {
            return Ok(n + y + z);
        }
        let reduced = |fraction: f64| ((1. - n) / (1. - fraction / 2.)).min(1.);
        let (rz, beta) = if af > 0. {
            (reduced(af), exponent)
        } else {
            let excess = (n - a).max(0.) / (1. - a);
            (1. - excess * excess, (5. * n).max(1.))
        };
        Ok(pow(y / reduced(a), exponent) + pow(z / rz, beta))
    }
}

fn removed(ratio: f64, t: f64, fy: f64, out: bool) -> f64 {
    let (k, limit, c) = if out {
        (0.43, 0.748, 0.188)
    } else {
        (4., 0.673, 0.22)
    };
    let l = ratio / (28.4 * sqrt(235. * k / fy));
    if l <= limit {
        return 0.;
    }
    ratio * t * (1. - (l - c) / (l * l)).max(0.)
}

impl Steel {
    pub(super) fn effective(&self) -> Result<Self> {
        let &Plates { tf, tw } = self.plates.as_ref().ok_or("class 4 needs plates")?;
        positive(&[tf, tw])?;
        let (flange, web, out) = match self.shape {
            Shape::I { flange, web } => (flange, web, true),
            Shape::Rhs { flange, web } => (flange, web, false),
            _ => return Err("unsupported shell".into()),
        };
        let b = 2. * self.iz / self.wz;
        let h = 2. * self.iy / self.wy;
        let webs = if out { 1. } else { 2. };
        let width = if out {
            2. * flange * tf + tw
        } else {
            flange * tf + 2. * tw
        };
        require(
            (width - b).abs() <= 1e-6 * b && (web * tw + 2. * tf - h).abs() <= 1e-6 * h,
            "plate dimensions disagree with gross properties",
        )?;
        let gross = 2. * b * tf + webs * web * tw * tw;
        require(
            (gross - self.area).abs() <= 1e-6 * gross,
            "inconsistent gross area",
        )?;
        let df = removed(flange, tf, self.fy, out);
        let dw = removed(web, tw, self.fy, false);
        let af = if out { 4. * tf * df } else { 2. * tf * df };
        let aw = webs * tw * dw;
        let xf = if out { (b - df) / 2. } else { 0. };
        let xw = if out { 0. } else { (b - tw) / 2. };
        let mut s = self.clone();
        s.area -= af + aw;
        s.wy -= (af * (tf * tf / 12. + (h - tf) * (h - tf) / 4.) + aw * dw * dw / 12.) * 2. / h;
        s.wz -= (af * (df * df / 12. + xf * xf) + aw * (tw * tw / 12. + xw * xw)) * 2. / b;
        positive(&[s.area, s.wy, s.wz])?;
        Ok(s)
    }

    pub(super) fn torque(&self, a: &Action, f: f64, r: &mut Rows) -> Result<f64> {
        if a.t == 0. {
            return Ok(0.);
        }
        require(
            !matches!(self.shape, Shape::I { .. }),
            "closed section required",
        )?;
        let wt = self.wt.ok_or("torsion modulus required")?;
        positive(&[wt])?;
        let tr = wt * f / sqrt(3.);
        let u = a.t.abs() / tr;
        r.add("torsion", "EN1993-1-1 6.2.7", u, &[("tr", tr)])?;
        Ok(u)
    }
}

impl Steel {
    pub(super) fn moments(&self, a: &Action, f: f64, c: u8, r: &mut Rows) -> Result<(f64, f64)> {
        let (y, z) = match &self.plastic {
            Some(p) => {
                require(c <= 2, "requires compact section")?;
                positive(&[p.wy, p.wz])?;
                (p.wy * f, p.wz * f)
            }
            None => (self.wy * f, self.wz * f),
        };
        let u = a.my.abs() / y;
        let w = a.mz.abs() / z;
        r.add(
            "bending",
            "EN1993-1-1 6.2.5",
            u.max(w),
            &[("myrd", y), ("mzrd", z)],
        )?;
        Ok((u, w))
    }
}
