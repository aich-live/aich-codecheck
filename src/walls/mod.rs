// Braced concrete walls in out-of-plane compression and bending.
// Reinforced strips use the same curvature and equilibrium as columns.
mod masonry;
use crate::{
    concrete::{Column, Concrete},
    positive, require, Action, Annex, Deserialize, Result, Rows,
};
pub use masonry::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wall {
    pub t: f64,
    pub l0: f64,
    pub design: WallDesign,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum WallDesign {
    Plain {
        fcd_pl: f64,
    },
    Reinforced {
        fck: f64,
        fyk: f64,
        d: f64,
        vertical: f64,
        horizontal: f64,
        creep: f64,
        rm: f64,
    },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallLoad {
    pub n: f64,
    pub e: f64,
}

impl Wall {
    pub(crate) fn run(&self, a: &WallLoad, g: &Annex, r: &mut Rows) -> Result {
        positive(&[self.t, self.l0, a.n])
            .map_err(|_| "invalid thickness, effective length or compression")?;
        require(a.e.is_finite(), "invalid wall eccentricity")?;
        match self.design {
            WallDesign::Plain { fcd_pl } => self.plain(fcd_pl, a, r),
            WallDesign::Reinforced {
                fck,
                fyk,
                d,
                vertical,
                horizontal,
                creep,
                rm,
            } => {
                positive(&[fyk, vertical, horizontal]).map_err(|_| "invalid wall reinforcement")?;
                require(
                    (12. ..=50.).contains(&fck) && d > self.t / 2. && d < self.t,
                    "requires normal strength and t/2 < d < t",
                )?;
                require(
                    creep.is_finite() && creep >= 0. && (-1. ..=1.).contains(&rm),
                    "invalid creep or rm",
                )?;
                let ac = 1000. * self.t;
                let min = 0.002 * ac;
                let max = 0.04 * ac;
                let hmin = (0.25 * vertical).max(0.001 * ac);
                r.add(
                    "wall steel",
                    "EN1992-1-1 9.6.2–3",
                    (min / vertical).max(vertical / max).max(hmin / horizontal),
                    &[
                        ("min", min),
                        ("max", max),
                        ("vertical", vertical),
                        ("horizontal", horizontal),
                        ("hmin", hmin),
                    ],
                )?;
                self.reinforced([fck, fyk, d, vertical, creep, rm], a, g, r)
            }
        }
    }

    fn plain(&self, fcd_pl: f64, a: &WallLoad, r: &mut Rows) -> Result {
        let ac = 1000. * self.t;
        positive(&[fcd_pl]).map_err(|_| "invalid plain design strength")?;
        let lambda = self.l0 * libm::sqrt(12.) / self.t;
        require(lambda <= 86., "plain wall slenderness above 86")?;
        r.add(
            "slenderness",
            "EN1992-1-1 12.6.5",
            lambda / 86.,
            &[("lambda", lambda)],
        )?;
        let x = 1. - 2. * a.e.abs() / self.t;
        let phi = x.min(1.14 * x - 0.02 * self.l0 / self.t);
        require(
            phi > 0.,
            "plain wall eccentricity or slenderness exhausts resistance",
        )?;
        let nr = phi * ac * fcd_pl;
        r.add(
            "plain wall",
            "EN1992-1-1 12.6.5.2",
            a.n / nr,
            &[("n", a.n), ("e", a.e), ("phi", phi), ("nrd", nr)],
        )
    }
    fn reinforced(&self, data: [f64; 6], a: &WallLoad, g: &Annex, r: &mut Rows) -> Result {
        let [fck, fyk, d, area, creep, rm] = data;
        let ac = 1000. * self.t;
        require(area < ac, "steel exceeds wall area")?;
        let fc = g.alpha_cc * fck / g.gamma_c;
        let fs = fyk / g.gamma_s;
        let nr = (ac - area) * fc + area * fs.min(400.);
        r.add(
            "axial",
            "EN1992-1-1 6.1",
            a.n / nr,
            &[("n", a.n), ("nr", nr)],
        )?;
        // EN1992-1-1 5.8.3.1(1): rm is 1 where the moment comes mainly from imperfections.
        let e = a.e.abs();
        let ei = self.l0 / 400.;
        let governed = e <= ei || e + ei < 20_f64.max(self.t / 30.);
        let rm = if governed { 1. } else { rm };
        let column = Column {
            lengths: [self.l0; 2],
            height: None,
            factor_a: None,
            creep,
            rm,
            dz: d,
        };
        let values = [self.t, d, fck, fs, a.n / (ac * fc), area * fs / (ac * fc)];
        let my = column.moment(values, 0, a.n, a.n * a.e.abs(), true, r)?;
        let y = d - self.t / 2.;
        let strip = Concrete {
            b: 1000.,
            h: self.t,
            d,
            fck,
            fyk,
            bars: vec![[0., y, area / 2.], [0., -y, area / 2.]],
            links: None,
            column: None,
            span: None,
        };
        strip.section(
            &Action {
                n: a.n,
                my,
                ..Default::default()
            },
            fc,
            fs,
            nr,
            r,
        )
    }
}
