//! Continuous, weak, uniform comparison. No spatial sites, scheduler,
//! or integration steps. Evaluate the solution only where the dial
//! requests a reading, parametrized by that dial's own phase.
use super::{elastic, hand, law, marks, Check, Dials, AMPLITUDE, COLUMNS};
use aether_sea::{instruments::crossings, measure::Reading, prepare};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub(super) enum Medium {
    Elastic,
    Memory,
    Preloaded,
}

#[derive(Clone, Copy)]
pub(super) struct Mode {
    pub medium: Medium,
    pub wind: f64,
    pub observer: f64,
    pub harmonic: usize,
}

impl Mode {
    // In material coordinates z = w - a, where a is the stress-free
    // optical displacement. w' = p, p' = -b² z, a' = 2 gamma z.
    // a + 2 gamma p / b² is invariant, so w oscillates about *that*
    // displaced equilibrium. Partial preparation can set it to zero.
    pub(super) fn point(self, sign: f64, angle: f64) -> Reading {
        let hand = hand(elastic());
        let r = hand.n[0];
        let elapsed = angle * r / hand.p[1];
        let k = TAU * self.harmonic as f64 / 8.;
        let b = k * elastic().light;
        let gamma = match self.medium {
            Medium::Elastic => 0.,
            _ => 0.5 / law().shear.unwrap().tau,
        };
        let frequency = (b * b - gamma * gamma).sqrt();
        let (s, q) = (k * (self.observer - self.wind) * elapsed).sin_cos();
        let p = sign * b * s;
        let offset = match self.medium {
            Medium::Preloaded => 0.,
            _ => 2. * gamma * p / (b * b),
        };
        let (sn, cs) = (frequency * elapsed).sin_cos();
        let w = offset
            + (-gamma * elapsed).exp()
                * ((q - offset) * cs + (p + gamma * (q - offset)) * sn / frequency);
        Reading {
            clock: [r * angle.cos(), r * angle.sin()],
            tilt: 0.,
            light: AMPLITUDE * hand.n[4] * w,
        }
    }

    pub fn record(self, marks: usize, uneven: bool) -> Dials {
        let trace = |sign, mut seed| {
            (0..=4 * marks)
                .map(|i| {
                    let shift = if !uneven || i == 0 || i == 4 * marks {
                        0.
                    } else {
                        prepare::draw(&mut seed) * 0.8
                    };
                    self.point(sign, TAU * (i as f64 + shift) / marks as f64)
                })
                .collect()
        };
        Dials {
            a: trace(1., 73),
            b: trace(-1., 211),
        }
    }
}

pub(super) fn experiment() -> Check {
    println!("law,per_turn,jitter,mode,wind,observer,{COLUMNS},events_plus,events_minus");
    for medium in [Medium::Elastic, Medium::Memory, Medium::Preloaded] {
        for harmonic in [1, 5] {
            for (wind, observer) in [(0., 0.), (0.4, 0.), (-0.4, 0.), (0., -0.4), (0.4, 0.4)] {
                let mode = Mode {
                    medium,
                    wind,
                    observer,
                    harmonic,
                };
                for (per_turn, jitter) in [(128, false), (512, true), (2048, false)] {
                    let d = mode.record(per_turn, jitter);
                    let count =
                        |t: &[Reading]| crossings(t, super::FLOOR, t.len()).map(|v| v.len());
                    println!(
                        "{medium:?},{per_turn},{jitter},{harmonic},{wind},{observer},{},{},{}",
                        marks(&d),
                        count(&d.a)?,
                        count(&d.b)?
                    );
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_closed_form_follows_a_material_parcel_through_relaxation() {
        let h = hand(elastic());
        let k = TAU / 8.;
        let b = k * elastic().light;
        let tau = law().shear.unwrap().tau;
        // Independently step w, p, a at the initial parcel that will
        // cross the stationary aperture at this phase of the hand.
        let elapsed = 5.;
        let theta = elapsed * h.p[1] / h.n[0];
        let (s, q) = (-k * 0.4 * elapsed).sin_cos();
        for medium in [Medium::Elastic, Medium::Memory, Medium::Preloaded] {
            let model = Mode {
                medium,
                wind: 0.4,
                observer: 0.,
                harmonic: 1,
            };
            for sign in [-1., 1.] {
                let mut w = q;
                let mut p = sign * b * s;
                let mut a = if matches!(medium, Medium::Preloaded) {
                    -p / (tau * b * b)
                } else {
                    0.
                };
                let rate = if matches!(medium, Medium::Elastic) {
                    0.
                } else {
                    1. / tau
                };
                let dt = elapsed / 20_000.;
                for _ in 0..20_000 {
                    let mid_p = p - dt * 0.5 * b * b * (w - a);
                    let mid_z = w - a + dt * 0.5 * (p - rate * (w - a));
                    w += dt * mid_p;
                    p -= dt * b * b * mid_z;
                    a += dt * rate * mid_z;
                }
                let actual = model.point(sign, theta);
                assert!((w - actual.light / (h.n[4] * AMPLITUDE)).abs() < 4e-7);
            }
        }
    }

    #[test]
    fn changing_both_coordinate_velocities_cannot_change_the_record() {
        for medium in [Medium::Elastic, Medium::Memory, Medium::Preloaded] {
            let a = Mode {
                medium,
                wind: 0.4,
                observer: 0.,
                harmonic: 5,
            };
            let b = Mode {
                wind: 0.,
                observer: -0.4,
                ..a
            };
            let x = a.record(128, true);
            let y = b.record(128, true);
            assert_eq!(x.a, y.a);
            assert_eq!(x.b, y.b);
        }
    }
}
