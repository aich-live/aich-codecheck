// Elastic section checks and member interaction for symmetric profiles.
// Effective lengths, buckling curves and moment factors are design inputs.
use super::*;
mod diagram;
pub use crate::shell::{Quality, Shell};
use diagram::unity;
pub use diagram::Load;
use libm::sqrt;
use std::f64::consts::PI;
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Steel {
    #[serde(default)]
    pub quality: Quality,
    pub shell: Option<Shell>,
    pub shape: Shape,
    pub plates: Option<profile::Plates>,
    pub plastic: Option<profile::Plastic>,
    pub wt: Option<f64>,
    pub area: f64,
    pub iy: f64,
    pub iz: f64,
    pub wy: f64,
    pub wz: f64,
    pub avy: f64,
    pub avz: f64,
    pub fy: f64,
    pub net: Option<[f64; 2]>,
    pub lengths: [f64; 2],
    pub alpha: [f64; 2],
    pub lateral: Lateral,
    pub method: Method,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Shape {
    Solid,
    I { flange: f64, web: f64 },
    Rhs { flange: f64, web: f64 },
    Chs { dt: f64 },
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Method {
    B1 { cmy: f64, cmz: f64 },
    A { cmy: f64, cmz: f64, cmlt: f64 },
    B { cmy: f64, cmz: f64, cmlt: f64 },
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Lateral {
    Restrained,
    General { critical: Critical, alpha: f64 },
    Rolled { critical: Critical, alpha: f64 },
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Critical {
    Input(f64),
    Computed {
        length: f64,
        #[serde(default = "unity")]
        k: f64,
        #[serde(default = "unity")]
        kw: f64,
        it: f64,
        iw: f64,
        load: Load,
    },
}
fn chi(l: f64, alpha: f64, offset: f64, beta: f64) -> f64 {
    if l <= offset {
        return 1.;
    }
    let q = beta * l * l;
    let phi = 0.5 * (1. + alpha * (l - offset) + q);
    (1. / (phi + sqrt(phi * phi - q))).min(1.).min(1. / (l * l))
}
#[derive(Clone, Copy)]
struct Axis {
    lambda: f64,
    x: f64,
    ratio: f64,
    n: f64,
}
impl Steel {
    fn axis(&self, i: usize, n: f64, g: &Annex, area: f64) -> Axis {
        let s = PI / self.lengths[i];
        let p = s * s * 210000. * [self.iy, self.iz][i];
        let lambda = sqrt(area * self.fy / p);
        let x = chi(lambda, self.alpha[i], 0.2, 1.);
        Axis {
            lambda,
            x,
            ratio: n / p,
            n: x * self.area * self.fy / g.m1,
        }
    }
    fn lateral(&self, g: &Annex, r: &mut Rows, m: f64, actions: &[Action]) -> Result<f64> {
        let (critical, alpha, beta, offset) = match &self.lateral {
            Lateral::Restrained => return Ok(1.),
            Lateral::General { critical, alpha } => (critical, *alpha, 1., 0.2),
            Lateral::Rolled { critical, alpha } => (critical, *alpha, g.beta_lt, g.lambda_lt0),
        };
        if matches!(
            critical,
            Critical::Computed {
                load: Load::FreeEnd { .. },
                ..
            }
        ) {
            require(
                matches!(self.lateral, Lateral::General { .. })
                    && matches!(self.shape, Shape::I { .. })
                    && self.iy >= self.iz
                    && actions.iter().all(|a| a.mz == 0.),
                "EN1993-1-1 6.3.2: FreeEnd requires General and major-axis I bending only",
            )?;
        }
        let mcr = critical.moment(self.iz, actions)?;
        positive(&[mcr, alpha])?;
        let lambda = sqrt(self.wy * self.fy / mcr);
        let x = chi(lambda, alpha, offset, beta);
        let mb = x * self.wy * self.fy / g.m1;
        r.add(
            "lateral",
            "EN1993-1-1 6.3.2",
            m / mb,
            &[("mcr", mcr), ("lambda", lambda), ("chi_lt", x), ("mb", mb)],
        )?;
        Ok(x)
    }
    pub(super) fn run(&self, a: &Action, g: &Annex, r: &mut Rows, actions: &[Action]) -> Result {
        positive(&[
            self.area, self.iy, self.iz, self.wy, self.wz, self.avy, self.avz, self.fy,
        ])?;
        positive(&self.lengths)?;
        positive(&self.alpha)?;
        let class = self.shape.classify(self.fy, a)?;
        self.scope(a)?;
        if class == 4 {
            let (mut section, area) = match self.shape {
                Shape::Chs { dt } => self.shell(dt, a, g, r)?,
                _ => {
                    let effective = self.effective()?;
                    let area = effective.area;
                    (effective, area)
                }
            };
            if a.n < 0. {
                section.area = self.area;
            }
            return section.evaluate(a, g, r, actions, area);
        }
        self.evaluate(a, g, r, actions, self.area)
    }
    fn scope(&self, a: &Action) -> Result {
        if matches!(self.method, Method::B1 { .. }) {
            require(
                matches!(self.shape, Shape::Rhs { .. } | Shape::Solid) && self.plastic.is_none(),
                "EN1993-1-1 Table B.1: require elastic RHS or solid bar",
            )?;
        }
        if matches!(self.shape, Shape::Solid) {
            require(
                matches!(self.method, Method::B1 { .. }) && a.t == 0.,
                "EN1993-1-1 Table B.1, 6.2.7: solid bars require B1 and zero torsion",
            )?;
        }
        Ok(())
    }
    fn evaluate(
        &self,
        a: &Action,
        g: &Annex,
        r: &mut Rows,
        actions: &[Action],
        area: f64,
    ) -> Result {
        self.section(a, g, r)?;
        let lt = self.lateral(g, r, a.my.abs(), actions)?;
        if a.n < 0. || (self.plastic.is_some() && a.n == 0.) {
            return Ok(());
        }
        self.interaction(a, g, r, lt, area)
    }
    fn interaction(&self, a: &Action, g: &Annex, r: &mut Rows, lt: f64, area: f64) -> Result {
        require(
            !matches!(
                (&self.shape, &self.method),
                (Shape::Chs { .. }, Method::B { .. })
            ) || a.n == 0.
                || (a.my == 0. && a.mz == 0.),
            "use method A for CHS interaction",
        )?;
        let y = self.axis(0, a.n, g, area);
        let z = self.axis(1, a.n, g, area);
        r.add(
            "flexural",
            "EN1993-1-1 6.3.1",
            a.n / y.n.min(z.n),
            &[
                ("chi_y", y.x),
                ("chi_z", z.x),
                ("ny", y.n),
                ("nz", z.n),
                ("lambda_y", y.lambda),
                ("lambda_z", z.lambda),
            ],
        )?;
        self.combined(a, g, r, lt, [y, z])
    }
    fn combined(&self, a: &Action, g: &Annex, r: &mut Rows, lt: f64, [y, z]: [Axis; 2]) -> Result {
        let my = a.my.abs() * g.m1 / (lt * self.wy * self.fy);
        let mz = a.mz.abs() * g.m1 / (self.wz * self.fy);
        let Some([kyy, kyz, kzy, kzz]) =
            self.method
                .factors(y, z, a.n, !matches!(self.lateral, Lateral::Restrained))?
        else {
            // Flexural buckling already governs unless an annex override
            // raises the design resistance above the Euler load.
            if a.n <= y.n.min(z.n) {
                return r.add(
                    "critical load",
                    "EN1993-1-1 Annex A",
                    y.ratio.max(z.ratio).max(1. + f64::EPSILON),
                    &[],
                );
            }
            return Ok(());
        };
        r.add(
            "interaction y",
            "EN1993-1-1 (6.61)",
            a.n / y.n + kyy * my + kyz * mz,
            &[("kyy", kyy), ("kyz", kyz)],
        )?;
        r.add(
            "interaction z",
            "EN1993-1-1 (6.62)",
            a.n / z.n + kzy * my + kzz * mz,
            &[("kzy", kzy), ("kzz", kzz)],
        )
    }
}
impl Method {
    fn factors(&self, y: Axis, z: Axis, n: f64, twist: bool) -> Result<Option<[f64; 4]>> {
        let factors = match *self {
            Self::A { cmy, cmz, cmlt } => {
                positive(&[cmy, cmz, cmlt])?;
                if y.ratio.max(z.ratio) >= 1. {
                    return Ok(None);
                }
                let mu = |a: Axis| (1. - a.ratio) / (1. - a.x * a.ratio);
                let by = cmy * cmlt / (1. - y.ratio);
                let bz = cmz / (1. - z.ratio);
                [by * mu(y), bz * mu(y), by * mu(z), bz * mu(z)]
            }
            Self::B1 { cmy, cmz } => {
                require(
                    cmy.is_finite() && cmz.is_finite() && cmy > 0. && cmz > 0.,
                    "EN1993-1-1 Table B.1: require positive moment factors",
                )?;
                return Self::B { cmy, cmz, cmlt: 1. }.factors(y, z, n, false);
            }
            Self::B { cmy, cmz, cmlt } => {
                positive(&[cmy, cmz, cmlt])?;
                let yy = cmy * (1. + 0.6 * y.lambda.min(1.) * n / y.n);
                let zz = cmz * (1. + 0.6 * z.lambda.min(1.) * n / z.n);
                let zy = if twist {
                    require(cmlt > 0.25, "invalid cmlt")?;
                    1. - 0.05 * z.lambda.min(1.) * n / (z.n * (cmlt - 0.25))
                } else {
                    0.8 * yy
                };
                if zy <= 0. && n > y.n.min(z.n) {
                    return Ok(None);
                }
                [yy, zz, zy.max(0.), zz]
            }
        };
        Ok(Some(factors))
    }
}
