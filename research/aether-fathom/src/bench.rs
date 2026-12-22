//! Test bench. Position and elapsed steps belong here. Only a pair of
//! local marks per lane is handed to the ruler.
use crate::{lamp::*, ruler::*, *};
pub const FIRST: usize = 160;
pub const LAST: usize = 320;
pub const POINTS: usize = LAST - FIRST + 1;
#[derive(Clone, Copy, Default)]
pub struct Contact {
    pub step: usize,
    pub sample: Sample,
    pub work: f64,
}
impl Contact {
    pub fn mark(self, gain: f64) -> Mark {
        Mark::from_crossing(self.sample, gain)
    }
}

#[derive(Clone, Copy)]
pub struct Setup {
    pub law: Law,
    /// Express the size of the fixed line and the deadline in physical units.
    pub half: f64,
    pub until: f64,
    pub power: f64,
    pub gain: f64,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            law: Law::new(0.1),
            half: 224.,
            until: 210.,
            power: 1.,
            gain: 10.,
        }
    }
}
impl Setup {
    pub fn steps(self) -> usize {
        (self.until / self.law.dt).round() as usize
    }
    pub fn start(self, lane: Lane) -> (Line, usize, f64) {
        let src = Source {
            work: lane.lamp.work * self.power,
            ..lane.lamp
        };
        src.start(self.law, (self.half / self.law.h).round() as usize)
    }
    pub fn index(self, a: &Line, tenths: usize) -> usize {
        let i = (tenths as f64 / (self.law.h * 10.)).round();
        assert!((i * self.law.h * 10. - tenths as f64).abs() < 1e-9);
        a.origin() + i as usize
    }
}
pub struct Scan {
    pub events: Vec<Vec<Contact>>,
    pub initial: f64,
    pub final_energy: f64,
    pub heat: f64,
}
/// Observe all the requested points on a single line. At the optional
/// loaded site remove a fraction of kinetic energy on its first crossing.
pub fn scan(setup: Setup, lane: Lane, sites: &[usize], load: Option<(usize, f64)>) -> Scan {
    let (mut a, start, mut heat) = setup.start(lane);
    let points: Vec<_> = sites.iter().map(|&x| setup.index(&a, x)).collect();
    let mut events = vec![vec![]; points.len()];
    let mut prior: Vec<_> = points.iter().map(|&i| Sample::at(&a, i)).collect();
    assert!(prior.iter().all(|s| s.q.abs() < PI));
    if let Some((j, r)) = load {
        assert!(sites.contains(&j) && (0.0..=1.0).contains(&r))
    }
    let initial = 2. * lane.lamp.work * setup.power;
    for t in start + 1..=setup.steps() {
        heat += a.step();
        for (j, &i) in points.iter().enumerate() {
            let s = Sample::at(&a, i);
            if s.entered(prior[j]) {
                let sample = s.threshold(prior[j]);
                let mut work = 0.;
                if let Some((tap, fraction)) = load {
                    if sites[j] == tap && events[j].is_empty() {
                        work = a.set_rate(i, s.rate * (1. - fraction).sqrt());
                    }
                }
                events[j].push(Contact {
                    step: t,
                    sample,
                    work,
                });
            }
            prior[j] = s;
        }
    }
    Scan {
        events,
        initial,
        final_energy: a.energy(),
        heat,
    }
}
pub fn marks(scans: &[Scan; 5], j: usize, k: usize, n: usize, gain: f64) -> Record {
    std::array::from_fn(|i| [j, k].map(|pos| scans[i].events[pos].get(n).map(|s| s.mark(gain))))
}
