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
impl Concrete {
    fn forces(&self, angle: f64, depth: f64, fc: f64, fs: f64) -> [f64; 3] {
        let (x, y) = (sin(angle), cos(angle));
        let top = (x.abs() * self.b + y.abs() * self.h) / 2.;
        let d = |[u, v]: Point| top - u * x - v * y;
        let mut f = polygon(self.b / 2., self.h / 2., |p| 0.8 * depth - d(p)).map(|q| q * fc);
        let strain = if depth <= 2. * top {
            0.0035
        } else {
            0.002 / (1. - (3. / 7.) * 2. * top / depth)
        };
        for &[u, v, area] in &self.bars {
            let dist = d([u, v]);
            let stress = (200000. * strain * (1. - dist / depth)).clamp(-fs, fs);
            let force = area * (stress - if dist <= 0.8 * depth { fc } else { 0. });
            f[0] += force;
            f[1] += force * v;
            f[2] += force * u;
        }
        f
    }
    fn directions(&self, a: &Action) -> [f64; 2] {
        use std::f64::consts::FRAC_PI_2;
        let symmetric = self
            .bars
            .iter()
            .all(|&[x, y, s]| self.bars.contains(&[-x, y, s]) && self.bars.contains(&[x, -y, s]));
        if symmetric {
            return [0., FRAC_PI_2];
        }
        let direction = libm::atan2(a.mz, a.my);
        [direction - FRAC_PI_2, direction + FRAC_PI_2]
    }
    pub(super) fn capacity(&self, a: &Action, fc: f64, fs: f64, r: &mut Rows) -> Result {
        let mut range = self.directions(a);
        let mut f = [0.; 3];
        let mut depth = 0.;
        let mut angle = 0.;
        for _ in 0..48 {
            angle = (range[0] + range[1]) / 2.;
            let mut bounds = [0., 1.0e6_f64 * self.h.max(self.b)];
            for _ in 0..80 {
                depth = (bounds[0] + bounds[1]) / 2.;
                f = self.forces(angle, depth, fc, fs);
                bounds[usize::from(f[0] > a.n)] = depth;
            }
            range[usize::from(f[2] * a.my.abs() > f[1] * a.mz.abs())] = angle;
        }
        require(
            (f[0] - a.n).abs() < 1e-6 * fc * self.b * self.h,
            "axial equilibrium unavailable",
        )?;
        require(f[1] * a.my + f[2] * a.mz > 0., "opposing moment resultant")?;
        let m = libm::hypot(f[1], f[2]);
        positive(&[m])?;
        require(
            (f[1] * a.mz.abs() - f[2] * a.my.abs()).abs() <= 1e-7 * m * libm::hypot(a.my, a.mz),
            "moment equilibrium unavailable",
        )?;
        r.add(
            "strain compatibility",
            "EN1992-1-1 3.1.7 / 6.1",
            libm::hypot(a.my, a.mz) / m,
            &[
                ("depth", depth),
                ("angle", angle),
                ("my", f[1]),
                ("mz", f[2]),
                ("n", f[0]),
            ],
        )
    }
}
