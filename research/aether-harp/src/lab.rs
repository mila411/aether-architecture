//! External records only. Deleting this laboratory leaves the law intact.
use crate::{Harp, Intervention, Inventory, Reading, Setup, Sum, C};

#[derive(Clone, Debug, Default)]
pub struct Contact {
    pub start: usize,
    /// First step outside this observed contact (possibly the current cut).
    pub end: usize,
    pub sites: usize,
    pub left: usize,
    pub right: usize,
    pub deposit: Sum,
    pub refund: Sum,
}
impl Contact {
    pub fn net(&self) -> f64 {
        self.deposit.get() - self.refund.get()
    }
}
#[derive(Clone, Debug)]
pub struct Lab {
    body: Harp,
    pub tick: usize,
    pub visits: usize,
    pub contacts: Vec<Contact>,
    pub escape: Option<usize>,
    in_face: [bool; 2],
    pub returned: Sum,
    pub lost: Sum,
    pub paid: Sum,
    pub received: Sum,
    pub local_error: f64,
    pub balance_error: f64,
    pub momentum_error: f64,
    pub span_error: f64,
    pub work_error: f64,
    pub route_error: f64,
    pub unresolved: Sum,
    pub carried: Sum,
    crossed: Sum,
}
impl Lab {
    pub fn new(s: Setup) -> Self {
        let mut y = Self {
            body: Harp::new(s).expect("supported preparation"),
            tick: 0,
            visits: 0,
            in_face: [false; 2],
            contacts: Vec::new(),
            escape: None,
            returned: Sum::default(),
            lost: Sum::default(),
            paid: Sum::default(),
            received: Sum::default(),
            crossed: Sum::default(),
            carried: Sum::default(),
            local_error: 0.,
            balance_error: 0.,
            work_error: 0.,
            momentum_error: 0.,
            span_error: 0.,
            route_error: 0.,
            unresolved: Sum::default(),
        };
        y.audit();
        y
    }
    pub fn world(&self) -> &Harp {
        &self.body
    }

    /// Independent counts in the lab. A positive gain indicates possible
    /// contact, not that the receiver gained or kept any energy.
    pub fn step(&mut self) -> Reading {
        let n = self.body.setup().n;
        let r = self
            .body
            .step()
            .unwrap_or_else(|e| panic!("step {} at {:?}: {e}", self.tick, self.body.setup()));
        for (i, &e) in r.incident.iter().enumerate() {
            self.visits += usize::from(e > 0. && !self.in_face[i]);
            self.in_face[i] = e > 0.;
        }
        for e in r.across {
            self.crossed.add(e)
        }
        for e in r.missed {
            if e > 0. {
                self.lost.add(e);
                self.escape = Some(self.tick)
            }
        }
        for &e in &r.received {
            self.received.add(e)
        }
        for (i, ex) in r.cells.iter().enumerate() {
            let w = ex.work / n as f64;
            self.local_error = self.local_error.max(ex.residual);
            if ex.unresolved {
                self.unresolved.add(w.abs())
            }
            if ex.gain == 0. {
                continue;
            }
            if self.contacts.last().is_none_or(|c| c.end < self.tick) {
                self.contacts.push(Contact {
                    start: self.tick,
                    ..Contact::default()
                });
            }
            let c = self.contacts.last_mut().unwrap();
            c.end = self.tick + 1;
            c.sites += 1;
            c.left += usize::from(i + 1 == n);
            c.right += usize::from(i == n);
            if w > 0. {
                self.paid.add(w);
                c.deposit.add(w)
            } else {
                self.returned.add(-w);
                c.refund.add(-w)
            }
        }
        self.tick += 1;
        r
    }

    pub fn branch(&self, mode: Intervention) -> Self {
        self.try_branch(mode).expect("admissible diagnostic branch")
    }
    pub fn try_branch(&self, mode: Intervention) -> crate::Result<Self> {
        let mut b = self.clone();
        b.carried.add(b.body.intervene(mode)?);
        b.audit();
        Ok(b)
    }

