//! An optional intervention mounted before launch. A delayed trigger
//! is an actual packet of paid work and lives for one flight only.
use crate::field::{Flash, Meeting, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delay {
    Now,
    One,
}

#[derive(Clone, Debug)]
pub struct Shutter {
    mounted: Vec<bool>,
    delay: Delay,
    limit: f64,
    flying: Vec<Option<Flash>>,
}
#[derive(Clone, Copy, Default)]
pub struct Account {
    pub spent: f64,
    pub collected: f64,
    pub closures: usize,
}
impl Shutter {
    pub fn new(mounted: Vec<bool>, delay: Delay, limit: f64) -> Self {
        assert!(limit >= 0.);
        Self {
            flying: vec![None; mounted.len()],
            mounted,
            delay,
            limit,
        }
    }
    pub fn in_flight(&self) -> f64 {
        self.flying.iter().flatten().map(|f| f.work).sum()
    }
    pub fn step(&mut self, w: &mut World, mut audit: impl FnMut(usize, Meeting, bool)) -> Account {
        assert_eq!(self.mounted.len(), w.motion().len());
        let mut account = Account::default();
        let mut close = Vec::new();
        w.inspect(false, |i, c| {
            let pulse = if self.delay == Delay::One && self.mounted[i] {
                std::mem::replace(&mut self.flying[i], c.flash())
            } else {
                c.flash()
            };
            let mut shut = false;
            if let Some(f) = pulse {
                account.spent += f.work;
                if self.mounted[i] && f.work <= self.limit {
                    shut = true;
                    close.push(i);
                }
            }
            audit(i, c, shut);
        });
        // Rays travel one bond per update. They can be taken before
        // the next encounter without touching the other direction.
        account.closures = close.len();
        for i in close {
            account.collected += w.collect(i);
        }
        account
    }
}
