//! Every child has this state machine, irrespective of its place or peers.
//! The only inputs are absorbed optical fields and application keys.
use aether_kindling::{energy, optics::FLOOR, Field, Law, Sheet, AMBIENT, N, TAP};
use std::collections::BTreeMap;

pub const PRICE: f64 = FLOOR;
pub const RETAIN: f64 = 0.75;

/// The original detector ends in a sink. The extra apparatus keeps a
/// physical account at each tap and can return each unused quarter.
#[derive(Clone, Copy)]
pub struct Coupling {
    pub fraction: f64,
    pub price: f64,
    pub recycle: bool,
}
impl Coupling {
    pub fn valid(self) -> bool {
        (0.0..=1.).contains(&self.fraction) && (1e-12..=1.).contains(&self.price)
    }
}

pub struct Worker {
    taps: Field,
    coupling: Option<Coupling>,
    medium: Sheet,
    charge: f64,
    heat_lost: f64,
    ledger: BTreeMap<u32, Reply>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct View {
    /// Untapped field in the original run. With a coupling this is the
    /// equivalent downstream field, including any returned power.
    pub field: Field,
    pub emitted: f64,
    pub heat: f64,
    pub work: f64,
    pub motion: f64,
    pub charge: f64,
    pub heat_lost: f64,
}

impl View {
    pub fn total(&self) -> f64 {
        self.heat + self.work + self.motion + self.charge
    }
    pub fn words(self) -> [u64; N + 6] {
        let mut frame = [0; N + 6];
        frame[..N].copy_from_slice(&self.field.map(f64::to_bits));
        frame[N..].copy_from_slice(
            &[
                self.heat,
                self.work,
                self.motion,
                self.charge,
                self.heat_lost,
                self.emitted,
            ]
            .map(f64::to_bits),
        );
        frame
    }
    pub fn parse(words: [u64; N + 6]) -> Self {
        let a = words.map(f64::from_bits);
        View {
            field: a[..N].try_into().unwrap(),
            heat: a[N],
            work: a[N + 1],
            motion: a[N + 2],
            charge: a[N + 3],
            heat_lost: a[N + 4],
            emitted: a[N + 5],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Absent,
    Empty,
    Insert,
    Cached,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct Reply {
    pub state: Status,
    pub ordinal: u32,
    pub result: u64,
}

impl Worker {
    pub fn new(law: Law) -> Self {
        Self {
            taps: [0.; N],
            coupling: None,
            medium: Sheet::new(law, [AMBIENT; N]).unwrap(),
            charge: 0.,
            heat_lost: 0.,
            ledger: BTreeMap::new(),
        }
    }
    pub fn coupled(c: Coupling) -> Self {
        assert!(c.valid());
        Self {
            coupling: Some(c),
            ..Self::new(aether_kindling::optics::relay())
        }
    }
    pub fn expose(&mut self, input: &Field) -> View {
        let r = self.medium.step(input);
        let emitted = energy(&r.field);
        let mut field = r.field;
        if let Some(c) = self.coupling {
            for (x, b) in field.iter_mut().zip(&mut self.taps) {
                let power = *x * *x;
                let unused = (1. - RETAIN) * *b;
                *b = RETAIN * *b + c.fraction * power;
                let mut sent = (1. - c.fraction) * power;
                if c.recycle {
                    sent += unused;
                } else {
                    self.heat_lost += unused;
                }
                *x = sent.sqrt();
            }
            // Rotation of a preparation must not change a debit by a ULP.
            let mut sorted = self.taps;
            sorted.sort_unstable_by(f64::total_cmp);
            self.charge = sorted.iter().sum();
        } else {
            self.heat_lost += (1. - RETAIN) * self.charge;
            self.charge = RETAIN * self.charge + TAP * emitted;
        }
        View {
            field,
            emitted,
            heat: self.medium.heat(),
            work: self.medium.stored(),
            motion: self.medium.motion(),
            charge: self.charge,
            heat_lost: self.heat_lost,
        }
    }
    pub fn offer(&mut self, key: u32) -> Reply {
        if let Some(&old) = self.ledger.get(&key) {
            return Reply {
                state: Status::Cached,
                ..old
            };
        }
        let price = self.coupling.map_or(PRICE, |c| c.price);
        if self.charge < price {
            return Reply {
                state: Status::Empty,
                ..Reply::default()
            };
        }
        if self.coupling.is_some() {
            let keep = (self.charge - price) / self.charge;
            for b in &mut self.taps {
                *b *= keep;
            }
        }
        self.charge -= price;
        let reply = Reply {
            state: Status::Insert,
            ordinal: self.ledger.len() as u32 + 1,
            result: (1..=u64::from(key)).sum(),
        };
        self.ledger.insert(key, reply);
        reply
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_kindling::{optics::relay, DARK};
    #[test]
    fn no_identity_or_prepaid_claim_and_the_same_key_is_local() {
        let mut child = Worker::new(relay());
        for _ in 0..50 {
            child.expose(&DARK);
        }
        assert_eq!(child.offer(7).state, Status::Empty);
        let mut field = DARK;
        field[2] = 1.;
        child.expose(&field);
        for _ in 0..240 {
            child.expose(&DARK);
        }
        let prior = child.charge;
        let reply = child.offer(7);
        assert_eq!(
            reply,
            Reply {
                state: Status::Insert,
                ordinal: 1,
                result: 28
            }
        );
        assert_eq!(child.offer(7).state, Status::Cached);
        assert_eq!(prior - PRICE, child.charge);
        assert_eq!(child.offer(3).ordinal, 2);
    }
}
