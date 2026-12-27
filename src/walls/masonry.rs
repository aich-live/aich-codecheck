// Single leaf, fully bedded masonry with filled perpends.
// Effective lengths and total design eccentricities come from the caller.
use super::wind::Wind;
use crate::{positive, require, Deserialize, Result, Rows};
use libm::{exp, pow, sqrt};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Masonry {
    pub t: f64,
    pub length: f64,
    pub hef: f64,
    pub modulus: f64,
    pub gamma_m: f64,
    pub gamma_v: f64,
    pub group: u8,
    pub fb: f64,
    pub fk: Option<f64>,
    pub mortar: Option<Mortar>,
    /// Of the joint at the base, with any membrane in it.
    pub fvk0: f64,
    /// Of the weakest joint above the base. Without it fvk0 holds for every joint.
    pub fvk0_above: Option<f64>,
    /// Real coefficient of friction of the joint at the base, as tested. Not the reduced 0.4 of the code.
    /// 0.6 for a mortar joint. Wind needs it.
    pub tested_friction: Option<f64>,
    /// Of the joints above the base. Without it tested_friction holds for every joint.
    pub tested_friction_above: Option<f64>,
    /// Final creep coefficient. Wind needs it for a slender wall.
    pub creep: Option<f64>,
    /// Bending strength across the bed joints. Refused, because no check counts it.
    pub fxk1: Option<f64>,
    pub bearing: Option<Bearing>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mortar {
    pub fm: f64,
    pub k: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bearing {
    pub width: f64,
    pub a1: f64,
    pub hc: f64,
    pub lefm: f64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasonryLoad {
    pub n: [f64; 3],
    pub e: [f64; 3],
    pub beam: f64,
    /// Mid-height force and eccentricity within the spread below the beam.
    pub under: Option<Under>,
    /// Without it the report has no row for wind.
    pub wind: Option<Wind>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Under {
    pub n: f64,
    pub e: f64,
}

/// Coefficient of EN 1996-1-1 §3.6.2, the most that a joint is given.
pub(super) const FRICTION: f64 = 0.4;

/// Annex G: u and the reduction factor at e/t = x. Ends have no slenderness.
pub(super) fn reduction(x: f64, lambda: Option<f64>) -> [f64; 2] {
    let u = lambda.map_or(0., |l| (l - 0.063) / (0.73 - 1.17 * x));
    [u, (1. - 2. * x) * exp(-0.5 * u * u)]
}

impl Masonry {
    fn strength(&self) -> Result<f64> {
        require((1..=4).contains(&self.group), "unit group outside 1–4")?;
        positive(&[self.fb, self.gamma_m, self.gamma_v, self.modulus])
            .map_err(|_| "invalid unit strength, partial factor or modulus")?;
        let bond = [self.fvk0, self.fvk0_above.unwrap_or(0.)];
        require(
            bond.iter().all(|f| f.is_finite() && *f >= 0.),
            "invalid fvk0 or fvk0_above",
        )?;
        let friction = [self.tested_friction, self.tested_friction_above];
        require(
            friction.iter().flatten().all(|f| (0. ..=1.).contains(f)),
            "tested_friction or tested_friction_above outside 0 to 1",
        )?;
        require(
            self.creep.iter().all(|c| c.is_finite() && *c >= 0.),
            "invalid creep coefficient",
        )?;
        require(
            self.fxk1.is_none(),
            "fxk1 is not used: a wall is held by its weight and its joints carry no tension",
        )?;
        match (&self.fk, &self.mortar) {
            (Some(f), None) if *f > 0. && f.is_finite() => Ok(*f),
            (None, Some(m)) => {
                positive(&[m.k, m.fm]).map_err(|_| "invalid K or mortar strength")?;
                let (unit_limit, mortar_limit) = match self.group {
                    1 => (75., 2. * self.fb),
                    2 => (35., self.fb),
                    _ => (15., self.fb),
                };
                require(
                    self.fb <= unit_limit && m.fm <= 20. && m.fm <= mortar_limit,
                    "general purpose mortar or unit strength outside formula range",
                )?;
                Ok(m.k * pow(self.fb, 0.7) * pow(m.fm, 0.3))
            }
            _ => Err("supply either positive fk or general purpose mortar".into()),
        }
    }

    pub(crate) fn run(&self, a: &MasonryLoad, r: &mut Rows) -> Result {
        let fk = self.strength()?;
        positive(&[self.t, self.length, self.hef]).map_err(|_| "invalid masonry dimensions")?;
        positive(&a.n).map_err(|_| "compression required at all three sections")?;
        let area = self.t * self.length;
        require(
            area >= 100000.,
            "small masonry area below 0.1 m² unsupported",
        )?;
        let fd = fk / self.gamma_m;
        let slender = self.hef / self.t;
        let lambda = slender * sqrt(fk / self.modulus);
        require(
            slender <= 27. && lambda >= 0.063,
            "outside slenderness range (hef/t <= 27, lambda >= 0.063)",
        )?;
        r.add(
            "slenderness",
            "EN1996-1-1 5.5.1.4",
            slender / 27.,
            &[
                ("hef_t", slender),
                ("lambda", lambda),
                ("fk", fk),
                ("fd", fd),
            ],
        )?;
        self.vertical(a, lambda, area * fd, r)?;
        self.local(a, lambda, fd, r)?;
        match &a.wind {
            Some(wind) => self.wind(wind, fk, r),
            None => Ok(()),
        }
    }
    fn vertical(&self, a: &MasonryLoad, lambda: f64, base: f64, r: &mut Rows) -> Result {
        for (i, name) in ["top", "middle", "bottom"].into_iter().enumerate() {
            self.section(name, [a.n[i], a.e[i]], (i == 1).then_some(lambda), base, r)?;
        }
        Ok(())
    }

    /// Mid-height sections pass their slenderness. Ends have none.
    fn section(
        &self,
        name: &'static str,
        [n, e]: [f64; 2],
        lambda: Option<f64>,
        base: f64,
        r: &mut Rows,
    ) -> Result {
        require(e.abs() < self.t / 2., "eccentricity outside wall")?;
        let x = (e.abs() / self.t).max(0.05);
        let [u, phi] = reduction(x, lambda);
        let nr = phi * base;
        r.add(
            name,
            "EN1996-1-1 6.1.2 / Annex G",
            n / nr,
            &[
                ("n", n),
                ("e", x * self.t),
                ("u", u),
                ("phi", phi),
                ("nrd", nr),
            ],
        )
    }

    // The 60° spread to mid-height, cut off at the wall ends.
    fn spread(&self, b: &Bearing) -> f64 {
        let reach = b.hc / 2. / sqrt(3.);
        b.width + reach.min(b.a1) + reach.min(self.length - b.width - b.a1)
    }

    fn local(&self, a: &MasonryLoad, lambda: f64, fd: f64, r: &mut Rows) -> Result {
        let beam = a.beam;
        let Some(b) = &self.bearing else {
            return require(beam == 0. && a.under.is_none(), "missing bearing geometry");
        };
        positive(&[b.width, b.hc, b.lefm]).map_err(|_| "invalid bearing dimensions")?;
        require(
            beam >= 0. && b.a1 >= 0. && 2. * b.a1 + b.width <= self.length && b.lefm <= self.length,
            "invalid beam load, end distance or effective length",
        )?;
        // 0.5% admits a published length rounded to 10 mm.
        require(
            b.lefm <= 1.005 * self.spread(b),
            "effective length exceeds the 60 degree spread below the bearing",
        )?;
        if beam > 0. {
            let under = a
                .under
                .as_ref()
                .ok_or("missing mid-height force under the beam")?;
            require(
                under.n.is_finite() && under.n >= beam && under.e.is_finite(),
                "force under the beam must include the beam load",
            )?;
            let base = self.t * b.lefm * fd;
            let load = [under.n, under.e];
            self.section("middle under beam", load, Some(lambda), base, r)?;
        }
        let ratio = b.width / b.lefm;
        require(ratio <= 0.45, "bearing area ratio above 0.45")?;
        let x = b.a1 / b.hc;
        let beta = if self.group == 1 {
            ((1. + 0.3 * x) * (1.5 - 1.1 * ratio)).clamp(1., (1.25 + x / 2.).min(1.5))
        } else {
            1.
        };
        let ab = b.width * self.t;
        let nr = beta * ab * fd;
        r.add(
            "beam bearing",
            "EN1996-1-1 6.1.3 (6.10–11)",
            beam / nr,
            &[
                ("ab", ab),
                ("area_ratio", ratio),
                ("beta", beta),
                ("beam", beam),
                ("nrd", nr),
            ],
        )
    }
}
