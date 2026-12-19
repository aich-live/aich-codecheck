// Integrate the compression polygon and discrete reinforcement.
// Coordinates are relative to the section centroid.
use super::*;
use crate::concrete::Concrete;
use libm::{cos, sin};
type Point = [f64; 2];
fn polygon(b: f64, h: f64, distance: impl Fn(Point) -> f64) -> [f64; 3] {
    let mut p = [-b, -h];
    let mut points = Vec::with_capacity(6);
    for q in [[b, -h], [b, h], [-b, h], [-b, -h]] {
        let (u, v) = (distance(p), distance(q));
        if (u > 0.) != (v > 0.) {
            let t = u / (u - v);
            points.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
        if v > 0. {
            points.push(q)
        }
        p = q;
    }
    let mut sum = [0.; 3];
    for i in 0..points.len() {
        let [x, y] = points[i];
        let [s, t] = points[(i + 1) % points.len()];
        let cross = x * t - y * s;
        sum[0] += cross / 2.;
        sum[1] += cross * (y + t) / 6.;
        sum[2] += cross * (x + s) / 6.;
    }
    sum
}
// Superpose constant-stress polygons from zero to peak stress.
// At normalised strain t the weight is d(2t-t²). Between corner
// crossings the weighted first moments are at most quartic.
fn parabola(b: f64, h: f64, ratio: impl Fn(Point) -> f64, fc: f64) -> [f64; 3] {
    let mut cuts = [0., 1., 0., 0., 0., 0.];
    for (cut, p) in cuts[2..]
        .iter_mut()
        .zip([[b, h], [b, -h], [-b, h], [-b, -h]])
    {
        *cut = ratio(p).clamp(0., 1.);
    }
    cuts.sort_unstable_by(f64::total_cmp);
    let mut sum = [0.; 3];
    let g = libm::sqrt(0.6);
    for pair in cuts.windows(2) {
        let half = (pair[1] - pair[0]) / 2.;
        if half == 0. {
            continue;
        }
        for (node, w) in [(-g, 5.), (0., 8.), (g, 5.)] {
            let t = pair[0] + half * (1. + node);
            let scale = fc * half * w / 9. * 2. * (1. - t);
            let section = polygon(b, h, |p| ratio(p) - t);
            for (total, value) in sum.iter_mut().zip(section) {
                *total += scale * value;
            }
        }
    }
    sum
}

impl Concrete {
    fn forces(&self, angle: f64, depth: f64, fc: f64, fs: f64, curved: bool) -> [f64; 3] {
        let (x, y) = (sin(angle), cos(angle));
        let top = (x.abs() * self.b + y.abs() * self.h) / 2.;
        let d = |[u, v]: Point| top - u * x - v * y;
        let strain = if depth <= 2. * top {
            0.0035
        } else {
            0.002 / (1. - (3. / 7.) * 2. * top / depth)
        };
        let ratio = |p| strain * (1. - d(p) / depth) / 0.002;
        let mut f = if curved {
            parabola(self.b / 2., self.h / 2., ratio, fc)
        } else {
            polygon(self.b / 2., self.h / 2., |p| 0.8 * depth - d(p)).map(|q| q * fc)
        };
        for &[u, v, area] in &self.bars {
            let dist = d([u, v]);
            let stress = (200000. * strain * (1. - dist / depth)).clamp(-fs, fs);
            let displaced = if curved {
                let t = ratio([u, v]).clamp(0., 1.);
                fc * t * (2. - t)
            } else if dist <= 0.8 * depth {
                fc
            } else {
                0.
            };
            let force = area * (stress - displaced);
            f[0] += force;
            f[1] += force * v;
            f[2] += force * u;
        }
        f
    }
    fn directions(&self, a: &Action) -> ([f64; 2], bool) {
        use std::f64::consts::FRAC_PI_2;
        let symmetric = self
            .bars
            .iter()
            .all(|&[x, y, s]| self.bars.contains(&[-x, y, s]) && self.bars.contains(&[x, -y, s]));
        if symmetric {
            return ([0., FRAC_PI_2], true);
        }
        let direction = libm::atan2(a.mz, a.my);
        ([direction - FRAC_PI_2, direction + FRAC_PI_2], false)
    }
    fn balance(&self, angle: f64, a: &Action, fc: f64, fs: f64, principal: bool) -> State {
        let n = a.n;
        let curved = self.column.is_none() && n > 0. && (a.my == 0. || a.mz == 0.);
        let width = sin(angle).abs() * self.b + cos(angle).abs() * self.h;
        let inclined = !curved && !principal && sin(angle).abs().min(cos(angle).abs()) > 1e-12;
        // §3.1.7(3) applies to the tapering partial block only. At first
        // full coverage the stress step leaves a gap in axial resultants.
        let boundary = width / 0.8;
        if inclined {
            // Join the last partial state to a full state at half the
            // projected span/depth ratio of the neutral-axis crossing.
            // A vertical stress jump at fixed depth gives a spurious
            // constant moment plateau for symmetric reinforcement.
            let partial = self.forces(angle, boundary * (1. - 1e-12), 0.9 * fc, fs, false);
            let full = self.forces(angle, 2. * width, fc, fs, false);
            if partial[0] <= n && n < full[0] {
                let t = (n - partial[0]) / (full[0] - partial[0]);
                let f = std::array::from_fn(|i| partial[i] + t * (full[i] - partial[i]));
                return State {
                    angle,
                    depth: boundary + t * (2. * width - boundary),
                    f,
                };
            }
        }
        let mut bounds = [0., 1.0e6_f64 * self.h.max(self.b)];
        let mut depth = 0.;
        let mut f = [0.; 3];
        for _ in 0..80 {
            depth = (bounds[0] + bounds[1]) / 2.;
            let stress = if inclined && depth < boundary {
                0.9 * fc
            } else {
                fc
            };
            f = self.forces(angle, depth, stress, fs, curved);
            bounds[usize::from(f[0] > n)] = depth;
        }
        State { angle, depth, f }
    }

    fn limiting_state(&self, a: &Action, fc: f64, fs: f64) -> (State, bool) {
        let (mut range, symmetric) = self.directions(a);
        // Keep the face-parallel law throughout principal-axis refinement.
        let principal = symmetric && (a.my == 0. || a.mz == 0.);
        let solve = |angle: f64| self.balance(angle, a, fc, fs, principal);
        if principal && self.column.is_none() && a.n > 0. {
            return (solve(range[usize::from(a.my == 0.)]), true);
        }
        let mut last = 0;
        for _ in 0..48 {
            let angle = (range[0] + range[1]) / 2.;
            let [_, my, mz] = solve(angle).f;
            last = usize::from(mz * a.my > my * a.mz);
            range[last] = angle;
        }
        // At a bar crossing the two limiting directions can straddle the
        // demand without meeting. Keep the weaker axial-equilibrium state.
        let state = solve(range[last]);
        let other = solve(range[1 - last]);
        let cross = |s: &State| s.f[2] * a.my - s.f[1] * a.mz;
        let tolerance = 1e-7 * libm::hypot(a.my, a.mz);
        let aligned = |s: &State| cross(s).abs() <= tolerance * s.moment();
        if aligned(&state) && aligned(&other) {
            return (state, true);
        }
        let bracketed = if last == 0 {
            cross(&other) >= 0.
        } else {
            cross(&other) <= 0.
        };
        if bracketed && other.moment() < state.moment() {
            (other, true)
        } else {
            let usable = bracketed || aligned(&state);
            (state, usable)
        }
    }

    pub(super) fn capacity(&self, a: &Action, fc: f64, fs: f64, r: &mut Rows) -> Result {
        let (state, bracketed) = self.limiting_state(a, fc, fs);
        let demand = libm::hypot(a.my, a.mz);
        let [n, my, mz] = state.f;
        let m = state.moment();
        let usable = (n - a.n).abs() < 1e-6 * fc * self.b * self.h
            && my * a.my + mz * a.mz > 0.
            && bracketed;
        r.add(
            "strain compatibility",
            "EN1992-1-1 3.1.7 / 6.1",
            if usable { demand / m } else { f64::MAX },
            &[
                ("depth", state.depth),
                ("angle", state.angle),
                ("my", my),
                ("mz", mz),
                ("n", n),
            ],
        )
    }
}

struct State {
    angle: f64,
    depth: f64,
    f: [f64; 3],
}

impl State {
    fn moment(&self) -> f64 {
        libm::hypot(self.f[1], self.f[2])
    }
}
