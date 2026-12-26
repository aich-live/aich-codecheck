// Shear in the plane of a masonry piece. Every bed joint carries the same force on the length that
// stays pressed, from the joint below the roof to the one at the base.
use super::{
    masonry::{Masonry, FRICTION},
    strip::{ratio, share, Strip, SECTIONS},
    wind::InPlane,
};
use crate::{Result, Rows};

/// Edge strain up to which an opened joint keeps its bond.
const STRAIN: f64 = 1e-4;

/// Stated initial strength and friction of a joint.
#[derive(Clone, Copy)]
struct Stated {
    fvk0: f64,
    friction: f64,
}

struct Joint {
    /// Distance from the roof over the height.
    below: f64,
    n: f64,
    lc: f64,
    /// At the opened edge under the characteristic forces, none if it is unknown.
    strain: Option<f64>,
    stated: Stated,
    /// The part of the initial strength that counts.
    bond: f64,
    sigma: f64,
    fvk: f64,
}

impl Masonry {
    /// Length that stays pressed under a linear pressure without tension.
    fn pressed(&self, m: f64, n: f64) -> f64 {
        let e = if m > 0. { ratio(m, n) } else { 0. };
        (3. * (self.length / 2. - e)).clamp(0., self.length)
    }

    /// The characteristic force has the same distribution over the height as the design force.
    fn strain(&self, a: &InPlane, strip: &Strip, below: f64) -> Option<f64> {
        let s = a.service?;
        let n = s.n * strip.force(below) / strip.force(1.);
        let lc = self.pressed(strip.moment(s.v, s.n, below), n);
        let edge = 2. * n / (lc * self.t) / self.modulus;
        (lc > 0.).then_some(edge * (self.length / lc - 1.))
    }

    fn joint(&self, a: &InPlane, strip: &Strip, below: f64, stated: Stated) -> Joint {
        let n = strip.force(below);
        let lc = self.pressed(strip.along(below), n);
        let strain = if lc < self.length {
            self.strain(a, strip, below)
        } else {
            Some(0.)
        };
        let held = strain.is_some_and(|s| s <= STRAIN);
        let bond = if held { stated.fvk0 } else { 0. };
        let sigma = if lc > 0. { n / (self.t * lc) } else { 0. };
        Joint {
            below,
            n,
            lc,
            strain,
            stated,
            bond,
            sigma,
            fvk: (bond + stated.friction * sigma).min(0.065 * self.fb),
        }
    }

    /// The highest joint without bond, where the joints lose it on the way down.
    fn unbonded(&self, a: &InPlane, strip: &Strip, stated: Stated) -> Option<Joint> {
        let held = |x: f64| {
            let strain = self.joint(a, strip, x, stated).strain;
            strain.is_some_and(|s| s <= STRAIN)
        };
        let (mut high, mut low) = (0., 1.);
        if !held(high) || held(low) {
            return None;
        }
        for _ in 0..40 {
            let x = (high + low) / 2.;
            if held(x) {
                high = x;
            } else {
                low = x;
            }
        }
        Some(self.joint(a, strip, low, stated))
    }

    /// The joint with the least resistance. The height of a course is unknown, so the first joint
    /// above the base is taken right on it.
    pub(super) fn shear(&self, a: &InPlane, strip: &Strip, r: &mut Rows) -> Result {
        let base = Stated {
            fvk0: self.fvk0,
            friction: self.friction.unwrap_or(FRICTION),
        };
        let above = Stated {
            fvk0: self.fvk0_above.unwrap_or(base.fvk0),
            friction: self.friction_above.unwrap_or(base.friction),
        };
        let j = (0..=SECTIONS)
            .map(|i| self.joint(a, strip, share(i), above))
            .chain(self.unbonded(a, strip, above))
            .fold(self.joint(a, strip, 1., base), |j, k| {
                if k.fvk * k.lc < j.fvk * j.lc {
                    k
                } else {
                    j
                }
            });
        let c = (1. + 0.5 * (a.arm / self.length - 1.)).clamp(1., 1.5);
        let vr = j.fvk * self.t * j.lc / self.gamma_v / c;
        let mut values = vec![
            ("height", strip.height(j.below)),
            ("n", j.n),
            ("lc", j.lc),
            ("sigma", j.sigma),
            ("fvk0", j.stated.fvk0),
            ("friction", j.stated.friction),
            ("bond", j.bond),
            ("cap", 0.065 * self.fb),
            ("fvk", j.fvk),
            ("c", c),
            ("vrd", vr),
            ("v", a.v),
        ];
        values.extend(j.strain.map(|s| ("strain", s)));
        let v = a.v.abs();
        let u = if v > 0. { ratio(v, vr) } else { 0. };
        r.add("in-plane shear", "EN1996-1-1 3.6.2 / 6.2", u, &values)
    }
}
