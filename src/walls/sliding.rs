// Sliding of a facing wall across its thickness, in every bed joint from the roof to the base.
// Rules and sources are in docs/masonry-wind.md.
use super::{
    joint::Joint,
    masonry::{Masonry, FRICTION},
    strip::{ratio, Strip},
};
use crate::{Result, Rows};

/// Uneven shear over the thickness. It divides the bond and the tested friction.
const UNEVEN: f64 = 1.5;

/// The joint nearest to sliding under one restraint at the base.
#[derive(Clone, Copy)]
pub(super) struct Sliding {
    height: f64,
    n: f64,
    v: f64,
    /// Thickness and length that stay pressed.
    tc: f64,
    lc: f64,
    friction: f64,
    vrd: f64,
    pub ratio: f64,
}

impl Masonry {
    fn slide(&self, j: &Joint, strip: &Strip, mb: f64) -> Sliding {
        let v = strip.push(j.below, mb);
        let m = strip.bend(j.below, mb);
        let e = if m > 0. { ratio(m, j.n) } else { 0. };
        let tc = (3. * (self.t / 2. - e)).clamp(0., self.t);
        let friction = (j.friction / UNEVEN).min(FRICTION);
        // Nothing holds a joint whose resultant leaves the piece.
        let pressed = if tc * j.lc > 0. { j.n } else { 0. };
        let vrd = (j.bond / UNEVEN * tc * j.lc + friction * pressed) / self.gamma_v;
        Sliding {
            height: strip.height(j.below),
            n: j.n,
            v,
            tc,
            lc: j.lc,
            friction,
            vrd,
            ratio: if v > 0. { ratio(v, vrd) } else { 0. },
        }
    }

    pub(super) fn sliding(&self, strip: &Strip, mb: f64) -> Sliding {
        strip
            .joints
            .iter()
            .map(|j| self.slide(j, strip, mb))
            .reduce(Sliding::worse)
            .expect("a wall has joints")
    }
}

impl Sliding {
    pub fn worse(self, other: Self) -> Self {
        if other.ratio > self.ratio {
            other
        } else {
            self
        }
    }

    pub fn report(&self, r: &mut Rows) -> Result {
        r.add(
            "sliding across",
            "EN1996-1-1 3.6.2 / 6.2",
            self.ratio,
            &[
                ("height", self.height),
                ("n", self.n),
                ("v", self.v),
                ("tc", self.tc),
                ("lc", self.lc),
                ("friction", self.friction),
                ("vrd", self.vrd),
            ],
        )
    }
}
