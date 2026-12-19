// Fork-supported transverse diagrams and specified moment factors.
// Station input covers one unbraced length at quarter points.
use super::*;

fn station_factor(actions: &[Action]) -> Result<f64> {
    let [a, b, c, d, e] = actions else {
        return Err("expected five quarter-point stations".into());
    };
    if a.my != 0. || e.my != 0. || c.my == 0. || b.my != d.my {
        return Ok(1.);
    }
    Ok(if b.my == 0.75 * c.my {
        1.127
    } else if b.my == 0.5 * c.my {
        1.348
    } else {
        1.
    })
}

pub(super) fn unity() -> f64 {
    1.
}
#[derive(Clone, Default, Deserialize)]
pub enum Load {
    C1(f64),
    Stations,
    #[default]
    UniformMoment,
    Distributed(f64),
    Midpoint(f64),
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
        let (c1, z) = match *load {
            Load::C1(c) => {
                positive(&[c])?;
                (c, 0.)
            }
            Load::Stations => (station_factor(actions)?, 0.),
            Load::UniformMoment => (1., 0.),
            Load::Distributed(z) => (1.127, 0.454 * z),
            Load::Midpoint(z) => (1.348, 0.63 * z),
        };
        if !matches!(load, Load::UniformMoment | Load::C1(_)) {
            require(
                k == 1. && kw == 1.,
                "transverse loads require fork supports",
            )?
        }
        let scale = PI / (k * length);
        let p = scale * scale * 210000. * iz;
        Ok(c1 * p * (sqrt((k / kw) * (k / kw) * iw / iz + 81000. * it / p + z * z) - z))
    }
}
