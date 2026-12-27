// What a masonry strip reports under one restraint at its base.
use super::sliding::Sliding;

/// One checked section.
#[derive(Clone, Copy)]
pub(super) struct Section {
    /// Distance from the roof over the height.
    pub below: f64,
    pub n: f64,
    pub m: f64,
    /// Largest eccentricity across the wall, or moment resistance in its plane.
    pub limit: f64,
    /// Factor across the wall in this section.
    pub phi: f64,
    /// Restraining moment at the base.
    pub mb: f64,
    pub ratio: f64,
}

/// The worst section or joint of each check under the same restraint.
#[derive(Clone, Copy)]
pub(super) struct State {
    pub facing: Section,
    pub turning: Section,
    pub sliding: Sliding,
}

impl State {
    /// The highest ratio of the three.
    pub fn high(&self) -> f64 {
        let across = self.facing.ratio.max(self.sliding.ratio);
        across.max(self.turning.ratio)
    }

    pub fn worse(self, other: Self) -> Self {
        Self {
            facing: worst(self.facing, other.facing),
            turning: worst(self.turning, other.turning),
            sliding: self.sliding.worse(other.sliding),
        }
    }
}

/// The section with the higher ratio.
pub(super) fn worst(a: Section, b: Section) -> Section {
    if b.ratio > a.ratio {
        b
    } else {
        a
    }
}
