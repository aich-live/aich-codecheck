// Clip the rectangular section by the stress block and integrate its area and first moments.
// No allocation: the solver clips the section for every trial depth.

pub(super) type Point = [f64; 2];

/// Edges of the part of the rectangle where `values` is positive. Values between corners are linear.
/// `corners` and `values` follow the outline.
fn edges(corners: &[Point; 4], values: &[f64; 4], mut edge: impl FnMut(Point, Point)) {
    let mut first = None;
    let mut last = [0.; 2];
    let mut push = |p: Point| {
        if first.is_none() {
            first = Some(p);
        } else {
            edge(last, p);
        }
        last = p;
    };
    let mut i = 3;
    for j in 0..4 {
        let (p, q, u, v) = (corners[i], corners[j], values[i], values[j]);
        if (u > 0.) != (v > 0.) {
            let t = u / (u - v);
            push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
        if v > 0. {
            push(q);
        }
        i = j;
    }
    if let Some(p) = first {
        edge(last, p);
    }
}

/// Area and first moments of the part of the rectangle where `values` is positive. With N = 1 the area alone.
pub(super) fn polygon<const N: usize>(corners: &[Point; 4], values: &[f64; 4]) -> [f64; N] {
    let mut sum = [0.; N];
    edges(corners, values, |[x, y], [s, t]| {
        let cross = x * t - y * s;
        sum[0] += cross / 2.;
        if N == 3 {
            sum[1] += cross * (y + t) / 6.;
            sum[2] += cross * (x + s) / 6.;
        }
    });
    sum
}

// Superpose constant-stress polygons from zero to peak stress.
// At normalised strain t the weight is d(2t-t²). Between corner
// crossings the weighted first moments are at most quartic.
pub(super) fn parabola<const N: usize>(
    corners: &[Point; 4],
    ratios: &[f64; 4],
    fc: f64,
) -> [f64; N] {
    let mut cuts = [0., 1., 0., 0., 0., 0.];
    for (cut, ratio) in cuts[2..].iter_mut().zip(ratios) {
        *cut = ratio.clamp(0., 1.);
    }
    cuts.sort_unstable_by(f64::total_cmp);
    let mut sum = [0.; N];
    let g = libm::sqrt(0.6);
    for pair in cuts.windows(2) {
        let half = (pair[1] - pair[0]) / 2.;
        if half == 0. {
            continue;
        }
        for (node, w) in [(-g, 5.), (0., 8.), (g, 5.)] {
            let t = pair[0] + half * (1. + node);
            let scale = fc * half * w / 9. * 2. * (1. - t);
            let section = polygon::<N>(corners, &ratios.map(|ratio| ratio - t));
            for (total, value) in sum.iter_mut().zip(section) {
                *total += scale * value;
            }
        }
    }
    sum
}
