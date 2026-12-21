//! The comparison actually available to the moving receiver.
use crate::*;
use aether_vigil::{optics::TOLL, Output};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visit {
    pub sum: Ray,
    pub difference: Ray,
    pub load: Ray,
    pub input: Ray,
    pub body: Output,
}

impl Visit {
    pub fn effect(self) -> bool {
        self.load.energy() >= TOLL
    }
    /// The report is available separately to pay for further illumination.
    pub fn loss(self) -> f64 {
        self.sum.energy()
            + self.load.energy()
            + self.body.reflection.energy()
            + self.body.dump.energy()
    }
}

pub fn compare(body: &mut Witness, reference: Ray, mouth: Ray) -> Visit {
    let (sum, difference) = reference.mix(mouth, 0.5);
    let (load, input) = DARK.mix(difference, 0.5);
    Visit {
        sum,
        difference,
        load,
        input,
        body: body.contact(input),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swap_and_invert_keeps_one_aperture() {
        let (mut a, mut b) = (Witness::default(), Witness::default());
        for i in 0..256 {
            let x = phase(H + V, i as f64);
            let y = phase(H + -V, 0.73 * i as f64);
            let d = compare(&mut a, x, y);
            let n = compare(&mut b, -y, -x);
            assert_eq!(d.sum, -n.sum);
            assert_eq!(d.difference, n.difference);
            assert_eq!(d.body, n.body);
            assert_eq!(a.motion, b.motion);
        }
    }
}
