//! A pair of loads carried only by a shock. A stroke has to be paid in
//! full. Absolute times on the generated pulses belong to the laboratory.
use crate::{energy::Energy, Field, Flight, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Pool,
    Spill,
}

#[derive(Clone, Copy, Debug)]
pub struct Meter {
    pub clock_share: f64,
    pub tick: f64,
    pub work: f64,
    pub join: Join,
}

impl Default for Meter {
    fn default() -> Self {
        Self {
            clock_share: 0.5,
            tick: 0.25,
            work: 0.75,
            join: Join::Pool,
        }
    }
}

// Equal dates have a specified serialisation at the output port.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stroke {
    Work,
    Tick,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Pulse {
    pub at: f64,
    pub stroke: Stroke,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Account {
    pub ticks: usize,
    pub work: usize,
    pub dissipated: f64,
    pub spilled: f64,
    /// Limits of the unspent balances, including asymptotic equality.
    pub clock_left: f64,
    pub work_left: f64,
}

type Balance = [f64; 2];

// A resource guard for the numerical implementation. Exceeding it
// invalidates the run. It cannot send a stroke or certify silence.
fn push(list: &mut Vec<Pulse>, at: f64, stroke: Stroke) -> Result<()> {
    if list.len() >= 1_000_000 || !at.is_finite() {
        return Err("pulse list outside range");
    }
    list.push(Pulse { at, stroke });
    Ok(())
}

impl Meter {
    fn arms(self) -> [(f64, f64, Stroke); 2] {
        [
            (self.clock_share, self.tick, Stroke::Tick),
            (1. - self.clock_share, self.work, Stroke::Work),
        ]
    }

    fn charge(
        self,
        f: &Flight<'_>,
        i: usize,
        p: &mut Balance,
        out: &mut Vec<Pulse>,
        tail: Option<(Energy, [usize; 2])>,
    ) -> Result<()> {
        for (j, (share, price, stroke)) in self.arms().into_iter().enumerate() {
            if share == 0. {
                continue;
            }
            let mut count = 0usize;
            loop {
                let want = (((count + 1) as f64 * price) - p[j]) / share;
                if want == f64::INFINITY {
                    break;
                }
                let cap = f.capacity(i);
                let residual =
                    tail.and_then(|(e, prior)| e.remainder(share, price, prior[j] + count + 1));
                let when = if let Some(r) = residual.filter(|&r| r < cap * 0.5) {
                    f.fluxes()[i].tail_time(r)?
                } else {
                    f.time_to(i, want)?
                };
                let Some(t) = when else { break };
                push(out, t, stroke)?;
                count += 1;
            }
            let used = count as f64 * price;
            let gross = p[j] + f.capacity(i) * share;
            let left = gross - used;
            if !left.is_finite()
                || left < -128. * f64::EPSILON * gross
                || left > price * (1. + 128. * f64::EPSILON)
            {
                return Err("unresolved stroke balance");
            }
            p[j] = left.max(0.);
        }
        Ok(())
    }

    // The new boundary before each surviving piece absorbs all the
    // incident shocks since the preceding survivor, including its own.
    fn join(
        self,
        f: &Flight<'_>,
        old: &[Balance],
        ledger: &mut Account,
        out: &mut Vec<Pulse>,
    ) -> Result<Vec<Balance>> {
        let end = f.duration().ok_or("no finite merger")?;
        let mut prev = *f.kept().last().ok_or("no survivor")?;
        let mut next = vec![];
        for &to in f.kept() {
            let mut p = [0.; 2];
            let mut incident = 0;
            loop {
                prev = (prev + 1) % old.len();
                if f.fluxes()[prev].jump() > 0. {
                    incident += 1;
                    p[0] += old[prev][0];
                    p[1] += old[prev][1];
                }
                if prev == to {
                    break;
                }
            }
            if incident > 1 {
                if self.join == Join::Spill {
                    ledger.spilled += p[0] + p[1];
                    p = [0.; 2];
                } else {
                    for (j, (_, price, stroke)) in self.arms().into_iter().enumerate() {
                        while p[j] >= price {
                            push(out, end, stroke)?;
                            p[j] -= price;
                        }
                    }
                }
            }
            next.push(p);
        }
        Ok(next)
    }

    /// Dispatch individual paid strokes in causal order. A client
    /// allowed only the stroke must never receive this method's result.
    pub fn run(self, mut u: Field, mut send: impl FnMut(Pulse) -> Result<()>) -> Result<Account> {
        if !(0. ..=1.).contains(&self.clock_share)
            || ![self.tick, self.work]
                .iter()
                .all(|p| *p > 0. && p.is_finite())
        {
            return Err("invalid load");
        }
        let mut pockets = vec![[0.; 2]; u.parts().len()];
        let mut ledger = Account::default();
        let mut now = 0.;
        let initial = u.energy();
        let invariant = Energy::of(&u);
        let steady = 0.5 * u.momentum().powi(2) / u.period();
        loop {
            let f = u.flight()?;
            // Only after *all* credit has flowed into a single shock
            // with no spill does global conservation equal that local
            // balance. This is an inverse solver, never a quota.
            let tail = if f.duration().is_none() && u.shocks() == 1 && ledger.spilled == 0. {
                invariant.map(|e| (e, [ledger.ticks, ledger.work]))
            } else {
                None
            };
            let mut due = vec![];
            for (i, p) in pockets.iter_mut().enumerate() {
                if f.fluxes()[i].jump() > 0. {
                    ledger.dissipated += f.capacity(i);
                    self.charge(&f, i, p, &mut due, tail)?;
                } else if *p != [0.; 2] {
                    return Err("credit without a shock");
                }
            }
            let next = f.next()?;
            if next.is_some() {
                pockets = self.join(&f, &pockets, &mut ledger, &mut due)?;
            }
            due.sort_by(|a, b| a.at.total_cmp(&b.at).then(a.stroke.cmp(&b.stroke)));
            for mut pulse in due {
                pulse.at += now;
                if !pulse.at.is_finite() {
                    return Err("date outside range");
                }
                match pulse.stroke {
                    Stroke::Tick => ledger.ticks += 1,
                    Stroke::Work => ledger.work += 1,
                }
                send(pulse)?;
            }
            let Some(v) = next else { break };
            now += f.duration().unwrap();
            u = v;
        }
        for p in pockets {
            ledger.clock_left += p[0];
            ledger.work_left += p[1];
        }
        let paid = ledger.ticks as f64 * self.tick + ledger.work as f64 * self.work;
        let spent = paid + ledger.spilled + ledger.clock_left + ledger.work_left;
        if !spent.is_finite()
            || !steady.is_finite()
            || (ledger.dissipated - spent).abs() > 1e-8 * ledger.dissipated
            || (steady + spent - initial).abs() > 1e-8 * initial
        {
            return Err("unresolved total stroke balance");
        }
        Ok(ledger)
    }
}
