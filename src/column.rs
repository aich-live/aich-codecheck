// Nominal curvature for isolated braced columns.
// Each trial includes an imperfection in a single plane.
use super::*;
use crate::concrete::Column;
use libm::sqrt;

impl Column {
    /// Imperfection angle and eccentricity in plane `i`.
    /// EN 1992-1-1 5.2(5)-(7), isolated member, alpha_m = 1.
    fn imperfection(&self, i: usize) -> [f64; 2] {
        let ah = self
            .height
            .map_or(1., |l| (2. / sqrt(l / 1000.)).clamp(2. / 3., 1.));
        let theta = ah / 200.;
        [theta, theta * self.lengths[i] / 2.]
    }

    /// First-order moment and end moment ratio for the slenderness limit in planes y and z.
    /// EN 1992-1-1 5.8.3.1(1): rm is 1 where the moment comes mainly from imperfections.
    /// The origin of the moment belongs to the plane, so both trials use the same ratio.
    /// The caller reflects the section, so neither moment is negative.
    pub(super) fn first_order(&self, sides: [f64; 2], a: &Action) -> [[f64; 2]; 2] {
        [(0, a.my), (1, a.mz)].map(|(i, m)| {
            let [_, ei] = self.imperfection(i);
            let extra = a.n * ei;
            let imperfect = m <= extra || m + extra < a.n * 20_f64.max(sides[i] / 30.);
            [m, if imperfect { 1. } else { self.rm }]
        })
    }

    /// Moment with the declared ratio in both the slenderness limit and M01.
    pub(super) fn moment(
        &self,
        data: [f64; 6],
        i: usize,
        force: f64,
        m: f64,
        imperfect: bool,
        r: &mut Rows,
    ) -> Result<f64> {
        self.curvature(data, i, force, [m, self.rm], imperfect, r)
    }

    /// `first` is one plane of `first_order`.
    pub(super) fn curvature(
        &self,
        data: [f64; 6],
        i: usize,
        force: f64,
        first: [f64; 2],
        imperfect: bool,
        r: &mut Rows,
    ) -> Result<f64> {
        let [m, ratio] = first;
        let [h, d, fck, fs, n, w] = data;
        let length = self.lengths[i];
        let lambda = length * sqrt(12.) / h;
        let base = 20. * sqrt(1. + 2. * w) * (1.7 - ratio);
        let limit = match self.factor_a {
            Some(a) => base * a / sqrt(n),
            None => base / ((1. + 0.2 * self.creep) * sqrt(n)),
        };
        let kr = ((1. + w - n) / (1. + w - 0.4)).clamp(0., 1.);
        let kphi = (1. + (0.35 + fck / 200. - lambda / 150.) * self.creep).max(1.);
        let curvature = kr * kphi * fs / (200000. * 0.45 * d);
        let second = if lambda > limit {
            force * curvature * length * length / 10.
        } else {
            0.
        };
        let [theta, ei] = self.imperfection(i);
        let ei = if imperfect { ei } else { 0. };
        let m02 = if imperfect {
            (m + force * ei).max(force * 20_f64.max(h / 30.))
        } else {
            m
        };
        let m01 = self.rm * m02;
        let m0e = (0.6 * m02 + 0.4 * m01).max(0.4 * m02);
        let total = (m0e + second).max(m02).max(m01 + 0.5 * second);
        let name = if i == 0 { "curvature y" } else { "curvature z" };
        r.add(
            name,
            "EN1992-1-1 (5.13N,5.33)",
            0.,
            &[
                ("lambda", lambda),
                ("limit", limit),
                ("kr", kr),
                ("kphi", kphi),
                ("theta_i", theta),
                ("ei", ei),
                ("m02", m02),
                ("second", second),
                ("total", total),
            ],
        )?;
        Ok(total)
    }
}
