// Fork-supported transverse diagrams and specified moment factors.
// Station input covers one unbraced length at quarter points.
use super::*;

pub(super) fn unity() -> f64 {
    1.
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Load {
    C1 { factor: f64, c2: f64, zg: f64 },
    Stations { c2: f64, zg: f64 },
    UniformMoment,
    Distributed(f64),
    Midpoint(f64),
}
impl Load {
    fn factors(&self, count: usize, k: f64, kw: f64) -> Result<(f64, f64)> {
        let (c1, c2, zg) = match *self {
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
        positive(&[length, k, kw, it])?;
        require(iw >= 0., "negative warping constant")?;
        let (c1, z) = load.factors(actions.len(), k, kw)?;
        let scale = PI / (k * length);
        let p = scale * scale * 210000. * iz;
        Ok(c1 * p * (sqrt((k / kw) * (k / kw) * iw / iz + 81000. * it / p + z * z) - z))
    }
}
