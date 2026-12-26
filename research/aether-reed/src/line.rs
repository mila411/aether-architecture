//! Evaluate the characteristic network on successive incident labels.
//! For a ray leaving hand i at s put q = s + c[i]. Reflection occurs
//! at q + α z. Either output reaches its next hand at local label
//! q' = q + 1 + z. Only the numerical sweep uses these labels.
use crate::{
    contact::{Hand, Pawl, Pulse, Sight, MASS},
    driver::Supply,
    fold::{Fold, Piece, Slide},
    Bench, Result,
};
use aether_shuttle::shuttle::CUT;
use std::collections::VecDeque;

const EPS: f64 = 2e-13;
#[derive(Clone, Copy, Debug, Default)]
struct Strip {
    end: f64,
    incoming: [Pulse; 2],
}

/// A simultaneous cut in the medium, separate from the staggered sweep.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Account {
    pub before: f64,
    pub after: f64,
    pub stored: f64,
    pub heat: f64,
    pub kinetic: f64,
    pub contacts: f64,
    pub kept: f64,
    pub spring: f64,
    pub collected: f64,
    pub peak_exchange_error: f64,
    pub error: f64,
}
impl Account {
    pub fn total(self) -> f64 {
        self.before
            + self.after
            + self.stored
            + self.heat
            + self.kinetic
            + self.contacts
            + self.kept
            + self.spring
            + self.collected
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Knot {
    pub q: f64,
    pub date: f64,
    pub extension: f64,
    pub heat: f64,
    pub stored: f64,
    pub clock: f64,
    pub report: f64,
    pub spring: f64,
    pub gain: f64,
}

/// A beam is indexed by its source, including any reflected share.
/// Positive exchange pays the fold. Negative exchange draws from it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bill {
    pub emitted: f64,
    pub upstream: f64,
    pub downstream: f64,
    pub exchange: f64,
    pub area_in_flight: f64,
    pub absorbed: f64,
    pub delivered_area: f64,
}
impl Bill {
    fn before(&mut self, power: f64, width: f64) {
        self.upstream += power * width;
        self.area_in_flight += power * width;
    }
    pub fn residual(self) -> f64 {
        let energy = self.emitted - self.upstream - self.downstream - self.exchange - self.absorbed;
        let area = self.emitted - self.delivered_area - self.area_in_flight;
        energy.abs().max(area.abs())
    }
}
#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub bills: [Bill; 2],
    pub clock_work: f64,
    pub return_work: f64,
    pub ledger: Account,
    pub path: Vec<Knot>,
    pub minimum_gain: f64,
    pub maximum_gain: f64,
    pub peak_extension: f64,
    pub strips: usize,
    /// Flight of the infinitesimal characteristic on which the
    /// corresponding outgoing bill reaches its full displacement.
    pub crossing: [Option<Crossing>; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub fold: f64,
    pub there: f64,
    pub back: f64,
    pub extension: f64,
}

#[derive(Debug)]
pub(crate) struct Pass {
    pub log: [Vec<Sight>; 2],
    pub catches: [Pawl; 2],
    pub trace: Trace,
}

struct Guide {
    moving: bool,
    surface: Fold,
    queue: VecDeque<Strip>,
    trace: Trace,
}

impl Guide {
    fn new(law: Option<Slide>, u: f64) -> Result<Self> {
        Ok(Self {
            moving: law.is_some(),
            surface: law.unwrap_or(Slide::STANDARD).mount(u)?,
            queue: VecDeque::from([Strip {
                end: 1.,
                ..Strip::default()
            }]),
            trace: Trace {
                path: vec![Knot {
                    gain: 1.,
                    ..Knot::default()
                }],
                minimum_gain: 1.,
                maximum_gain: 1.,
                ..Trace::default()
            },
        })
    }
    fn receive(&mut self, q: f64) -> Result<Strip> {
        while self.queue.front().is_some_and(|s| s.end <= q + EPS) {
            self.queue.pop_front();
        }
        self.queue.front().copied().ok_or("no past characteristic")
    }

