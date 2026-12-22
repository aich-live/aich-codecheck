// Continuous centred strip under a wall, per metre of run.
// Integrate linear contact pressure from the more heavily loaded toe.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Footing {
    pub width: f64,
    pub wall: f64,
    pub allowable: f64,
    pub design: FootingDesign,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum FootingDesign {
    Reinforced {
        section: Material,
        x: Strip,
    },
    Plain {
        h: f64,
        fctd_pl: f64,
        fcvd: f64,
        acc: f64,
    },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FootingLoad {
    pub n: f64,
    pub e: f64,
}

impl Footing {
    pub(crate) fn run(&self, a: &FootingLoad, g: &Annex, r: &mut Rows) -> Result {
        let b = self.width;
        positive(&[b, self.wall, self.allowable, a.n])
            .map_err(|_| "invalid footing dimensions, allowable or compression")?;
        require(self.wall < b, "wall must be narrower than footing")?;
        let e = a.e.abs();
        let dx = 6. * e / b;
        require(dx <= 1., "partial contact outside middle third")?;
        let q = a.n / (1000. * b);
        let peak = q * (1. + dx);
        let effective = a.n / (1000. * (b - 2. * e));
        r.add(
            "full contact",
            "Elastic base, no uplift",
            dx,
            &[("qmin", q * (1. - dx)), ("qmax", peak)],
        )?;
        r.add(
            "bearing",
            "EN1997-1 6.5.2, Annex D effective area",
            peak.max(effective) / self.allowable,
            &[("e", e), ("qeff", effective), ("allowable", self.allowable)],
        )?;
        let arm = (b - self.wall) / 2.;
        let gradient = 2. * q * dx / b;
        let m = 1000. * arm * arm * (peak / 2. - gradient * arm / 6.);
        let shear = |l: f64| 1000. * l * (peak - gradient * l / 2.);
        match &self.design {
            FootingDesign::Reinforced { section, x } => {
                require(
                    x.span.is_none() && x.top.is_none(),
                    "footing requires bottom strip only",
                )?;
                let v = shear((arm - x.d).max(0.));
                Design { mat: section, g }.strip(x, 1., [m, 0., v], r)
            }
            FootingDesign::Plain {
                h,
                fctd_pl,
                fcvd,
                acc,
            } => plain([*h, *fctd_pl, *fcvd, *acc], [arm, peak, m, shear(arm)], r),
        }
    }
}

fn plain(material: [f64; 4], loads: [f64; 4], r: &mut Rows) -> Result {
    positive(&material).map_err(|_| "invalid plain footing depth, strengths or shear area")?;
    let [h, ft, fv, acc] = material;
    let [arm, peak, m, v] = loads;
    require(acc <= 1000. * h, "shear area exceeds gross section")?;
    // EN1992-1-1 12.6.3 without axial compression: fcvd is at most fctd,pl.
    require(
        fv <= ft,
        "plain shear strength exceeds plain tensile strength",
    )?;
    let mr = ft * 1000. * h * h / 6.;
    r.add(
        "plain flexure",
        "EN1992-1-1 12.6.1 elastic screen",
        m / mr,
        &[("med", m), ("mrd", mr)],
    )?;
    let tau = 1.5 * v / acc;
    r.add(
        "plain shear",
        "EN1992-1-1 12.6.3",
        tau / fv,
        &[("v", v), ("tau", tau), ("fcvd", fv)],
    )?;
    let limit = 0.85 * h / sqrt(3. * peak / ft);
    r.add(
        "projection",
        "EN1992-1-1 12.9.3",
        arm / limit,
        &[("arm", arm), ("limit", limit), ("qmax", peak)],
    )
}
