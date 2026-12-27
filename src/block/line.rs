// The line through zero and the moments, against the curve of all moments in equilibrium with the axial force.
// With more bars on one side, the section may not hold a tension or a high compression without a moment. Zero
// then lies outside the curve. The line enters it at one multiple of the moments and leaves it at another, or
// passes it by.
use super::{depth::Law, State};
use crate::{concrete::Concrete, Action};
use std::f64::consts::TAU;

/// Directions of the neutral axis at which the curve is looked at first.
const DIRECTIONS: usize = 32;

pub(super) struct Line<'a> {
    section: &'a Concrete,
    action: &'a Action,
    fc: f64,
    fs: f64,
    moment: f64,
    direction: f64,
}

/// A state of equilibrium. Its moments are `along` times those of the action, and `across` times them beside
/// the line.
#[derive(Clone, Copy)]
pub(super) struct Point {
    pub state: State,
    pub along: f64,
    pub across: f64,
}

impl Point {
    fn left(&self) -> bool {
        self.across > 0.
    }

    fn size(&self) -> f64 {
        libm::hypot(self.along, self.across)
    }
}

impl<'a> Line<'a> {
    pub fn new(section: &'a Concrete, action: &'a Action, fc: f64, fs: f64) -> Self {
        Line {
            section,
            action,
            fc,
            fs,
            moment: libm::hypot(action.my, action.mz),
            direction: libm::atan2(action.mz, action.my),
        }
    }

    /// Equilibrium with the axial force under the parabola-rectangle law. Its forces have no steps, so the
    /// curve has none, and the strength does not drop where the neutral axis turns from a face.
    pub fn at(&self, angle: f64) -> Point {
        let (c, a) = (self.section, self.action);
        let law = Law {
            fc: self.fc,
            fs: self.fs,
            curved: true,
            partial_to: 0.,
        };
        let view = c.view(angle);
        let depth = c.depth(&view, a.n, &law, c.start(&view, a.n, &law));
        let f = c.forces(&view, depth, &law);
        let [y, z] = [a.my, a.mz].map(|m| m / self.moment);
        Point {
            state: State { angle, depth, f },
            along: (f[1] * y + f[2] * z) / self.moment,
            across: (f[2] * y - f[1] * z) / self.moment,
        }
    }

    /// One of the directions that every search starts from.
    fn corner(&self, i: usize) -> Point {
        self.at(self.direction + TAU / DIRECTIONS as f64 * i as f64)
    }

    /// Whether a crossing at or below `limit` turns up on the side behind zero, where the near one usually
    /// lies. The near limit is the least of all crossings, so any single one bounds it from above. The
    /// brackets are those of [`Self::crossings`]. Without a find only the whole search can tell.
    pub fn crosses_below(&self, limit: f64) -> bool {
        let back = DIRECTIONS / 2;
        let mut ends = [self.corner(back); 2];
        for k in 1..=DIRECTIONS / 4 {
            let next = [back - k, back + k].map(|i| self.corner(i));
            for [p, q] in [[next[0], ends[0]], [ends[1], next[1]]] {
                if p.left() != q.left() && self.between(p, q).along <= limit {
                    return true;
                }
            }
            ends = next;
        }
        false
    }

    /// The states with the least and the largest multiple of the moments, negative ones included. None if
    /// the line passes the curve by.
    pub fn crossings(&self) -> Option<[Point; 2]> {
        let step = TAU / DIRECTIONS as f64;
        let mut points: Vec<Point> = (0..DIRECTIONS).map(|i| self.corner(i)).collect();
        // Close the turn with the same state: where the moments follow an axis of symmetry it lies on the line,
        // and rounding alone decides its side.
        let mut last = points[0];
        last.state.angle += TAU;
        points.push(last);
        if points.iter().all(|p| p.left() == points[0].left()) {
            points = self.beyond(points, step)?;
        }
        points
            .windows(2)
            .filter(|w| w[0].left() != w[1].left())
            .map(|w| self.between(w[0], w[1]))
            .fold(None, |limits, p| {
                let [near, far] = limits.unwrap_or([p, p]);
                Some([
                    if p.along < near.along { p } else { near },
                    if p.along > far.along { p } else { far },
                ])
            })
    }

    /// All points lie on one side. Follow the curve to where it comes closest to the line, until it crosses.
    fn beyond(&self, points: Vec<Point>, step: f64) -> Option<Vec<Point>> {
        let gap = |p: &Point| p.across.abs();
        let start = points
            .into_iter()
            .min_by(|p, q| gap(p).total_cmp(&gap(q)))?;
        let ends = [-step, step].map(|d| self.at(start.state.angle + d));
        let [mut low, mut high] = ends.map(|p| p.state.angle);
        for _ in 0..40 {
            let third = (high - low) / 3.;
            let [p, q] = [low + third, high - third].map(|angle| self.at(angle));
            if let Some(other) = [p, q].into_iter().find(|r| r.left() != start.left()) {
                return Some(vec![ends[0], other, ends[1]]);
            }
            if gap(&p) < gap(&q) {
                high = q.state.angle;
            } else {
                low = p.state.angle;
            }
        }
        None
    }

    /// The crossing between two states on either side of the line. Chords with the Illinois rule close in on
    /// it, and every third step halves the interval, so it closes in any case.
    fn between(&self, mut p: Point, mut q: Point) -> Point {
        let size = p.size().max(q.size());
        let mut weights = [p.across, q.across];
        let mut last = None;
        for i in 0..48 {
            let share = if i % 3 == 2 {
                0.5
            } else {
                weights[0] / (weights[0] - weights[1])
            };
            let middle = self.at(p.state.angle + (q.state.angle - p.state.angle) * share);
            if middle.across.abs() <= 1e-12 * size {
                return middle;
            }
            let side = usize::from(middle.left() != p.left());
            if last == Some(side) {
                weights[1 - side] /= 2.;
            }
            weights[side] = middle.across;
            last = Some(side);
            if side == 0 {
                p = middle;
            } else {
                q = middle;
            }
        }
        p
    }
}
