// Plate proportions for elastic steel design.
// Shell buckling is outside the plate model.
use super::*;
use crate::steel::Shape;
use libm::sqrt;
fn class(x: f64, limits: [f64; 3]) -> u8 {
    if x <= limits[0] {
        1
    } else if x <= limits[1] {
        2
    } else if x <= limits[2] {
        3
    } else {
        4
    }
}
impl Shape {
    pub(super) fn classify(&self, fy: f64, a: &Action) -> Result<u8> {
        let e = sqrt(235. / fy);
        let internal = [33., 38., 42.];
        let web_limits = if a.n == 0. && a.mz == 0. && a.my != 0. {
            [72., 83., 124.]
        } else {
            internal
        };
        let out = match *self {
            Self::Chs { dt } => {
                positive(&[dt])?;
                class(dt * fy / 235., [50., 70., 90.])
            }
            Self::I { flange, web } | Self::Rhs { flange, web } => {
                positive(&[flange, web])?;
                let limits = if matches!(self, Self::I { .. }) {
                    [9., 10., 14.]
                } else {
                    internal
                };
                class(flange / e, limits).max(class(web / e, web_limits))
            }
        };
        require(
            out < 4 || !matches!(self, Self::Chs { .. }),
            "class 4 requires effective properties",
        )?;
        Ok(out)
    }
}
