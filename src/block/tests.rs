// The depth search must reach the same bits with the skipped halvings and without them.
use super::depth::{Law, Start, View};
use crate::concrete::Concrete;
use serde_json::json;

mod line;

/// SplitMix64, so that the sections are the same on every machine.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) as f64 / u64::MAX as f64
    }
    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }
    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[((self.next() * values.len() as f64) as usize).min(values.len() - 1)]
    }
}

fn section(r: &mut Random) -> Concrete {
    let (b, h) = (r.between(100., 1200.), r.between(100., 1200.));
    let count = r.pick(&[1, 2, 4, 8]);
    // From nearly no steel to far more than the permitted share.
    let area = b * h * r.pick(&[1e-6, 0.002, 0.01, 0.04, 0.3]) / f64::from(count);
    let bars: Vec<[f64; 3]> = (0..count)
        .map(|_| {
            let [x, y] = [b, h].map(|side| side * r.between(-0.5, 0.5));
            [x, y, area * r.between(0.5, 1.5)]
        })
        .collect();
    serde_json::from_value(json!({"b":b,"h":h,"d":0.9 * h,"fck":30,"fyk":500,"bars":bars})).unwrap()
}

/// Compare both searches for one force and tell whether halvings were skipped.
fn compare(c: &Concrete, view: &View, n: f64, law: &Law) -> bool {
    let [whole, start]: [Start; 2] = [c.whole(), c.start(view, n, law)];
    let [a, b] = [whole, start].map(|s| c.depth(view, n, law, s));
    assert_eq!(a.to_bits(), b.to_bits(), "{a} {b} at {n} from {start:?}");
    start.steps < whole.steps
}

/// Bisect the load up to which the search skips halvings. Also give the depth where they end.
fn decision(c: &Concrete, view: &View, law: &Law, size: f64) -> (f64, f64) {
    let (mut low, mut high) = (-2. * size, 2. * size);
    let steps = c.whole().steps;
    let known = c.start(view, low, law);
    assert!(known.steps < steps && c.start(view, high, law).steps == steps);
    for _ in 0..60 {
        let middle = (low + high) / 2.;
        if c.start(view, middle, law).steps < steps {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low, known.high)
}

/// Loads around the one where the choice between the two starts changes, around the force where the known
/// halvings end, around both ends of the forces, and anywhere between and beyond them.
fn loads(r: &mut Random, c: &Concrete, view: &View, law: &Law) -> Vec<f64> {
    let steel = law.fs * c.bars.iter().map(|bar| bar[2]).sum::<f64>();
    let size = c.b * c.h * law.fc + steel;
    let (flip, known) = decision(c, view, law, size);
    let [edge] = c.forces::<1>(view, known, law);
    let [last] = c.forces::<1>(view, c.whole().high, law);
    assert!(flip <= edge && known < c.whole().high);
    let near = [-1e-3, -1e-6, -1e-9, -1e-12, 0., 1e-12, 1e-9, 1e-6, 1e-3];
    [flip, edge, last, -steel]
        .into_iter()
        .flat_map(|n| near.map(|e| n + e * size))
        .chain((0..12).map(|_| r.between(-1.2 * steel, 1.2 * last.max(edge))))
        .collect()
}

#[test]
fn skipped_halvings_keep_the_depth() {
    use std::f64::consts::FRAC_PI_2;
    let mut r = Random(1);
    let mut counts = [0; 2];
    for _ in 0..2500 {
        let c = section(&mut r);
        let angle = r.pick(&[0., FRAC_PI_2, 1e-9, 1.]) + r.pick(&[0., 1.]) * r.between(-3., 3.);
        let view = c.view(angle);
        let (fc, fs) = (r.between(5., 40.), r.between(150., 600.));
        for (curved, partial_to) in [(true, 0.), (false, 0.), (false, view.span() / 0.8)] {
            let law = Law {
                fc,
                fs,
                curved,
                partial_to,
            };
            for n in loads(&mut r, &c, &view, &law) {
                counts[usize::from(compare(&c, &view, n, &law))] += 1;
            }
        }
    }
    println!("[whole, skipped] searches: {counts:?}");
    assert!(counts.iter().all(|&count| count > 100_000), "{counts:?}");
}
