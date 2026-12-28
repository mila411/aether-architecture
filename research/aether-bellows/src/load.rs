//! A recessed, one-way resistive load. Once the surfaces have separated
//! there is no latch. A later compression can make another delivery.
#[derive(Clone, Copy, Debug, Default)]
pub struct Load {
    pub depth: f64,
    pub drag: f64,
}

impl Load {
    pub fn valid(self) -> bool {
        self.depth >= 0. && self.drag >= 0. && self.depth.is_finite() && self.drag.is_finite()
    }

    pub fn force(self, compression: f64, rate: f64) -> f64 {
        self.drag * (compression - self.depth).max(0.) * rate.max(0.)
    }
}
