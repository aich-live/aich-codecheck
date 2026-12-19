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
    pub beta: f64,
}

impl Pad {
    fn bearing(&self, a: &PadLoad, r: &mut Rows) -> Result<Option<[f64; 3]>> {
        let [b, l] = self.size;
        positive(&[b, l, a.n, self.allowable, self.friction])?;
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
        )?;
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
        positive(&[cx, cy, b - cx, l - cy])?;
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
            require(arm >= 2. * d, "pad must contain closed 2d perimeter")?;
            // Integrate the most heavily loaded unit strip from the toe inward.
            let peak = q * (1. + slope + other);
            let gradient = 2. * q * slope / width;
            let m = 1000. * arm * arm * (peak / 2. - gradient * arm / 6.);
            let len = (arm - s.d).max(0.);
            let v = 1000. * len * (peak - gradient * len / 2.);
            design.strip(s, axis, [m, 0., v], r)?;
        }
        let p = Punch {
            column: self.column,
            d,
            force: a.n,
            beta: a.beta,
            edge: false,
        };
        let rho = sqrt(self.x.bottom * self.y.bottom / (self.x.d * self.y.d)) / 1000.;
        p.check(&design, rho, Some(q), r)
    }
}
