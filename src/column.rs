// Nominal curvature for isolated braced columns and wall strips.
// Each trial includes an imperfection in a single plane.
use super::*;
use crate::concrete::Column;
use libm::sqrt;

/// Equivalent first-order moment for linear moments between the ends, 5.8.8.2(2).
fn equivalent(m02: f64, m01: f64) -> f64 {
    (0.6 * m02 + 0.4 * m01).max(0.4 * m02)
}

/// Largest moment of a braced column at mid-height, at the end of M02 and at the end of M01.
/// Moments at restrained ends oppose M2 at mid-height. In double curvature the moment `far` at the
/// end of M01 opposes it too, so both add up there. Otherwise M0e + M2 exceeds `far` + M2/2.
fn envelope(m0e: f64, m02: f64, far: f64, second: f64) -> f64 {
    (m0e + second).max(m02).max(far + 0.5 * second)
}

impl Column {
    /// Imperfection angle and moment in plane `i` with the minimum moment of 6.1(4).
    /// EN 1992-1-1 5.2(5)-(7), isolated member, alpha_m = 1.
    fn imperfection(&self, i: usize, h: f64, force: f64) -> [f64; 4] {
        let ah = self
            .height
            .map_or(1., |l| (2. / sqrt(l / 1000.)).clamp(2. / 3., 1.));
        let theta = ah / 200.;
        let ei = theta * self.lengths[i] / 2.;
        [theta, ei, force * ei, force * 20_f64.max(h / 30.)]
    }

    /// Limiting slenderness (5.13N) from the end moments with imperfections.
    /// 5.8.3.1(1): rm is 1 where the moment comes mainly from imperfections.
    fn limit(&self, m: f64, extra: f64, least: f64, n: f64, w: f64) -> f64 {
        let rm = if m <= extra || m + extra < least {
            1.
        } else {
            (self.rm * m + extra) / (m + extra)
        };
        let base = 20. * sqrt(1. + 2. * w) * (1.7 - rm);
        match self.factor_a {
            Some(a) => base * a / sqrt(n),
            None => base / ((1. + 0.2 * self.creep) * sqrt(n)),
        }
    }

    /// Design moment in plane `i` for a nonnegative first-order moment `m`.
    /// The end moments are M02 = m + N ei and M01 = rm m + N ei. The minimum is uniform.
    /// The imperfection may act either way, so the far end alone is checked for |rm| m + N ei.
    pub(super) fn moment(
        &self,
        data: [f64; 6],
        i: usize,
        force: f64,
        m: f64,
        imperfect: bool,
        r: &mut Rows,
    ) -> Result<f64> {
        let [h, d, fck, fs, n, w] = data;
        let length = self.lengths[i];
        let lambda = length * sqrt(12.) / h;
        let [theta, ei, extra, least] = self.imperfection(i, h, force);
        let limit = self.limit(m, extra, least, n, w);
        let kr = ((1. + w - n) / (1. + w - 0.4)).clamp(0., 1.);
        let kphi = (1. + (0.35 + fck / 200. - lambda / 150.) * self.creep).max(1.);
        let curvature = kr * kphi * fs / (200000. * 0.45 * d);
        let second = if lambda > limit {
            force * curvature * length * length / 10.
        } else {
            0.
        };
        let (m01, far) = (self.rm * m, self.rm.abs() * m);
        let (ei, m02, far, m0e) = if imperfect {
            let m02 = m + extra;
            let m0e = equivalent(m02, m01 + extra).max(equivalent(least, least));
            (ei, m02.max(least), far + extra, m0e)
        } else {
            (0., m, far, equivalent(m, m01))
        };
        let total = envelope(m0e, m02, far, second);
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
