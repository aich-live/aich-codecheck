// Rectangular timber with parallel grain and effective lengths.
// Strengths in MPa, fifth-percentile stiffness for stability.
use super::*;
use libm::sqrt;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timber {
    pub b: f64,
    pub h: f64,
    pub ly: f64,
    pub lz: f64,
    pub effective_lt: f64,
    pub grade: Grade,
    pub service: u8,
    pub duration: Duration,
    pub deflection: Option<Deflection>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deflection {
    pub permanent: f64,
    pub variable: f64,
    pub psi2: f64,
    pub limit: f64,
}
#[derive(Deserialize)]
pub enum Grade {
    C16,
    C24,
    C30,
    GL24h,
    GL28h,
    GL32h,
}
#[derive(Deserialize)]
pub enum Duration {
    Permanent,
    Long,
    Medium,
    Short,
    Instant,
}
// Solid classes per EN 338:2016 and homogeneous glulam per EN 14080:2013.
impl Grade {
    fn strengths(&self) -> [f64; 6] {
        match self {
            Self::C16 => [16., 8.5, 17., 3.2, 5400., 0.2],
            Self::C24 => [24., 14.5, 21., 4., 7400., 0.2],
            Self::C30 => [30., 19., 24., 4., 8000., 0.2],
            Self::GL24h => [24., 19.2, 24., 3.5, 9600., 0.1],
            Self::GL28h => [28., 22.3, 28., 3.5, 10500., 0.1],
            Self::GL32h => [32., 25.6, 32., 3.5, 11800., 0.1],
        }
    }
}
fn kc(lambda: f64, beta: f64) -> f64 {
    if lambda <= 0.3 {
        return 1.;
    }
    let k = 0.5 * (1. + beta * (lambda - 0.3) + lambda * lambda);
    1. / (k + sqrt(k * k - lambda * lambda))
}
fn critical(x: f64) -> f64 {
    if x <= 0.75 {
        1.
    } else if x <= 1.4 {
        1.56 - 0.75 * x
    } else {
        1. / (x * x)
    }
}
impl Timber {
    fn factors(&self, g: &Annex, r: &mut Rows) -> Result<f64> {
        let (dry, wet) = match self.duration {
            Duration::Permanent => (0.6, 0.5),
            Duration::Long => (0.7, 0.55),
            Duration::Medium => (0.8, 0.65),
            Duration::Short => (0.9, 0.7),
            Duration::Instant => (1.1, 0.9),
        };
        let kd = match self.service {
            1 => 0.6,
            2 => 0.8,
            3 => 2.,
            _ => return Err("invalid service class".into()),
        };
        if let Some(d) = &self.deflection {
            positive(&[d.limit])?;
            require(
                (0.0..=1.).contains(&d.psi2) && d.permanent >= 0. && d.variable >= 0.,
                "invalid deflection",
            )?;
            let w = d.permanent * (1. + kd) + d.variable * (1. + kd * d.psi2);
            r.add(
                "final deflection",
                "EN1995-1-1 2.2.3 / 7.2",
                w / d.limit,
                &[("kdef", kd), ("final", w), ("limit", d.limit)],
            )?;
        }
        let km = if self.service == 3 { wet } else { dry };
        let gamma = match self.grade {
            Grade::C16 | Grade::C24 | Grade::C30 => g.solid,
            _ => g.glulam,
        };
        r.add(
            "material",
            "EN1995-1-1 2.4.1",
            0.,
            &[("kmod", km), ("gamma", gamma)],
        )?;
        Ok(km / gamma)
    }
    pub(super) fn run(&self, a: &Action, g: &Annex, r: &mut Rows) -> Result {
        let (b, h) = (self.b, self.h);
        positive(&[b, h, self.ly, self.lz, self.effective_lt])?;
        require(h >= b, "major axis depth must be at least width")?;
        let f = self.factors(g, r)?;
        let [fm, ft, fc, fv, _, _] = self.grade.strengths();
        let area = b * h;
        let v = area * fv * f * g.kcr / 1.5;
        self.shear(a, v, r)?;
        let n = area * f * if a.n < 0. { ft } else { fc };
        let u = a.n.abs() / n;
        let axial_clause = if a.n < 0. {
            "EN1995-1-1 6.1.2"
        } else {
            "EN1995-1-1 6.1.4"
        };
        r.add("parallel", axial_clause, u, &[("nrd", n)])?;
        let m = area * fm * f / 6.;
        let y = a.my.abs() / (m * h);
        let z = a.mz.abs() / (m * b);
        let by = y + 0.7 * z;
        let bz = z + 0.7 * y;
        r.add(
            "bending",
            "EN1995-1-1 6.1.6",
            by.max(bz),
            &[("myrd", m * h), ("mzrd", m * b)],
        )?;
        let axial = if a.n < 0. { u } else { u * u };
        r.add(
            "combined",
            if a.n < 0. {
                "EN1995-1-1 6.2.3"
            } else {
                "EN1995-1-1 6.2.4"
            },
            axial + by.max(bz),
            &[("axial", axial)],
        )?;
        self.stability(a, r, [u, y, by, bz])
    }
    fn shear(&self, a: &Action, v: f64, r: &mut Rows) -> Result {
        r.add(
            "shear",
            "EN1995-1-1 6.1.7",
            libm::hypot(a.vy, a.vz) / v,
            &[("vrd", v)],
        )
    }
    fn stability(&self, a: &Action, r: &mut Rows, values: [f64; 4]) -> Result {
        let [u, y, by, bz] = values;
        let (b, h) = (self.b, self.h);
        let [fm, _, fc, _, e, beta] = self.grade.strengths();
        let l = sqrt(12. * fc / e) / std::f64::consts::PI;
        let (ly, lz) = (self.ly * l / h, self.lz * l / b);
        let (ky, kz) = (kc(ly, beta), kc(lz, beta));
        let c = if a.n > 0. { u } else { 0. };
        if ly.max(lz) > 0.3 {
            r.add(
                "buckling",
                "EN1995-1-1 6.3.2",
                (c / ky + by).max(c / kz + bz),
                &[("kcy", ky), ("kcz", kz), ("ly", ly), ("lz", lz)],
            )?;
        }
        let lm = sqrt(fm * h * self.effective_lt / (0.78 * b * b * e));
        let k = critical(lm);
        let ratio = y / k;
        let lt = if c > 0. {
            ratio.max(ratio * ratio + c / kz)
        } else {
            ratio
        };
        r.add(
            "lateral",
            "EN1995-1-1 6.3.3",
            lt,
            &[("kcrit", k), ("lambda", lm)],
        )
    }
}
