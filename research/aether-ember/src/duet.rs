//! Optical comparison at two *free* ports. The audit is downstream of
//! emission. It is never called by an emitter, a junction or a service.
use crate::{
    transport::{Contact, Network, Pace, UNIT},
    Emitter, Source,
};

#[derive(Clone, Copy, Debug)]
pub struct Duet {
    pub sources: [Source; 2],
    pub paces: [Pace; 2],
    pub flight: u64,
    pub transmission: f64,
    pub reverse_ties: bool,
}
impl Default for Duet {
    fn default() -> Self {
        let mut sources = [Source::default(); 2];
        sources[1].material.link *= 1.02;
        Self {
            sources,
            paces: [Pace::fixed(UNIT, 0), Pace::fixed(1031, 353)],
            flight: 12 * UNIT,
            transmission: 0.5,
            reverse_ties: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Detection {
    pub at: u64,
    pub field: f64,
}

#[derive(Default)]
pub struct Record {
    pub free: [Vec<Detection>; 2],
    pub source_energy: f64,
    pub stored: f64,
    pub flight: f64,
    pub escaped: f64,
    pub mismatch: f64,
    pub cooled: f64,
    pub exhausted: [Option<u64>; 2],
}

impl Duet {
    /// 'path' is a laboratory intervention at launch. In-flight light
    /// continues to its destination even when the path closes.
    pub fn run(
        self,
        until: u64,
        mut path: impl FnMut(Contact, f64) -> f64,
    ) -> Result<Record, &'static str> {
        let [a, b] = self.sources;
        let mut sources = [Emitter::new(a)?, Emitter::new(b)?];
        let mut net = Network::new(self.paces, self.flight, self.reverse_ties)?;
        let mut rec = Record {
            free: [vec![], vec![]],
            source_energy: sources.iter().map(Emitter::stored).sum(),
            stored: 0.,
            flight: 0.,
            escaped: 0.,
            mismatch: 0.,
            cooled: 0.,
            exhausted: [None; 2],
        };
        while net.next_end() <= until {
            net.contact::<&'static str>(|c| {
                let i = c.site;
                let t = path(c, self.transmission);
                if !(-1.0..=1.).contains(&t) {
                    return Err("invalid path split");
                }
                let o = sources[i].step(c.receipt.light)?;
                if sources[i].fuel() == 0. && rec.exhausted[i].is_none() {
                    rec.exhausted[i] = Some(c.end);
                }
                rec.free[i].push(Detection {
                    at: c.end,
                    field: o.free,
                });
                rec.cooled += o.cooled;
                rec.mismatch += c.receipt.escaped;
                rec.escaped += o.free * o.free + (1. - t * t) * o.exchange * o.exchange;
                Ok(t * o.exchange)
            })?;
        }
        rec.flight = net.stored();
        rec.stored = sources.iter().map(Emitter::stored).sum();
        Ok(rec)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Phase {
    pub cycles: [usize; 2],
    pub power: [f64; 2],
    pub min: f64,
    pub max: f64,
    pub change: f64,
    pub means: [f64; 2],
    pub bracketed: usize,
}

impl Phase {
    pub fn excursion(&self) -> f64 {
        self.max - self.min
    }
    pub fn visible(&self) -> bool {
        // N positive crossings bracket N - 1 complete turns.
        self.cycles.iter().all(|&n| n >= 101)
            && self.power.iter().all(|&w| w > 1e-7)
            && self.bracketed >= 100
    }
}

fn crossings(y: &[Detection]) -> Vec<f64> {
    y.windows(2)
        .filter(|w| w[0].field <= 0. && w[1].field > 0.)
        .map(|w| {
            w[0].at as f64 - (w[1].at - w[0].at) as f64 * w[0].field / (w[1].field - w[0].field)
        })
        .collect()
}

impl Record {
    pub fn error(&self) -> f64 {
        (self.source_energy
            - self.stored
            - self.flight
            - self.cooled
            - self.escaped
            - self.mismatch)
            .abs()
    }
    /// Number of turns of B minus turns of A, sampled at A's crossings.
    /// No wrapping or association of a crossing with the *nearest* peak.
    pub fn phase(&self, start: u64, end: u64) -> Phase {
        assert!(start < end);
        let mut p = Phase::default();
        let [a, b] = self.free.each_ref().map(|v| crossings(v));
        let inside = |t: f64| t > start as f64 && t <= end as f64;
        for (i, v) in [&a, &b].into_iter().enumerate() {
            p.power[i] = self.free[i]
                .iter()
                .filter(|s| s.at > start && s.at <= end)
                .map(|s| s.field * s.field)
                .sum::<f64>()
                * UNIT as f64
                / (end - start) as f64;
            let times = v.iter().copied().filter(|&t| inside(t)).collect::<Vec<_>>();
            p.cycles[i] = times.len();
            if times.len() >= 2 {
                p.means[i] =
                    (times.len() - 1) as f64 * UNIT as f64 / (times[times.len() - 1] - times[0]);
            }
        }
        let mut first = 0.;
        let mut j = 0;
        for (i, &t) in a.iter().enumerate() {
            if !inside(t) {
                continue;
            }
            while j + 1 < b.len() && b[j + 1] < t {
                j += 1;
            }
            if j + 1 >= b.len() || t < b[j] {
                continue;
            }
            let d = j as f64 + (t - b[j]) / (b[j + 1] - b[j]) - i as f64;
            if p.bracketed == 0 {
                p.min = d;
                p.max = d;
                first = d;
            }
            p.min = p.min.min(d);
            p.max = p.max.max(d);
            p.change = d - first;
            p.bracketed += 1;
        }
        p
    }
}
