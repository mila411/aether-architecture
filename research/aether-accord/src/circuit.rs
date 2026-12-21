//! Lossless couplers and two finite flights. Only signed light crosses.
use crate::*;
use std::f64::consts::FRAC_1_SQRT_2 as S;

pub type Light = [Ray; 2];
pub fn power([a, b]: Light) -> f64 {
    a.energy() + b.energy()
}

/// A quarter turn in each polarization. Positive phase on the first arm
/// directs more of the tapped power to the second, locally near zero.
pub fn hybrid([u, v]: Light) -> Light {
    [(v + u.turn(1.)) * S, (u + v.turn(1.)) * S]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wiring {
    #[default]
    Cross,
    Reverse,
    Local,
    Cut,
    One,
    Equal,
}

impl Wiring {
    pub const INITIAL: [Self; 5] = [
        Self::Cross,
        Self::Reverse,
        Self::Local,
        Self::Cut,
        Self::One,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Cross => "cross",
            Self::Reverse => "reverse",
            Self::Local => "local",
            Self::Cut => "cut",
            Self::One => "one",
            Self::Equal => "equal",
        }
    }
    /// Returned fields, and power absorbed at the break.
    pub fn route(self, light: Light) -> (Light, f64) {
        match self {
            Self::Cross => (hybrid(light), 0.),
            Self::Reverse => {
                let [a, b] = hybrid(light);
                ([b, a], 0.)
            }
            Self::Local => (light, 0.),
            // Split each tap equally between the two actuators in
            // noninterfering modes. Only energy reaches the momentum law.
            Self::Equal => ([H * (0.5 * power(light)).sqrt(); 2], 0.),
            Self::Cut => ([DARK; 2], power(light)),
            Self::One => {
                let [a, b] = hybrid(light);
                ([a, DARK], b.energy())
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Circuit {
    pub paths: [Section; 2],
    pub flights: [Guide; 2],
    pub wiring: Wiring,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub arms: Light,
    pub plus: Ray,
    /// Second minus first, with balanced attenuation.
    pub minus: Ray,
    pub launched: Light,
    pub arrived: Light,
    pub heat: f64,
    pub dump: f64,
}
impl Reading {
    pub fn exported(self) -> f64 {
        self.plus.energy() + self.minus.energy() + self.heat + self.dump
    }
}

impl Default for Circuit {
    fn default() -> Self {
        Self::new(Wiring::Cross, 2)
    }
}
impl Circuit {
    pub fn new(wiring: Wiring, flight: usize) -> Self {
        Self {
            paths: [Section::default(); 2],
            flights: std::array::from_fn(|_| Guide::new(flight)),
            wiring,
        }
    }
    pub fn energy(&self) -> f64 {
        self.paths.iter().map(|s| s.energy()).sum::<f64>()
            + self.flights.iter().map(Guide::energy).sum::<f64>()
    }
    pub fn contact(&mut self, input: Light) -> Reading {
        self.pass(input, None)
    }
    /// Bench intervention. Absorb both new taps and pay for independent
    /// replacements at the entrance to the two flights. Keep old arrivals.
    pub fn replace_taps(&mut self, input: Light, pump: Light) -> Reading {
        self.pass(input, Some(pump))
    }
    fn pass(&mut self, input: Light, source: Option<Light>) -> Reading {
        let arrived = self.flights.each_ref().map(Guide::exit);
        let [a, b] = &mut self.paths;
        let pa = a.pass(input[0], arrived[0]);
        let pb = b.pass(input[1], arrived[1]);
        let arms = [pa.through * S, pb.through * S];
        let (plus, minus) = arms[0].mix(arms[1], 0.5);
        let (launched, lost) = match source {
            Some(replacement) => (replacement, power(arms)),
            None => self.wiring.route(arms),
        };
        for (guide, ray) in self.flights.iter_mut().zip(launched) {
            guide.advance(ray);
        }
        Reading {
            arms,
            plus,
            minus,
            launched,
            arrived,
            heat: pa.heat + pb.heat,
            dump: pa.spent.energy() + pb.spent.energy() + lost,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_quarter_turn_pays_the_lagging_arm() {
        let [left, right] = hybrid([H.turn(1.), H]);
        assert_eq!(left, DARK);
        assert!((right.energy() - 2.).abs() < 1e-15);
    }

    #[test]
    fn no_remote_motion_before_arrival() {
        for cells in [1, 2, 7, 13] {
            let mut r = Circuit::new(Wiring::Cross, cells);
            r.contact([V, DARK]);
            for _ in 1..cells {
                r.contact([DARK; 2]);
            }
            assert_eq!(r.paths[1], Section::default());
            r.contact([DARK; 2]);
            assert!(r.paths[1].p > 0.);
        }
    }

    #[test]
    fn account_for_every_exit_and_exchange_under_arm_swap() {
        for wiring in Wiring::INITIAL.into_iter().chain([Wiring::Equal]) {
            let mut a = Circuit::new(wiring, 7);
            let mut b = a.clone();
            for i in 0..900 {
                let x = [phase(H + V, i as f64), V.turn(1.) * (i % 5) as f64];
                let e = a.energy() + power(x);
                let out = a.contact(x);
                let flipped = b.contact([x[1], x[0]]);
                if wiring != Wiring::One {
                    assert_eq!(a.paths, [b.paths[1], b.paths[0]]);
                    assert_eq!((out.plus, out.minus), (flipped.plus, -flipped.minus));
                }
                assert!((e - a.energy() - out.exported()).abs() < 2e-14 * e.max(1.));
            }
        }
    }
}
