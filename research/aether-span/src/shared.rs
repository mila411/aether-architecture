//! A common ruler and two sensing polarizations. At a coincidence only
//! the sum mode talks to a shared record. No choice of a first writer.
use crate::{field::*, readout::*, witness::*};

#[derive(Debug, Clone, Copy)]
pub struct Impact {
    pub site: usize,
    pub end: usize,
    pub contact: Contact,
}

#[derive(Clone, Debug)]
pub struct Instrument {
    first: Pair,
    second: Line,
    bank: Record,
    separate: Option<Record>,
    old: [Vec<f64>; 2],
}
impl Instrument {
    /// The two eyes have independent local springs. Their only possible
    /// coupling is through the recording motion.
    pub fn new(first: Pair, second: Line, bank: Record, independent: bool) -> Self {
        assert_eq!(first.rho, 0.);
        assert_eq!(first.eye.sites.len(), second.sites.len());
        assert_eq!(first.eye.bond(), second.bond());
        assert!(bank
            .modes
            .iter()
            .all(|m| m.sites.len() == second.sites.len()));
        Self {
            first,
            second,
            separate: independent.then(|| bank.clone()),
            bank,
            old: Default::default(),
        }
    }
    pub fn ruler(&self) -> &Line {
        &self.first.rule
    }
    pub fn eyes(&self) -> [&Line; 2] {
        [&self.first.eye, &self.second]
    }
    pub fn energy(&self) -> f64 {
        self.first.energy()
            + self.second.energy()
            + self.bank.energy()
            + self.separate.as_ref().map_or(0., Record::energy)
    }
    /// A laboratory copy can separate earlier impulses in the common bank.
    pub fn bank(&self) -> &Record {
        &self.bank
    }
    /// External, energy-neutral intervention on the partner only.
    pub fn turn_other(&mut self) {
        for v in &mut self.second.sites {
            v.p = -v.p;
        }
    }
    pub fn heat(&self) -> f64 {
        self.bank.heat + self.separate.as_ref().map_or(0., |r| r.heat)
    }
    pub fn clear(&self) -> bool {
        self.first.margin() > 0. && self.second.clear(self.first.dt)
    }
    pub fn advance(&mut self) -> Vec<Impact> {
        for (old, l) in self.old.iter_mut().zip([&self.first.eye, &self.second]) {
            old.clear();
            old.extend(l.sites.iter().map(|v| v.q));
        }
        self.first.step();
        self.second.step(self.first.dt);
        self.bank.step(self.first.dt);
        if let Some(r) = &mut self.separate {
            r.step(self.first.dt)
        }
        let a = births(&self.old[0], &self.first.eye.sites);
        let b = births(&self.old[1], &self.second.sites);
        let mut hits = Vec::with_capacity(a.len() + b.len());
        if a.is_empty() && b.is_empty() {
            return hits;
        }
        // Group only coincident gates. All distinct sites read and change
        // disjoint record velocities, irrespective of iteration order.
        for &j in &a {
            let mark = Mark::encode(self.first.rule.sample(j));
            let v = &mut self.first.eye.sites[j];
            if self.separate.is_none() && b.binary_search(&j).is_ok() {
                let u = &mut self.second.sites[j];
                let old = [v.p, u.p];
                let c = self.bank.coincide(j, v, u, mark);
                for (end, p) in [v.p, u.p].into_iter().enumerate() {
                    let paid = 0.5 * (old[end] - p) * (old[end] + p);
                    hits.push(Impact {
                        site: j,
                        end,
                        contact: Contact { paid, ..c },
                    });
                }
            } else {
                hits.push(Impact {
                    site: j,
                    end: 0,
                    contact: self.bank.touch(j, v, mark),
                });
            }
        }
        for j in b {
            if self.separate.is_none() && a.binary_search(&j).is_ok() {
                continue;
            }
            let mark = Mark::encode(self.first.rule.sample(j));
            let r = self.separate.as_mut().unwrap_or(&mut self.bank);
            hits.push(Impact {
                site: j,
                end: 1,
                contact: r.touch(j, &mut self.second.sites[j], mark),
            });
        }
        hits
    }
}
