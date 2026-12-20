// Fork-supported transverse diagrams and specified moment factors.
// Station input covers one unbraced length at quarter points.
use super::*;

pub(super) fn unity() -> f64 {
    1.
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Load {
    #[serde(deserialize_with = "free_end")]
    FreeEnd {
        hs: f64,
        factor: f64,
        c2: f64,
        zg: f64,
    },
    C1 {
        factor: f64,
        c2: f64,
        zg: f64,
    },
    Stations {
        c2: f64,
        zg: f64,
    },
    UniformMoment,
    Distributed(f64),
    Midpoint(f64),
}

fn free_end<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<(f64, f64, f64, f64), D::Error> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Fields {
        hs: f64,
        factor: f64,
        c2: f64,
        zg: f64,
        #[serde(
            default,
            rename = "backspan",
            alias = "backspan_stiffness",
            alias = "backspan_restraint",
            alias = "adjacent_span",
            alias = "adjacent_span_stiffness",
            alias = "adjacent_span_restraint",
            deserialize_with = "reject_backspan"
        )]
        _unsupported: (),
    }
    let f = Fields::deserialize(deserializer)?;
    Ok((f.hs, f.factor, f.c2, f.zg))
}

fn reject_backspan<'de, D: serde::Deserializer<'de>>(_: D) -> std::result::Result<(), D::Error> {
    Err(serde::de::Error::custom(
        "EN1993-1-1 6.3.2: FreeEnd excludes backspan or adjacent-span restraint",
    ))
}

impl Load {
    fn factors(&self, count: usize, k: f64, kw: f64) -> Result<(f64, f64)> {
        let (c1, c2, zg) = match *self {
            Self::FreeEnd { factor, c2, zg, .. } => {
                require(
                    k == 2. && kw == 1. && factor.is_finite() && factor > 0.
                        && c2.is_finite() && c2 >= 0. && (zg == 0. || c2 > 0.) && zg.is_finite(),
                    "EN1993-1-1 6.3.2: FreeEnd needs k=2, kw=1 and verified C1, C2 for the load height",
                )?;
                return Ok((factor, c2 * zg));
            }
            Self::C1 { factor, c2, zg } => (factor, c2, zg),
            Self::Stations { c2, zg } => {
                require(count == 5, "expected five quarter-point stations")?;
                (1., c2, zg)
            }
            Self::UniformMoment => return Ok((1., 0.)),
            Self::Distributed(z) => (1.127, 0.454, z),
            Self::Midpoint(z) => (1.348, 0.63, z),
        };
        // SN003b Table 3.1 peaks at psi = -0.75.
        require((1.0..=2.57).contains(&c1), "C1 outside 1 to 2.57")?;
        require(c2 > 0. || (c2 == 0. && zg == 0.), "invalid C2")?;
        if !matches!(self, Self::C1 { .. }) || c1 > 1. || zg != 0. {
            require(k == 1. && kw == 1., "load requires fork supports")?;
        }
        Ok((c1, c2 * zg))
    }
}

impl Critical {
    pub(super) fn moment(&self, iz: f64, actions: &[Action]) -> Result<f64> {
        let &Self::Computed {
            length,
            k,
            kw,
            it,
            iw,
            ref load,
        } = self
        else {
            if let Self::Input(m) = self {
                positive(&[*m])?;
                return Ok(*m);
            }
            unreachable!()
        };
        if let Load::FreeEnd { hs, .. } = load {
            let parameter = PI * hs / (2. * length) * sqrt(210000. * iz / (81000. * it));
            require(
                (0.1..=2.5).contains(&parameter) && length > 0. && it > 0. && iw >= 0.,
                "EN1993-1-1 6.3.2: require positive length, It, hs, nonnegative Iw and 0.1 <= K <= 2.5",
            )?;
        }
        positive(&[length, k, kw, it])?;
        require(iw >= 0., "negative warping constant")?;
        let (c1, z) = load.factors(actions.len(), k, kw)?;
        let scale = PI / (k * length);
        let p = scale * scale * 210000. * iz;
        if matches!(load, Load::FreeEnd { .. }) {
            let b = (k / kw).powi(2) * iw / iz + 81000. * it / p;
            let root = libm::hypot(sqrt(b), z);
            let m = c1 * p * if z > 0. { b / (root + z) } else { root - z };
            require(
                m.is_finite() && m > 0.,
                "EN1993-1-1 6.3.2: invalid free-end Mcr",
            )?;
            return Ok(m);
        }
        Ok(c1 * p * (sqrt((k / kw) * (k / kw) * iw / iz + 81000. * it / p + z * z) - z))
    }
}
