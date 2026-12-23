// Normal-strength rectangular sections with discrete bars.
// Vertical links, uniaxial shear and braced column curvature.
use super::*;
use libm::{cbrt, pow, sqrt};
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Concrete {
    pub b: f64,
    pub h: f64,
    pub d: f64,
    pub fck: f64,
    pub fyk: f64,
    pub bars: Vec<[f64; 3]>,
    pub links: Option<Links>,
    pub column: Option<Column>,
    pub span: Option<Span>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub lengths: [f64; 2],
    pub height: Option<f64>,
    pub factor_a: Option<f64>,
    pub creep: f64,
    pub rm: f64,
    pub dz: f64,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Links {
    pub area_per_mm: f64,
    pub cot: f64,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    pub length: f64,
    pub k: f64,
    pub required: f64,
    pub compression: f64,
    pub stress: f64,
}
impl Concrete {
    fn reinforcement(&self, a: &Action, fs: f64, r: &mut Rows) -> Result<f64> {
        let mut area = 0.;
        let mut tension = 0.;
        for (i, &[x, y, s]) in self.bars.iter().enumerate() {
            require(
                !self.bars[..i].iter().any(|p| p[0] == x && p[1] == y),
                "duplicate bar",
            )?;
            positive(&[s])?;
            require(
                2. * x.abs() < self.b && 2. * y.abs() < self.h,
                "bar outside section",
            )?;
            if self.column.is_some() || (a.my == 0. && a.mz == 0. && a.n != 0.) {
                require(
                    self.bars.contains(&[-x, y, s]) && self.bars.contains(&[x, -y, s]),
                    "symmetric bars required for column or pure axial check",
                )?;
            }
            area += s;
            if y < 0. {
                tension += s
            }
        }
        positive(&[tension])?;
        let ac = self.b * self.h;
        let (min, provided, clause) = if self.column.is_some() {
            ((0.1 * a.n / fs).max(0.002 * ac), area, "EN1992-1-1 9.5.2")
        } else {
            let fct = 0.3 * pow(self.fck, 2. / 3.);
            (
                (0.26 * fct / self.fyk).max(0.0013) * self.b * self.d,
                tension,
                "EN1992-1-1 9.2.1.1",
            )
        };
        let max = 0.04 * ac;
        r.add(
            "reinforcement",
            clause,
            (min / provided).max(provided / max),
            &[("min", min), ("max", max), ("area", provided)],
        )?;
        Ok(area)
    }
    fn shear(&self, a: &Action, g: &Annex, fs: f64, fc: f64, r: &mut Rows) -> Result {
        let k = (1. + sqrt(200. / self.d)).min(2.);
        let steel: f64 = self.bars.iter().filter(|p| p[1] < 0.).map(|p| p[2]).sum();
        let rho = (steel / (self.b * self.d)).min(0.02);
        let sigma = (a.n / (self.b * self.h)).min(0.2 * fc);
        let v = g.crdc / g.gamma_c * k * cbrt(100. * rho * self.fck);
        let min = 0.035 * k * sqrt(k * self.fck);
        let vc = (v.max(min) + 0.15 * sigma) * self.b * self.d;
        let Some(l) = &self.links else {
            let ratio = if vc > 0. {
                a.vz.abs() / vc
            } else {
                profile::residual_ratio(a.vz.abs(), 1.)
            };
            return r.add(
                "shear",
                "EN1992-1-1 (6.2a,b)",
                ratio,
                &[("vrc", vc), ("rho", rho), ("k", k)],
            );
        };
        positive(&[l.area_per_mm])?;
        require((1.0..=g.cot_max).contains(&l.cot), "invalid strut angle")?;
        let z = 0.9 * self.d;
        let vs = l.area_per_mm * z * fs * l.cot;
        let vmax = self.b * z * 0.6 * (1. - self.fck / 250.) * fc / (l.cot + 1. / l.cot);
        let required = 0.08 * sqrt(self.fck) * self.b / self.fyk;
        r.add(
            "minimum links",
            "EN1992-1-1 (9.5N)",
            required / l.area_per_mm,
            &[("required", required)],
        )?;
        r.add(
            "linked shear",
            "EN1992-1-1 (6.8,6.9)",
            a.vz.abs() / vs.min(vmax),
            &[("vs", vs), ("vmax", vmax)],
        )
    }
    pub(super) fn span(fck: f64, b: f64, d: f64, s: &Span, g: &Annex, r: &mut Rows) -> Result {
        positive(&[s.length, s.k, s.required, s.stress])?;
        require(
            s.compression >= 0. && s.compression < s.required,
            "invalid compression steel",
        )?;
        let f = sqrt(fck);
        let base = 0.001 * f;
        let rho = s.required / (b * d);
        let p = s.compression / (b * d);
        let base_limit = if rho <= base {
            11. + 1.5 * f * base / rho + 3.2 * f * pow(base / rho - 1., 1.5)
        } else {
            11. + 1.5 * f * base / (rho - p) + f * sqrt(p / base) / 12.
        };
        let factor = (310. / s.stress).min(g.max_stress_factor.unwrap_or(f64::INFINITY));
        let limit = s.k * (base_limit * factor).min(g.max_span_k.unwrap_or(f64::INFINITY));
        let capped =
            factor < 310. / s.stress || g.max_span_k.is_some_and(|cap| cap < base_limit * factor);
        r.add(
            "span depth",
            "EN1992-1-1 (7.16)",
            s.length / d / limit,
            &[
                ("limit", limit),
                ("rho", rho),
                ("stress_factor", factor),
                ("caps_applied", f64::from(capped)),
            ],
        )
    }
    pub(super) fn run(&self, a: &Action, g: &Annex, r: &mut Rows) -> Result {
        if a.my < 0. || a.mz < 0. {
            let mut reflected = self.clone();
            for bar in &mut reflected.bars {
                if a.my < 0. {
                    bar[1] = -bar[1];
                }
                if a.mz < 0. {
                    bar[0] = -bar[0];
                }
            }
            return reflected.run(
                &Action {
                    my: a.my.abs(),
                    mz: a.mz.abs(),
                    ..*a
                },
                g,
                r,
            );
        }
        positive(&[self.b, self.h, self.d, self.fck, self.fyk])?;
        require(
            self.fck <= 50. && self.d < self.h && a.vy == 0.,
            "requires normal strength, d<h and vy=0",
        )?;
        let fc = g.alpha_cc * self.fck / g.gamma_c;
        let fs = self.fyk / g.gamma_s;
        let area = self.reinforcement(a, fs, r)?;
        self.shear(a, g, fs, fc, r)?;
        if let Some(s) = &self.span {
            Self::span(self.fck, self.b, self.d, s, g, r)?
        }
        let ac = self.b * self.h;
        let nr = if a.n < 0. {
            area * fs
        } else {
            (ac - area) * fc + area * fs.min(400.)
        };
        positive(&[nr])?;
        r.add("axial", "EN1992-1-1 6.1", a.n.abs() / nr, &[("nr", nr)])?;
        self.bending(a, fc, fs, area, nr, r)
    }
    fn bending(&self, a: &Action, fc: f64, fs: f64, area: f64, nr: f64, r: &mut Rows) -> Result {
        let ac = self.b * self.h;
        let load = Action {
            my: a.my.abs(),
            mz: a.mz.abs(),
            n: a.n,
            ..Default::default()
        };
        if let Some(c) = &self.column {
            if let Some(a) = c.factor_a {
                require(a > 0. && a <= 1., "EN1992-1-1 (5.13N): require 0 < A <= 1")?;
            }
            positive(&[c.dz, c.height.unwrap_or(1.)])?;
            positive(&c.lengths)?;
            require(
                c.dz < self.b && c.creep >= 0. && (-1.0..=1.).contains(&c.rm),
                "invalid column",
            )?;
            if a.n > 0. {
                let n = a.n / (ac * fc);
                let w = area * fs / (ac * fc);
                // §5.8.9(2): retain one complete governing set of rows.
                let mut worst = Vec::new();
                let mut ratio = -1.;
                let first = c.first_order([self.h, self.b], a);
                for axis in 0..2 {
                    let mut checks = Vec::new();
                    let mut rows = Rows {
                        station: r.station,
                        checks: &mut checks,
                    };
                    let y = [self.h, self.d, self.fck, fs, n, w];
                    let z = [self.b, c.dz, self.fck, fs, n, w];
                    let my = c.curvature(y, 0, a.n, first[0], axis == 0, &mut rows)?;
                    let mz = c.curvature(z, 1, a.n, first[1], axis == 1, &mut rows)?;
                    self.section(&Action { my, mz, ..load }, fc, fs, nr, &mut rows)?;
                    let u = checks.last().unwrap().utilisation;
                    if u > ratio {
                        ratio = u;
                        worst = checks;
                    }
                }
                r.checks.extend(worst);
                return Ok(());
            }
        }
        self.section(&load, fc, fs, nr, r)
    }
    pub(super) fn section(&self, load: &Action, fc: f64, fs: f64, nr: f64, r: &mut Rows) -> Result {
        if load.n >= nr && load.my + load.mz > 0. {
            // No residual bending resistance. Keep the finite axial ratio in its own row.
            return r.add(
                "axial limit",
                "EN1992-1-1 6.1",
                f64::MAX,
                &[("n", load.n), ("nr", nr)],
            );
        }
        if load.n.abs() == nr && load.my + load.mz > 0. {
            return r.add(
                "strain compatibility",
                "EN1992-1-1 6.1",
                f64::MAX,
                &[("nr", nr)],
            );
        }
        if load.my + load.mz > 0. && load.n.abs() < nr {
            self.capacity(load, fc, fs, r)?
        }
        Ok(())
    }
}
