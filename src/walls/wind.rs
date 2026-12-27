// A masonry piece under wind: overturning and shear in its plane, and the wall that faces the wind.
// Rules, sources and limits are in docs/masonry-wind.md.
use super::{masonry::Masonry, state::Section, strip::Strip};
use crate::{positive, require, Deserialize, Result, Rows};

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wind {
    pub in_plane: InPlane,
    pub facing: Facing,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InPlane {
    /// Shear at the base and the height of its resultant above the base.
    pub v: f64,
    pub arm: f64,
    /// Further moment, taken as constant over the height.
    pub m: f64,
    /// Permanent force at the base after its favourable factor.
    pub n: f64,
    /// Largest force at the base in the same wind case.
    pub n_max: f64,
    /// Distance of n from the middle of the piece.
    pub offset: f64,
    /// Characteristic forces. Without them an opened joint counts no bond.
    pub service: Option<Service>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub v: f64,
    pub n: f64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Facing {
    /// Design pressure or suction across the wall.
    pub q: f64,
    /// Length of facade that brings its wind to the piece.
    pub width: f64,
    pub h: f64,
    /// Permanent force from the roof, for the whole piece.
    pub n_top: f64,
    /// Permanent weight of the piece over its whole height.
    pub weight: f64,
    /// Distance of the roof load from the middle of the wall.
    pub e_top: f64,
    pub top: Top,
    pub base: Base,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Top {
    Tied,
    Free,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Base {
    Pinned,
    Bears,
}

impl InPlane {
    fn accept(&self) -> Result {
        let s = self.service.unwrap_or(Service { v: self.v, n: 1. });
        let all = [self.v, self.m, self.offset, s.v];
        require(
            all.iter().all(|x| x.is_finite()),
            "nonfinite in-plane action",
        )?;
        positive(&[self.n, s.n]).map_err(|_| "no permanent force presses the piece")?;
        require(
            s.v != 0. || self.v == 0.,
            "the characteristic shear is zero while v is not",
        )?;
        require(
            self.n_max.is_finite() && self.n_max >= self.n,
            "n_max is below n",
        )?;
        require(
            self.arm.is_finite() && self.arm >= 0. && (self.arm > 0. || self.v == 0.),
            "an in-plane force needs its height above the base as arm",
        )
    }
}

impl Facing {
    fn accept(&self, length: f64) -> Result {
        require(
            self.top == Top::Tied,
            "nothing holds the top of the wall, a cantilever is outside this strip",
        )?;
        require(
            self.q.is_finite() && self.e_top.is_finite(),
            "nonfinite wind pressure or roof eccentricity",
        )?;
        positive(&[self.h, self.weight]).map_err(|_| "invalid height or weight of the wall")?;
        require(
            self.n_top.is_finite() && self.n_top >= 0.,
            "uplift at the roof puts the joints in tension",
        )?;
        require(
            self.width.is_finite() && self.width >= length,
            "the wind width is shorter than the piece",
        )
    }
}

impl Masonry {
    fn accept(&self, a: &Wind) -> Result {
        a.in_plane.accept()?;
        a.facing.accept(self.length)?;
        // 0.5% admits forces rounded by the caller.
        let (n, sum) = (a.in_plane.n, a.facing.n_top + a.facing.weight);
        require(
            (n - sum).abs() <= 0.005 * n,
            "in-plane n differs from n_top plus weight",
        )?;
        require(
            a.facing.h <= 27. * self.t,
            "facing wall outside slenderness range (h/t <= 27)",
        )?;
        require(
            self.creep.is_some() || a.facing.h.max(self.hef) <= 12. * self.t,
            "a wall with h/t above 12 needs its final creep coefficient as creep",
        )
    }

    pub(super) fn wind(&self, a: &Wind, fk: f64, r: &mut Rows) -> Result {
        self.accept(a)?;
        let friction = self.tested_friction.ok_or(
            "wind needs tested_friction, the real coefficient of the joint at the base: 0.6 for mortar, \
             for a membrane its tested value",
        )?;
        let strip = |extra: f64| Strip::new(self, a, [fk, friction], extra);
        let least = strip(0.);
        let extra = a.in_plane.n_max - a.in_plane.n;
        let mut state = least.check();
        if extra > 0. {
            state = state.worse(strip(extra).check());
        }
        self.across(&state.facing, &least, r)?;
        self.along(&state.turning, &least, r)?;
        self.shear(&a.in_plane, &least, r)?;
        state.sliding.report(r)
    }

    fn across(&self, s: &Section, strip: &Strip, r: &mut Rows) -> Result {
        r.add(
            "facing wall",
            "EN1996-1-1 6.1.2.2 / Annex G",
            s.ratio,
            &[
                ("height", strip.height(s.below)),
                ("n", s.n),
                ("m", s.m),
                ("e", s.m / s.n),
                ("ei", strip.bow),
                ("ek", strip.creep(s.m / s.n + strip.bow)),
                ("limit", s.limit),
                ("mb", s.mb),
                ("lambda", strip.lambda),
            ],
        )
    }

    fn along(&self, s: &Section, strip: &Strip, r: &mut Rows) -> Result {
        r.add(
            "overturning",
            "EN1996-1-1 6.1.2.2",
            s.ratio,
            &[
                ("height", strip.height(s.below)),
                ("n", s.n),
                ("m", s.m),
                ("e", s.m / s.n),
                ("phi", s.phi),
                ("mb", s.mb),
                ("mrd", s.limit),
            ],
        )
    }
}