    pub fn audit(&mut self) -> Inventory {
        let v = self.body.inventory();
        let s = self.body.setup();
        let held = self.carried.get();
        let de = (v.energy() + held - s.price()).abs();
        let dp = v.momentum().peak();
        let dw = (v.receiver + held - (self.paid.get() - self.returned.get())).abs();
        let dx = (v.width - (8. + v.slip[1] - v.slip[0])).abs();
        let mut dr: f64 = 0.;
        for i in 0..2 {
            let part = self.crossed.get() - v.crossing[1 - i];
            let impulse = C * (v.steering[i].x + v.bend_p[i].x);
            dr = dr.max((impulse + if i == 0 { part } else { -part }).abs());
        }
        assert!(
            de <= 1e-10 * s.dose
                && dp <= 1e-10 * s.dose
                && dw <= 1e-10 * s.dose
                && dx <= 1e-10 * v.width
                && dr <= 1e-10 * (s.dose + self.crossed.get()),
            "unbalanced section {}: {de} {dp} {dw} {dx} {dr}",
            self.tick
        );
        assert!(
            (v.source.energy() - self.received.get() - (s.price() - s.dose)).abs() < 1e-11 * s.dose
        );
        assert!((v.source.axial * C + s.dose - self.received.get()).abs() < 1e-10 * s.dose);
        assert!((self.lost.get() - v.outgoing.iter().sum::<f64>()).abs() < 1e-11 * s.dose);
        self.balance_error = self.balance_error.max(de);
        self.momentum_error = self.momentum_error.max(dp);
        self.work_error = self.work_error.max(dw);
        self.span_error = self.span_error.max(dx);
        self.route_error = self.route_error.max(dr);
        v
    }
    pub fn through(&mut self, tick: usize) -> Inventory {
        assert!(self.tick <= tick);
        while self.tick < tick {
            self.step();
        }
        self.audit()
    }
}

/// The bench can lift a slack stop or set aside one component of the
/// oscillator. Never part of a step. The ordinary branch keeps both.
#[derive(Clone, Copy, Debug)]
pub enum Control {
    Lift,
    RemoveQ,
    RemoveP,
}

impl Lab {
    /// Fit the same stop later on a harmonic copy, without making it
    /// pay or refund elastic energy at the change of law.
    pub fn fit_slack_stop(&self, gap: f64, pad: f64) -> crate::Result<Self> {
        let crate::Spring::Harmonic { omega } = self.body.setup.load.spring else {
            return Err("requires a harmonic receiver");
        };
        let mut b = self.clone();
        b.body.setup.load.spring = crate::Spring::Guarded { omega, gap, pad };
        b.body.setup.load.validate(1. / b.body.setup.n as f64)?;
        if b.body.pairs.iter().any(|p| p.q > gap) {
            return Err("installing stop under tension");
        }
        b.audit();
        Ok(b)
    }
    pub fn control(&self, change: Control) -> crate::Result<Self> {
        let load = self.body.setup.load;
        let crate::Spring::Guarded { omega, gap, .. } = load.spring else {
            return Err("requires a guarded spring");
        };
        if self.body.pairs().iter().any(|x| x.q > gap) {
            return Err("stop still in compression");
        }
        let mut b = self.clone();
        let h = 1. / self.body.setup.n as f64;
        match change {
            Control::Lift => b.body.setup.load.spring = crate::Spring::Harmonic { omega },
            Control::RemoveQ => {
                for x in &mut b.body.pairs {
                    b.carried.add(h * load.potential(x.q));
                    x.q = 0.;
                }
            }
            Control::RemoveP => {
                for x in &mut b.body.pairs {
                    b.carried.add(h * x.p * x.p / (2. * load.mu));
                    x.p = 0.;
                }
            }
        }
        b.audit();
        Ok(b)
    }
}