    // The last strip may straddle a physical cut. Stop *at* the cut
    // by solving for its incident width and leave the rest upstream.
    fn move_until(&mut self, q: f64, h: f64, power: f64) -> Result<(f64, Piece)> {
        if !self.moving {
            return Ok((h, Piece::FIXED));
        }
        let old = self.surface;
        let whole = self.surface.scatter(h, power)?;
        if self.surface.time(q + h) <= CUT + EPS {
            return Ok((h, whole));
        }
        let (mut lo, mut hi) = (0., h);
        for _ in 0..40 {
            let w = (lo + hi) / 2.;
            let mut partial = old;
            partial.scatter(w, power)?;
            if partial.time(q + w) < CUT {
                lo = w
            } else {
                hi = w
            }
        }
        self.surface = old;
        Ok((hi, self.surface.scatter(hi, power)?))
    }

    fn send(
        &mut self,
        bench: Bench,
        q: f64,
        h: f64,
        out: [Pulse; 2],
        hands: &[Hand; 2],
    ) -> Result<()> {
        let power = out[0].power() + out[1].power();
        let start = self.surface.time(q);
        if start >= CUT - EPS {
            self.trace.ledger.before += power * h;
            for (entry, p) in self.trace.bills.iter_mut().zip(out) {
                entry.before(p.report.norm2(), h);
            }
            return Ok(());
        }
        let (w, step) = self.move_until(q, h, power)?;
        let rho = bench.meter.reflect;
        let next = Pulse::scatter(out, step.gain, rho);
        let begin = q + 1. + step.before;
        let end = q + w + 1. + step.after;
        if !(end > begin
            && self
                .queue
                .back()
                .is_none_or(|s| (s.end - begin).abs() < 4e-11))
        {
            return Err("broken or overtaking characteristic");
        }
        self.queue.push_back(Strip {
            end,
            incoming: next,
        });
        let trace = &mut self.trace;
        let when = self.surface.time(q + w);
        let c = bench.halves();
        trace.strips += 1;
        trace.minimum_gain = trace.minimum_gain.min(step.gain);
        trace.maximum_gain = trace.maximum_gain.max(step.gain);
        trace.peak_extension = trace.peak_extension.max(step.after);
        trace.ledger.peak_exchange_error =
            trace.ledger.peak_exchange_error.max(step.residual.abs());
        trace.ledger.before += power * (h - w);
        let flight = c.map(|d| (end - CUT - d).clamp(0., end - begin));
        for i in 0..2 {
            trace.ledger.after += flight[i] * next[i].power();
            let intercepted = w * (1. - step.gain);
            trace.clock_work += out[i].clock.iter().map(|a| a * a).sum::<f64>() * intercepted;
            trace.return_work += out[i].spring.powi(2) * intercepted;
            let bill = &mut trace.bills[i];
            let power = out[i].report.norm2();
            bill.before(power, h - w);
            bill.exchange += power * intercepted;
            let waiting = (rho * flight[i] + (1. - rho) * flight[1 - i]) * step.gain;
            bill.downstream += waiting * step.gain * power;
            bill.area_in_flight += waiting * out[i].report.0;
            if bench.meter.fee == 0. || trace.crossing[i].is_some() {
                continue;
            }
            if let Some(s) = hands[i].pawl.own {
                let delta = s + c[i] - q;
                if delta >= -EPS && delta <= w + EPS {
                    let f = (delta / w).clamp(0., 1.);
                    let z = step.before + (step.after - step.before) * f;
                    trace.crossing[i] = Some(Crossing {
                        fold: start + (when - start) * f,
                        there: s + 2. * c[i] + z,
                        back: s + 1. + z,
                        extension: z,
                    });
                }
            }
        }
        // Keep a compact laboratory film. The FIFO above, not this
        // decimation, supplies every following arrival.
        if q + w + EPS >= trace.path.len() as f64 / 64. || when >= CUT - EPS {
            trace.path.push(Knot {
                q: q + w,
                date: when,
                extension: step.after,
                stored: self.surface.stored(),
                heat: self.surface.heat(),
                gain: step.gain,
                clock: out.iter().flat_map(|p| p.clock).map(|x| x * x).sum(),
                report: out.iter().map(|p| p.report.norm2()).sum(),
                spring: out.iter().map(|p| p.spring * p.spring).sum(),
            });
        }
        Ok(())
    }
    fn finish(
        mut self,
        hands: [Hand; 2],
        clock: bool,
        supply: Option<&Supply>,
        rho: f64,
    ) -> Result<Trace> {
        let a = &mut self.trace.ledger;
        a.stored = self.surface.stored();
        a.heat = self.surface.heat();
        let mut injected = if clock { 1. } else { 0. };
        for (i, s) in hands.iter().enumerate() {
            let p = s.pawl;
            let bill = &mut self.trace.bills[i];
            let far = hands[1 - i].sight.other;
            bill.emitted = p.sent;
            bill.absorbed = far.energy + s.sight.echo.energy;
            bill.delivered_area = (1. - rho).sqrt() * far.travel + rho.sqrt() * s.sight.echo.travel;
            if !(0.0..=1e-9).contains(&bill.residual()) {
                return Err("report power or area lost in transit");
            }
            a.kinetic += MASS[i] * s.velocity.powi(2) * 0.5;
            a.contacts += s.dissipated;
            a.kept += p.kept - p.caught;
            a.spring += p.held;
            a.collected +=
                s.sight.other.energy + s.sight.echo.energy + s.sight.returned - p.recycled;
            if let Some(d) = supply {
                let raw = [d.total.0, d.total.1][i];
                if (p.kept + p.sent - p.recycled - raw).abs() > 1e-9 {
                    return Err("missing matched input");
                }
                injected += raw;
            }
        }
        let exchange = self.trace.bills.iter().map(|b| b.exchange).sum::<f64>()
            + self.trace.clock_work
            + self.trace.return_work;
        if (exchange - a.heat - a.stored).abs() > 1e-9 {
            return Err("unassigned slide work");
        }
        a.error = injected - a.total();
        if !a.error.is_finite() || a.error.abs() > 1e-8 {
            return Err("unbalanced physical cut");
        }
        Ok(self.trace)
    }
}

pub(crate) fn transport(
    bench: Bench,
    clock: bool,
    supply: Option<&Supply>,
    law: Option<Slide>,
) -> Result<Pass> {
    let mut guide = Guide::new(law, bench.drift)?;
    let mut hands = [Hand::default(); 2];
    if clock {
        hands[0].velocity = 2.;
    }
    let c = bench.halves();
    let mut index = [0; 2];
    let mut log = [vec![Sight::default()], vec![Sight::default()]];
    let n = bench.n as f64;
    let skip = c.map(|d| (d * n).round() as usize);
    let limit = (CUT * n) as usize;
    for j in 0..limit + skip[0].max(skip[1]) {
        let active = skip.map(|k| j >= k && j < k + limit);
        let mut q = j as f64 / n;
        let stop = (j + 1) as f64 / n;
        while q < stop - EPS {
            let strip = guide.receive(q)?;
            let mut until = stop.min(strip.end);
            let mut current = [0.; 2];
            if let Some(source) = supply {
                for i in 0..2 {
                    if !active[i] {
                        continue;
                    }
                    let shaft = &source.shaft[i];
                    while shaft
                        .get(index[i])
                        .is_some_and(|p| p.stop + c[i] <= q + EPS)
                    {
                        index[i] += 1;
                    }
                    let power = shaft.get(index[i]).ok_or("missing shaft strip")?;
                    current[i] = power.power;
                    let d = hands[i].until(bench.meter, strip.incoming[i]);
                    // Round outward by a few ulps so the threshold is
                    // reached on this piece even after cancellation.
                    until = until.min(power.stop + c[i]).min(q + d.max(0.) + EPS);
                }
            }
            if until <= q {
                return Err("unresolved substep");
            }
            let h = until - q;
            let mut out = [Pulse::default(); 2];
            for i in if bench.reverse { [1, 0] } else { [0, 1] } {
                if !active[i] {
                    continue;
                }
                if clock {
                    out[i].clock = hands[i].tick(i, strip.incoming[i].clock, h);
                }
                if supply.is_some() {
                    (out[i].report, out[i].spring) =
                        hands[i].work(bench.meter, q - c[i], h, current[i], strip.incoming[i])?;
                }
            }
            guide.send(bench, q, h, out, &hands)?;
            q = until;
        }
        for i in 0..2 {
            if active[i] {
                log[i].push(hands[i].sight)
            }
        }
    }
    let trace = guide.finish(hands, clock, supply, bench.meter.reflect)?;
    Ok(Pass {
        log,
        catches: hands.map(|s| s.pawl),
        trace,
    })
}
