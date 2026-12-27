// One masonry piece under one vertical force: a strip from floor to roof across the wall and,
// with the same forces, the piece turning over in its plane. Joints carry no tension.
use super::{
    joint::Joint,
    masonry::{reduction, Masonry},
    state::{worst, Section, State},
    wind::{Base, Wind},
};
use libm::sqrt;

pub(super) const SECTIONS: usize = 60;
/// Steps of the restraint at a bearing base between nothing and its limit.
const SHARES: usize = 4;

/// Demand without resistance gives the largest finite number.
pub(super) fn ratio(demand: f64, resistance: f64) -> f64 {
    if resistance > 0. {
        demand / resistance
    } else {
        f64::MAX
    }
}

fn centre(x: f64, lambda: f64) -> f64 {
    if x < 0.5 {
        reduction(x.max(0.05), Some(lambda))[1]
    } else {
        0.
    }
}

/// Eccentricity over thickness at which the mid-height factor still carries the force.
fn widest(target: f64, lambda: f64) -> f64 {
    if centre(0.05, lambda) <= target {
        return 0.;
    }
    let (mut low, mut high) = (0.05, 0.5);
    for _ in 0..60 {
        let x = (low + high) / 2.;
        if centre(x, lambda) > target {
            low = x;
        } else {
            high = x;
        }
    }
    low
}

pub(super) fn share(i: usize) -> f64 {
    i as f64 / SECTIONS as f64
}

pub(super) struct Strip<'a> {
    wall: &'a Masonry,
    a: &'a Wind,
    /// Force from the roof.
    roof: f64,
    /// Area times design strength.
    squash: f64,
    pub lambda: f64,
    /// Initial eccentricity.
    pub bow: f64,
    /// Creep eccentricity over the root of t times the other eccentricities.
    flow: f64,
    limits: Vec<f64>,
    pub joints: Vec<Joint>,
}

impl<'a> Strip<'a> {
    /// `extra` is a force above the permanent one. It comes from the roof.
    pub fn new(wall: &'a Masonry, a: &'a Wind, [fk, friction]: [f64; 2], extra: f64) -> Self {
        let height = a.facing.h.max(wall.hef);
        let mut s = Self {
            wall,
            a,
            roof: a.facing.n_top + extra,
            squash: wall.t * wall.length * fk / wall.gamma_m,
            lambda: height / wall.t * sqrt(fk / wall.modulus),
            bow: height / 450.,
            flow: 0.002 * wall.creep.unwrap_or(0.) * height / wall.t,
            limits: vec![],
            joints: vec![],
        };
        s.limits = (0..SECTIONS).map(|i| s.limit(share(i))).collect();
        s.joints = wall.joints(&a.in_plane, &s, friction);
        s
    }

    pub fn force(&self, below: f64) -> f64 {
        self.roof + self.a.facing.weight * below
    }

    fn limit(&self, below: f64) -> f64 {
        widest(self.force(below) / self.squash, self.lambda) * self.wall.t
    }

    /// Four times the moment of the wind at mid-height of a pinned strip.
    fn wind(&self) -> f64 {
        let f = &self.a.facing;
        f.q.abs() * f.width * f.h * f.h / 2.
    }

    fn top(&self) -> f64 {
        self.roof * self.a.facing.e_top.abs()
    }

    fn across(&self, below: f64, mb: f64) -> f64 {
        (self.top() + self.wind() * below) * (1. - below) - mb * below
    }

    /// Largest moment across the wall for wind from either side.
    pub fn bend(&self, below: f64, mb: f64) -> f64 {
        (self.wind() * below * (1. - below) - mb * below).abs() + self.top() * (1. - below)
    }

    /// Largest shear across the wall for wind from either side.
    pub fn push(&self, below: f64, mb: f64) -> f64 {
        ((self.wind() * (1. - 2. * below) - mb).abs() + self.top()) / self.a.facing.h
    }

    /// Eccentricity from creep under the other eccentricities.
    pub fn creep(&self, e: f64) -> f64 {
        self.flow * sqrt(self.wall.t * e)
    }

    /// Eccentricity of the loads that reaches the limit together with the bow and the creep.
    fn room(&self, limit: f64) -> f64 {
        let half = self.flow * sqrt(self.wall.t) / 2.;
        let root = sqrt(half * half + limit) - half;
        root * root - self.bow
    }

