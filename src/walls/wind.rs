// A masonry piece under wind: overturning and shear in its plane, and the wall that faces the wind.
// Rules, sources and limits are in docs/masonry-wind.md.
use super::{
    masonry::Masonry,
    strip::{ratio, worst, Section, Strip},
};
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
    /// Characteristic forces. Without them an opened joint counts no fvk0.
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

/// Edge strain up to which an opened joint keeps its bond.
const STRAIN: f64 = 1e-4;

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
        )
    }

    pub(super) fn wind(&self, a: &Wind, fk: f64, r: &mut Rows) -> Result {
        self.accept(a)?;
        let least = Strip::new(self, a, fk, 0.);
        let extra = a.in_plane.n_max - a.in_plane.n;
        let [mut facing, mut turning] = least.check();
        if extra > 0. {
            let [f, t] = Strip::new(self, a, fk, extra).check();
            (facing, turning) = (worst(facing, f), worst(turning, t));
        }
        let height = |s: &Section| a.facing.h * (1. - s.below);
        r.add(
            "facing wall",
            "EN1996-1-1 6.1.2.2 / Annex G",
            facing.ratio,
            &[
                ("height", height(&facing)),
                ("n", facing.n),
                ("m", facing.m),
                ("e", facing.m / facing.n),
                ("ei", least.bow),
                ("limit", facing.limit),
                ("mb", facing.mb),
                ("lambda", least.lambda),
            ],
        )?;
        r.add(
            "overturning",
            "EN1996-1-1 6.1.2.2",
            turning.ratio,
            &[
                ("height", height(&turning)),
                ("n", turning.n),
                ("m", turning.m),
                ("e", turning.m / turning.n),
                ("phi", turning.phi),
                ("mb", turning.mb),
                ("mrd", turning.limit),
            ],
        )?;
        self.shear(&a.in_plane, &least, r)
    }

    /// Length that stays pressed under a linear pressure without tension.
    fn pressed(&self, e: f64) -> f64 {
        (3. * (self.length / 2. - e)).clamp(0., self.length)
    }

    /// Strain at the opened edge under the characteristic forces, none if the piece turns over.
    fn strain(&self, a: &InPlane) -> Option<f64> {
        let s = a.service?;
        let e = (s.v.abs() * a.arm + a.m.abs()) / s.n + a.offset.abs();
        let lc = self.pressed(e);
        let edge = 2. * s.n / (lc * self.t) / self.modulus;
        (lc > 0.).then(|| edge * (self.length / lc - 1.))
    }

    /// At the base, on the pressed length only.
    fn shear(&self, a: &InPlane, strip: &Strip, r: &mut Rows) -> Result {
        let n = strip.force(1.);
        let lc = self.pressed(strip.along(1.) / n);
        let strain = if lc < self.length {
            self.strain(a)
        } else {
            Some(0.)
        };
        let bond = if strain.is_some_and(|s| s <= STRAIN) {
            self.fvk0
        } else {
            0.
        };
        let area = self.t * lc;
        let sigma = if lc > 0. { n / area } else { 0. };
        let cap = 0.065 * self.fb;
        let fvk = (bond + 0.4 * sigma).min(cap);
        let c = (1. + 0.5 * (a.arm / self.length - 1.)).clamp(1., 1.5);
        let vr = fvk * area / self.gamma_v / c;
        let mut values = vec![
            ("lc", lc),
            ("sigma", sigma),
            ("bond", bond),
            ("cap", cap),
            ("fvk", fvk),
            ("c", c),
            ("vrd", vr),
            ("v", a.v),
        ];
        values.extend(strain.map(|s| ("strain", s)));
        let v = a.v.abs();
        let u = if v > 0. { ratio(v, vr) } else { 0. };
        r.add("in-plane shear", "EN1996-1-1 3.6.2 / 6.2", u, &values)
    }
}
