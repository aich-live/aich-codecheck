// Integrate the compression polygon and discrete reinforcement.
// Coordinates are relative to the section centroid.
use super::*;
use crate::concrete::Concrete;
use depth::Law;
use line::{Line, Point};

mod area;
mod depth;
mod line;
#[cfg(test)]
mod tests;

impl Concrete {
    fn symmetric(&self) -> bool {
        self.bars
            .iter()
            .all(|&[x, y, s]| self.bars.contains(&[-x, y, s]) && self.bars.contains(&[x, -y, s]))
    }
    fn balance(&self, angle: f64, a: &Action, fc: f64, fs: f64, principal: bool) -> State {
        let n = a.n;
        let curved = self.column.is_none() && n > 0. && (a.my == 0. || a.mz == 0.);
        let view = self.view(angle);
        let width = view.span();
        let inclined = !curved && !principal && view.inclined();
        // §3.1.7(3) applies to the tapering partial block only. At first
        // full coverage the stress step leaves a gap in axial resultants.
        let boundary = width / 0.8;
        let law = Law {
            fc,
            fs,
            curved,
            partial_to: if inclined { boundary } else { 0. },
        };
        if inclined {
            // Join the last partial state to a full state at half the
            // projected span/depth ratio of the neutral-axis crossing.
            // A vertical stress jump at fixed depth gives a spurious
            // constant moment plateau for symmetric reinforcement.
            let partial: [f64; 3] = self.forces(&view, boundary * (1. - 1e-12), &law);
            let full: [f64; 3] = self.forces(&view, 2. * width, &law);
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
        let depth = self.depth(&view, n, &law, self.start(&view, n, &law));
        let f = self.forces(&view, depth, &law);
        State { angle, depth, f }
    }

    fn limiting_state(&self, a: &Action, fc: f64, fs: f64, symmetric: bool) -> (State, bool) {
        use std::f64::consts::FRAC_PI_2;
        let mut range = if symmetric {
            [0., FRAC_PI_2]
        } else {
            let direction = libm::atan2(a.mz, a.my);
            [direction - FRAC_PI_2, direction + FRAC_PI_2]
        };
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

    /// The limits of the moments where the stress block does not give the result. `block` is the multiple
    /// of the moments that it resists.
    ///
    /// The section may not hold the axial force without a moment. It then needs a least multiple of the
    /// moments, a small difference of large forces. The stress block with its reduction for an inclined
    /// axis is too coarse for that, and close to the edge it can have no equilibrium where the
    /// parabola-rectangle law has one.
    fn limits(&self, a: &Action, fc: f64, fs: f64, block: Option<f64>) -> Option<[Point; 2]> {
        let line = Line::new(self, a, fc, fs);
        // Without axial force the unstrained section is in equilibrium. No stress acts against its strain, so
        // every limit state resists a moment on the side to which it bends. Zero lies between them.
        if block.is_some_and(|far| a.n == 0. || line.crosses_below(1. / far)) {
            return None;
        }
        let [near, far] = line.crossings()?;
        let governs = match block {
            Some(far) => near.along > 1. / far,
            None => far.along > 0.,
        };
        governs.then_some([near, far])
    }

    pub(super) fn capacity(&self, a: &Action, fc: f64, fs: f64, r: &mut Rows) -> Result {
        let symmetric = self.symmetric();
        let (state, bracketed) = self.limiting_state(a, fc, fs, symmetric);
        let demand = libm::hypot(a.my, a.mz);
        let [n, my, mz] = state.f;
        let m = state.moment();
        let usable = (n - a.n).abs() < 1e-6 * fc * self.b * self.h
            && my * a.my + mz * a.mz > 0.
            && bracketed;
        // Bars alike on all sides hold every axial force without a moment.
        if !symmetric {
            if let Some(limits) = self.limits(a, fc, fs, usable.then_some(m / demand)) {
                return between(limits, usable, r);
            }
        }
        r.add(
            "strain compatibility",
            "EN1992-1-1 3.1.7 / 6.1",
            if usable { demand / m } else { f64::MAX },
            &state.values(),
        )
    }
}

/// The moments must reach the near limit and must not exceed the far one. A near limit below zero sets none.
/// With `least_governs` the stress block has a far limit, and the near one lies closer.
fn between([near, far]: [Point; 2], least_governs: bool, r: &mut Rows) -> Result {
    let [least, most] = [near.along.max(0.), far.along];
    let (state, utilisation) = if least_governs || least > 1. / most {
        (near.state, least)
    } else {
        (far.state, 1. / most)
    };
    let mut values = state.values().to_vec();
    values.extend([("least", least), ("most", most)]);
    // Paragraph 1 is the parabola-rectangle law.
    r.add(
        "strain compatibility",
        "EN1992-1-1 3.1.7(1) / 6.1",
        utilisation,
        &values,
    )
}

#[derive(Clone, Copy)]
struct State {
    angle: f64,
    depth: f64,
    f: [f64; 3],
}

impl State {
    fn values(&self) -> [(&'static str, f64); 5] {
        let [n, my, mz] = self.f;
        [
            ("depth", self.depth),
            ("angle", self.angle),
            ("my", my),
            ("mz", mz),
            ("n", n),
        ]
    }
    fn moment(&self) -> f64 {
        libm::hypot(self.f[1], self.f[2])
    }
}