    /// Height above the base.
    pub fn height(&self, below: f64) -> f64 {
        self.a.facing.h * (1. - below)
    }

    /// Covers any arrangement of forces on the height whose resultant is v at the arm. n is at the base.
    pub fn moment(&self, v: f64, n: f64, below: f64) -> f64 {
        let p = &self.a.in_plane;
        let arm = (p.arm * below).max(p.arm - self.height(below));
        v.abs() * arm + p.m.abs() + n * p.offset.abs()
    }

    pub fn along(&self, below: f64) -> f64 {
        self.moment(self.a.in_plane.v, self.force(1.), below)
    }

    /// A bearing base turns the strip back with its resultant at most t/3 from the middle, and only as far as
    /// the end factor with the initial eccentricity carries the force.
    fn restraint(&self) -> f64 {
        if self.a.facing.base == Base::Pinned {
            return 0.;
        }
        let n = self.force(1.);
        let t = self.wall.t;
        let reach = (t / 3.)
            .min(t / 2. * (1. - n / self.squash) - self.bow)
            .max(0.);
        (n * reach).min(self.wind() / 4. + self.top() / 2.)
    }

    /// Where the moment over the force is largest. Under a light roof this is near the top.
    fn leanest(&self, mb: f64) -> f64 {
        let (q, w, n) = (self.wind(), self.a.facing.weight, self.roof);
        let slope = (q - self.top() - mb) * n - w * self.top();
        let x = if q > 0. {
            (sqrt(q * q * n * n + q * w * slope.max(0.)) - q * n) / (q * w)
        } else {
            0.
        };
        x.clamp(0.001, 0.999)
    }

    fn facing(&self, mb: f64) -> Section {
        let section = |below: f64, limit: f64| {
            let (n, m) = (self.force(below), self.across(below, mb).max(0.));
            Section {
                below,
                n,
                m,
                limit,
                phi: self.factor(below, mb),
                mb,
                ratio: ratio(m, n * self.room(limit)),
            }
        };
        let lean = self.leanest(mb);
        (1..SECTIONS)
            .map(|i| section(share(i), self.limits[i]))
            .fold(section(lean, self.limit(lean)), worst)
    }

    /// End factor at the base and where the restraint bends the strip back, else the mid-height factor.
    /// Equation (6.5) has the initial eccentricity at the ends as well.
    fn factor(&self, below: f64, mb: f64) -> f64 {
        let (load, t) = (self.across(below, mb) / self.force(below), self.wall.t);
        let e = load.abs() + self.bow;
        if below == 1. || load < 0. {
            1. - 2. * (e / t).max(0.05)
        } else {
            centre((e + self.creep(e)) / t, self.lambda)
        }
    }

    /// n <= (1 - 2 e/L) phi squash, written as a sum. It stays finite where the piece turns over.
    fn turning(&self, mb: f64) -> Section {
        let section = |below: f64| {
            let (n, m) = (self.force(below), self.along(below));
            let phi = self.factor(below, mb);
            let half = self.wall.length / 2.;
            let toe = ratio(n, phi * self.squash);
            Section {
                below,
                n,
                m,
                limit: n * half * (1. - toe).max(0.),
                phi,
                mb,
                ratio: if m == 0. {
                    0.
                } else {
                    (toe + m / n / half).min(f64::MAX)
                },
            }
        };
        // Without a load from the roof nothing presses the section right below it.
        (usize::from(self.roof == 0.)..SECTIONS)
            .map(|i| section(share(i)))
            .fold(section(1.), worst)
    }

    /// Any restraint up to the limit is in equilibrium, so take the one that leaves the lowest ratio.
    pub fn check(&self) -> State {
        let most = self.restraint();
        let shares = if most > 0. { SHARES } else { 0 };
        let state = |mb: f64| State {
            facing: self.facing(mb),
            turning: self.turning(mb),
            sliding: self.wall.sliding(self, mb),
        };
        (1..=shares)
            .map(|k| state(most * k as f64 / SHARES as f64))
            .fold(state(0.), |a, b| if b.high() < a.high() { b } else { a })
    }
}
