#![forbid(unsafe_code)]
//! One incident field on a periodic elastic strip. No launch identity enters
//! the contact. All illuminated depths share the velocity of one surface.
pub mod apparatus;
mod contact;
pub mod drum;
pub mod field;
pub mod lab;
pub mod marks;

pub type Result<T> = std::result::Result<T, &'static str>;
pub const C: f64 = 8.;
pub const LENGTH: usize = 16;

/// Compensation is numerical bookkeeping, never an input to the material.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sum(f64, f64);
impl Sum {
    pub fn add(&mut self, x: f64) {
        let z = x - self.1;
        let v = self.0 + z;
        self.1 = (v - self.0) - z;
        self.0 = v;
    }
    pub fn get(self) -> f64 {
        self.0
    }
}
