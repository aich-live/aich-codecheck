// Rectangular one-metre strips, with tension steel at each supplied face.
// The effective depth is measured from the opposite compression face.
use super::*;
use libm::{cbrt, sqrt};
mod footing;
pub use footing::*;
mod pad;
mod punch;
pub use pad::{Pad, PadLoad, Stability};
use punch::Punch;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub h: f64,
    pub fck: f64,
    pub fyk: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strip {
    pub d: f64,
    pub bottom: f64,
    pub top: Option<f64>,
    pub span: Option<concrete::Span>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slab {
    pub section: Material,
    pub x: Strip,
    pub y: Option<Strip>,
    pub column: Option<[f64; 2]>,
    #[serde(default)]
    pub edge: bool,
    pub position: Option<Position>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Interior,
    Edge,
    Corner,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlabLoad {
    pub mx: f64,
    pub vx: f64,
    pub my: Option<f64>,
    pub vy: Option<f64>,
    pub mxy: Option<f64>,
    pub punching: Option<f64>,
    pub beta: Option<f64>,
}

struct Design<'a> {
    mat: &'a Material,
    g: &'a Annex,
}

impl Design<'_> {
    fn shear(&self, d: f64, rho: f64) -> (f64, f64) {
        let k = (1. + sqrt(200. / d)).min(2.);
        let f = self.mat.fck;
        let v = self.g.crdc / self.g.gamma_c * k * cbrt(100. * rho.min(0.02) * f);
        (v.max(0.035 * k * sqrt(k * f)), v)
    }

    fn face(&self, s: &Strip, steel: f64, m: f64, axis: f64, r: &mut Rows) -> Result {
        let b = 1000.;
        let f = self.mat.fck;
        let fy = self.mat.fyk;
        let fc = self.g.alpha_cc * f / self.g.gamma_c;
        let fs = fy / self.g.gamma_s;
        let min = (0.26 * 0.3 * cbrt(f * f) / fy).max(0.0013) * b * s.d;
        let max = 0.04 * b * self.mat.h;
        let info = [("axis", axis), ("as", steel), ("min", min), ("max", max)];
        r.add(
            "reinforcement",
            "EN1992-1-1 9.3.1.1, 9.2.1.1",
            (min / steel).max(steel / max),
            &info,
        )?;
        // Limit credited tension force to that at first yield with ecu = 0.0035.
        let x = s.d * 700. / (700. + fs);
        let force = (steel * fs).min(0.8 * x * b * fc);
        let z = (s.d - force / (2. * b * fc)).min(0.95 * s.d);
        let mrd = force * z;
        r.add(
            "flexure",
            "EN1992-1-1 6.1",
            m / mrd,
            &[("axis", axis), ("med", m), ("mrd", mrd), ("z", z)],
        )
    }

    fn strip(&self, s: &Strip, axis: f64, loads: [f64; 3], r: &mut Rows) -> Result {
        let [m, twist, v] = loads;
        positive(&[self.mat.h, self.mat.fck, self.mat.fyk, s.bottom, s.d])?;
        require(
            self.mat.fck <= 50. && s.d < self.mat.h,
            "requires normal strength and d<h",
        )?;
        require(
            m.is_finite() && twist.is_finite() && v.is_finite(),
            "invalid strip load",
        )?;
        self.face(s, s.bottom, (m + twist).max(0.), axis, r)?;
        let mut area = s.bottom;
        if let Some(top) = s.top {
            positive(&[top])?;
            self.face(s, top, (twist - m).max(0.), -axis, r)?;
            if twist > m {
                area = if m + twist > 0. { area.min(top) } else { top };
            }
        } else {
            require(twist <= m, "top steel required for hogging")?;
        }
        let ved = v.abs() / (1000. * s.d);
        let (vrd, steel) = self.shear(s.d, area / (1000. * s.d));
        r.add(
            "one-way shear",
            "EN1992-1-1 6.2.2 (6.2)",
            ved / vrd,
            &[
                ("axis", axis),
                ("ved", ved),
                ("vrd_c", vrd),
                ("vrd_steel", steel),
                ("v", v.abs()),
            ],
        )?;
        if let Some(span) = &s.span {
            concrete::Concrete::span(self.mat.fck, 1000., s.d, span, self.g, r)?;
        }
        Ok(())
    }
}

impl Slab {
    pub(super) fn run(&self, a: &SlabLoad, g: &Annex, r: &mut Rows) -> Result {
        let edge = match self.position {
            Some(Position::Corner) => return Err("corner punching not supported".into()),
            Some(Position::Interior) if self.edge => {
                return Err("conflicting column position".into())
            }
            Some(Position::Edge) => true,
            _ => self.edge,
        };
        let design = Design {
            mat: &self.section,
            g,
        };
        let twist = a.mxy.unwrap_or_default().abs();
        design.strip(&self.x, 1., [a.mx, twist, a.vx], r)?;
        if let Some(y) = &self.y {
            let my = a.my.ok_or("missing my")?;
            let vy = a.vy.ok_or("missing vy")?;
            design.strip(y, 2., [my, twist, vy], r)?;
        } else {
            require(
                a.my.is_none() && a.vy.is_none() && a.mxy.is_none(),
                "two-way actions need y",
            )?;
        }
        if let Some(column) = self.column {
            let y = self.y.as_ref().ok_or("punching needs two directions")?;
            let p = Punch {
                column,
                d: (self.x.d + y.d) / 2.,
                force: a.punching.ok_or("missing punching force")?,
                beta: Some(a.beta.ok_or("missing beta")?),
                edge,
                moments: [0., 0.],
            };
            let ax = self.x.top.ok_or("missing x support steel")?;
            let ay = y.top.ok_or("missing y support steel")?;
            let rho = sqrt(ax * ay / (self.x.d * y.d)) / 1000.;
            p.check(&design, rho, None, r)?;
        } else {
            require(
                self.position.is_none() && !self.edge && a.punching.is_none() && a.beta.is_none(),
                "missing column",
            )?;
        }
        Ok(())
    }
}
