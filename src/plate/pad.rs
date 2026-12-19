// Centred rectangular footing with a rigid, fully compressed base.
// All loads include their design factors. Horizontal actions act at height z.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    pub section: Material,
    pub size: [f64; 2],
    pub column: [f64; 2],
    pub x: Strip,
    pub y: Strip,
    pub allowable: f64,
    pub friction: f64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PadLoad {
    pub n: f64,
    pub mx: f64,
    pub my: f64,
    pub hx: f64,
    pub hy: f64,
    pub z: f64,
    pub beta: Option<f64>,
    pub stability: Option<Stability>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stability {
    pub n: f64,
    pub hx: f64,
    pub hy: f64,
    pub mx: f64,
    pub my: f64,
    pub z: f64,
}

impl Pad {
    fn stability(&self, a: &Stability, r: &mut Rows) -> Result {
        let [b, l] = self.size;
        positive(&[a.n])?;
        require(a.z >= 0., "negative horizontal load height")?;
        let ex = (a.my + a.hx * a.z).abs() / a.n;
        let ey = (a.mx - a.hy * a.z).abs() / a.n;
        let h = libm::hypot(a.hx, a.hy);
        r.add(
            "sliding",
            "EN1997-1 6.5.3",
            h / (self.friction * a.n),
            &[("horizontal", h), ("resistance", self.friction * a.n)],
        )?;
        r.add(
            "overturning",
            "EN1990 6.4.2 EQU",
            2. * (ex / b).max(ey / l),
            &[("ex", ex), ("ey", ey)],
        )
    }

    fn bearing(&self, a: &PadLoad, r: &mut Rows) -> Result<Option<[f64; 3]>> {
        let [b, l] = self.size;
        positive(&[b, l, a.n, self.allowable, self.friction])?;
        require(a.z >= 0., "negative horizontal load height")?;
        let ex = (a.my + a.hx * a.z).abs() / a.n;
        let ey = (a.mx - a.hy * a.z).abs() / a.n;
        match &a.stability {
            Some(load) => self.stability(load, r)?,
            None => require(
                [a.mx, a.my, a.hx, a.hy].iter().all(|v| *v == 0.),
                "pad moments or horizontal loads need a stability combination",
            )?,
        }
        let q = a.n / (b * l);
        let dx = 6. * ex / b;
        let dy = 6. * ey / l;
        let peak = q * (1. + dx + dy);
        r.add(
            "full contact",
            "Elastic base, no uplift",
            dx + dy,
            &[("qmin", q * (1. - dx - dy)), ("qmax", peak)],
        )?;
        if 2. * ex >= b || 2. * ey >= l {
            return Ok(None);
        }
        let area = (b - 2. * ex) * (l - 2. * ey);
        let effective = a.n / area;
        r.add(
            "bearing",
            "EN1997-1 6.5.2, Annex D effective area",
            peak.max(effective) / self.allowable,
            &[
                ("ex", ex),
                ("ey", ey),
                ("area", area),
                ("qeff", effective),
                ("allowable", self.allowable),
            ],
        )?;
        Ok((dx + dy <= 1.).then_some([q, dx, dy]))
    }

    pub(crate) fn run(&self, a: &PadLoad, g: &Annex, r: &mut Rows) -> Result {
        let [b, l] = self.size;
        let [cx, cy] = self.column;
        let d = (self.x.d + self.y.d) / 2.;
        positive(&[cx, cy, a.beta.unwrap_or(1.)])?;
        require(cx <= b && cy <= l, "column exceeds base")?;
        require(a.beta.unwrap_or(1.) >= 1., "invalid beta")?;
        let Some([q, dx, dy]) = self.bearing(a, r)? else {
            return Ok(());
        };
        let design = Design {
            mat: &self.section,
            g,
        };
        let axes = [(&self.x, 1., b, cx, dx, dy), (&self.y, 2., l, cy, dy, dx)];
        for (s, axis, width, col, slope, other) in axes {
            let arm = (width - col) / 2.;
            // Integrate the most heavily loaded unit strip from the toe inward.
            let peak = q * (1. + slope + other);
            let gradient = 2. * q * slope / width;
            let m = 1000. * arm * arm * (peak / 2. - gradient * arm / 6.);
            let len = (arm - s.d).max(0.);
            let v = 1000. * len * (peak - gradient * len / 2.);
            design.strip(s, axis, [m, 0., v], r)?;
        }
        let clearance = (b - cx).min(l - cy) / 2.;
        if clearance == 0. {
            return r.add(
                "punching not applicable",
                "No closed control perimeter",
                0.,
                &[],
            );
        }
        let p = Punch {
            column: self.column,
            d,
            force: a.n,
            beta: a.beta,
            edge: false,
            moments: [(a.my + a.hx * a.z).abs(), (a.mx - a.hy * a.z).abs()],
        };
        let rho = sqrt(self.x.bottom * self.y.bottom / (self.x.d * self.y.d)) / 1000.;
        p.check(&design, rho, Some((q, clearance)), r)
    }
}
