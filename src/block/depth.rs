// Forces of the section at one direction and depth of the neutral axis, and the depth that carries a force.
use super::area::{parabola, polygon, Point};
use crate::concrete::Concrete;
use libm::{cos, sin};

const STEPS: usize = 80;

/// The section seen along one direction of the neutral axis. Distances run from the most compressed corner.
pub(super) struct View {
    x: f64,
    y: f64,
    top: f64,
    corners: [Point; 4],
    distances: [f64; 4],
}

/// Stress block: design strengths of concrete and steel, and its shape.
#[derive(Clone, Copy)]
pub(super) struct Law {
    pub fc: f64,
    pub fs: f64,
    /// Parabola-rectangle in place of the rectangle.
    pub curved: bool,
    /// Take 0.9 fc up to this depth.
    pub partial_to: f64,
}

/// Where the depth search begins: its upper end and the halvings it has left.
#[derive(Clone, Copy, Debug)]
pub(super) struct Start {
    pub high: f64,
    pub steps: usize,
}

impl View {
    fn distance(&self, [u, v]: Point) -> f64 {
        self.top - u * self.x - v * self.y
    }
    pub fn span(&self) -> f64 {
        2. * self.top
    }
    pub fn inclined(&self) -> bool {
        self.x.abs().min(self.y.abs()) > 1e-12
    }
}

impl Law {
    fn at(&self, depth: f64) -> f64 {
        if depth < self.partial_to {
            0.9 * self.fc
        } else {
            self.fc
        }
    }
}

impl Concrete {
    pub(super) fn view(&self, angle: f64) -> View {
        let (x, y) = (sin(angle), cos(angle));
        let (b, h) = (self.b / 2., self.h / 2.);
        let mut view = View {
            x,
            y,
            top: (x.abs() * self.b + y.abs() * self.h) / 2.,
            corners: [[b, -h], [b, h], [-b, h], [-b, -h]],
            distances: [0.; 4],
        };
        view.distances = view.corners.map(|p| view.distance(p));
        view
    }

    /// Axial force and both moments. With N = 1 the axial force alone.
    pub(super) fn forces<const N: usize>(&self, view: &View, depth: f64, law: &Law) -> [f64; N] {
        let (top, fc, fs) = (view.top, law.at(depth), law.fs);
        let strain = if depth <= 2. * top {
            0.0035
        } else {
            0.002 / (1. - (3. / 7.) * 2. * top / depth)
        };
        let ratio = |distance: f64| strain * (1. - distance / depth) / 0.002;
        let mut f = if law.curved {
            parabola::<N>(&view.corners, &view.distances.map(ratio), fc)
        } else {
            polygon::<N>(&view.corners, &view.distances.map(|d| 0.8 * depth - d)).map(|q| q * fc)
        };
        for &[u, v, area] in &self.bars {
            let dist = view.distance([u, v]);
            let stress = (200000. * strain * (1. - dist / depth)).clamp(-fs, fs);
            let displaced = if law.curved {
                let t = ratio(dist).clamp(0., 1.);
                fc * t * (2. - t)
            } else if dist <= 0.8 * depth {
                fc
            } else {
                0.
            };
            let force = area * (stress - displaced);
            f[0] += force;
            if N == 3 {
                f[1] += force * v;
                f[2] += force * u;
            }
        }
        f
    }

    pub(super) fn whole(&self) -> Start {
        Start {
            high: 1.0e6_f64 * self.h.max(self.b),
            steps: STEPS,
        }
    }

    /// Skip the first halvings of the search from `whole` whose outcome is known.
    ///
    /// The search keeps the lower half when the section carries more than `n` at the midpoint. Its first
    /// midpoints are the halves of 1e6 sides, far beyond the section. With span s, c = 3/7 s and depth
    /// z >= 2 s, a fibre at distance d from the most compressed corner has 0.002 (z - d)/(z - c) of strain.
    /// The reduced strength 0.9 fc ends below that, at 1.25 s.
    ///
    /// - Where d <= c this is 0.002 or more at every such depth. Where d > c it grows with z.
    /// - So the concrete force never falls with depth. The rectangle covers the section and is constant.
    /// - A bar carries at least min(fs, 400 min(1, (z - d)/(z - c))) at depth z and at every greater one, and
    ///   displaces at most fc.
    ///
    /// The sum of these at z is therefore a lower bound of the force at z and at all greater depths. Where it
    /// exceeds `n`, every midpoint down to z keeps the lower half. Halving is exact, so the search then goes
    /// on from z with the same numbers and the halvings that remain. The margin of 1e-9 covers rounding,
    /// which is below 1e-12 of the forces added.
    pub(super) fn start(&self, view: &View, n: f64, law: &Law) -> Start {
        let whole = self.whole();
        let Start {
            mut high,
            mut steps,
        } = whole;
        while high / 2. >= 2. * view.span() {
            high /= 2.;
            steps -= 1;
        }
        let (fc, fs) = (law.fc, law.fs);
        let ratio = |distance: f64| (1. - distance / high) / (1. - (3. / 7.) * view.span() / high);
        let concrete = if law.curved {
            parabola::<1>(&view.corners, &view.distances.map(ratio), fc)[0]
        } else {
            self.b * self.h * fc
        };
        let (mut bars, mut size) = (0., concrete + n.abs());
        for &[u, v, area] in &self.bars {
            let stress = 400. * ratio(view.distance([u, v])).min(1.);
            bars += area * (stress.min(fs) - fc);
            size += area * (fs + fc);
        }
        if concrete + bars > n + 1e-9 * size {
            Start { high, steps }
        } else {
            whole
        }
    }

    /// Bisect the depth for the axial force `n`. The search ends early when its midpoint repeats, because all
    /// later midpoints are the same.
    pub(super) fn depth(&self, view: &View, n: f64, law: &Law, start: Start) -> f64 {
        let (mut low, mut high) = (0., start.high);
        let mut depth = 0.;
        for _ in 0..start.steps {
            depth = (low + high) / 2.;
            if depth == low || depth == high {
                break;
            }
            let [force] = self.forces::<1>(view, depth, law);
            (low, high) = if force > n {
                (low, depth)
            } else {
                (depth, high)
            };
        }
        depth
    }
}
