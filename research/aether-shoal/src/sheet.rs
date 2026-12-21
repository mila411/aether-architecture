use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    Ring,
    Open,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Ledger {
    pub input: f64,
    pub returned: f64,
    pub transmitted: f64,
    pub heat: f64,
    pub escaped: f64,
}
impl Ledger {
    pub fn spent(&self) -> f64 {
        self.returned + self.transmitted + self.heat + self.escaped
    }
    pub fn add(&mut self, t: Self) {
        self.input += t.input;
        self.returned += t.returned;
        self.transmitted += t.transmitted;
        self.heat += t.heat;
        self.escaped += t.escaped;
    }
}

/// Optical action is local. Both mechanical characteristics leave for
/// neighbouring samples before the average. There is no persistent port.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub field: Vec<Motion>,
    pub air: Medium,
    pub edge: Boundary,
}

fn square(x: Motion, y: Motion) -> f64 {
    Motion {
        right: x.right - y.right,
        left: x.left - y.left,
    }
    .energy()
}
impl Medium {
    /// Weighted variance of the three incoming samples. Compute it without
    /// subtracting the measured energies of successive worlds.
    pub fn dissipation(self, x: Motion, y: Motion, z: Motion) -> f64 {
        let d = self.spread;
        d * ((1. - 2. * d) * (square(x, y) + square(y, z)) + d * square(x, z))
    }
}

impl Sheet {
    pub fn new(n: usize, air: Medium, edge: Boundary) -> Self {
        air.validate();
        assert!(n > 2);
        Self {
            field: vec![Motion::default(); n],
            air,
            edge,
        }
    }
    pub fn energy(&self) -> f64 {
        self.field.iter().map(|m| m.energy()).sum()
    }
    pub fn tick(&mut self, light: impl FnMut(usize) -> Beam) -> Ledger {
        let mut bill = self.contact(light, |_, _| {});
        bill.add(self.advance());
        bill
    }
    /// A tap records light that has already left. It cannot alter the field.
    pub fn contact(
        &mut self,
        mut light: impl FnMut(usize) -> Beam,
        mut tap: impl FnMut(usize, Exit),
    ) -> Ledger {
        let mut bill = Ledger::default();
        for (i, m) in self.field.iter_mut().enumerate() {
            let x = light(i);
            if x.ray != DARK {
                bill.input += x.ray.energy();
                let y = self.air.expose(m, x);
                bill.returned += y.reflected.energy();
                bill.transmitted += y.through.energy();
                tap(i, y);
            }
        }
        bill
    }
    /// One transport and diffusion step after all local contacts.
    pub fn advance(&mut self) -> Ledger {
        let mut bill = Ledger::default();
        let n = self.field.len();
        let old = &self.field;
        let zero = Motion::default();
        let open = self.edge == Boundary::Open;
        let sample = |i: usize| {
            if !self.air.drift {
                return old[i];
            }
            Motion {
                right: if i > 0 {
                    old[i - 1].right
                } else if open {
                    0.
                } else {
                    old[n - 1].right
                },
                left: if i < n - 1 {
                    old[i + 1].left
                } else if open {
                    0.
                } else {
                    old[0].left
                },
            }
        };
        if open {
            if self.air.drift {
                bill.escaped += 2. * (old[0].left.powi(2) + old[n - 1].right.powi(2));
            }
            bill.escaped += self.air.spread * (sample(0).energy() + sample(n - 1).energy());
        }
        let mut a = if open { zero } else { sample(n - 1) };
        let mut b = sample(0);
        let mut next = Vec::with_capacity(n);
        for i in 0..n {
            let c = if i < n - 1 {
                sample(i + 1)
            } else if open {
                zero
            } else {
                sample(0)
            };
            next.push(self.air.smooth(a, b, c));
            bill.heat += self.air.dissipation(a, b, c);
            a = b;
            b = c;
        }
        self.field = next;
        bill
    }
    pub fn dark(&mut self) -> Ledger {
        self.tick(|_| Beam::OFF)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn energy_closes_on_a_ring_and_at_a_free_boundary() {
        for edge in [Boundary::Open, Boundary::Ring] {
            for drift in [true, false] {
                for spread in [0., 0.125, 0.25, 0.5] {
                    let mut t = Sheet::new(
                        19,
                        Medium {
                            spread,
                            drift,
                            ..Medium::default()
                        },
                        edge,
                    );
                    for n in 0..256 {
                        let e = t.energy();
                        let l = t.tick(|i| {
                            if (n + i) % 11 == 0 {
                                Beam::new(phase(H + V, i as f64), n % 3 == 0)
                            } else {
                                Beam::OFF
                            }
                        });
                        assert!(l.heat >= 0. && l.escaped >= 0.);
                        if edge == Boundary::Ring {
                            assert_eq!(l.escaped, 0.);
                        }
                        assert!((e + l.input - l.spent() - t.energy()).abs() < 2e-13 * (1. + e));
                    }
                }
            }
        }
    }
    #[test]
    fn a_local_kick_has_a_finite_cone() {
        let mut t = Sheet::new(65, Medium::default(), Boundary::Open);
        for n in 1..=16 {
            t.tick(|i| {
                if n == 1 && i == 32 {
                    Beam::new(H, false)
                } else {
                    Beam::OFF
                }
            });
            for (i, m) in t.field.iter().enumerate() {
                if i.abs_diff(32) > 2 * n {
                    assert_eq!(*m, Motion::default());
                }
            }
        }
    }
}
