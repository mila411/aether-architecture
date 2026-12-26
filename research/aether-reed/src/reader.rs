//! Two readings at one hand. A displacement crossing may be real
//! even if a paid return is too dim to drive a second shaft.
use crate::{
    contact::{Payment, Sight, IMPULSE, MASS},
    Pair, Run,
};
use aether_shuttle::{clock::Dials, pairing::Card, thermal::Sample};

/// One physical scale for the clock contact and mass. `area` sums
/// transverse travel weighted by the corresponding splitter amplitude.
/// `dose` sums the absorbed power integrals in the two report beams.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Notch {
    pub guide: f64,
    pub mass: f64,
    pub area: f64,
    pub dose: f64,
}

/// The order here is the order of arrival at one hand. No simultaneous
/// sample from another hand enters this record.
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub other_first: bool,
    pub samples: Vec<Notch>,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// Right minus left in order of passage, before correcting for gain.
    pub apparent: f64,
    /// Right minus left in incident labels q.
    pub incident: f64,
    pub min_gain: f64,
    pub max_gain: f64,
}

impl Reading {
    /// The unextended half flights differ by U in this particular
    /// specimen family. The caller has to supply that difference.
    pub fn lag(self, asymmetry: f64) -> Option<f64> {
        (asymmetry.abs() < 1.).then_some(self.incident + asymmetry)
    }
}

pub(crate) fn elapsed(a: Pair, b: Pair, side: usize) -> Option<f64> {
    let mass = *MASS.get(side)?;
    let u = IMPULSE[side] + a.0 - a.1;
    let dx = b.1 - a.1;
    let dy = b.0 - a.0;
    let change = (dy - dx) / u;
    if !(u > 1e-10 && dx > 0. && dy > 0. && change > -1. && a.0 >= 0. && a.1 >= 0.) {
        return None;
    }
    let factor = if change.abs() < 1e-10 {
        1. - change / 2.
    } else {
        change.ln_1p() / change
    };
    let time = mass * dx / u * factor;
    (time > 0. && time.is_finite()).then_some(time)
}

impl Strip {
    /// Derive elapsed time from the local mass. The logarithmic mean
    /// integrates a linear segment without subtracting nearby logarithms.
    /// Cover every interval with actual received light.
    pub fn read(&self, side: usize) -> Option<Reading> {
        if self.samples.len() < 2 {
            return None;
        }
        let mut r = Reading {
            apparent: 0.,
            incident: 0.,
            min_gain: f64::INFINITY,
            max_gain: 0.,
        };
        for p in self.samples.windows(2) {
            let [a, b] = [p[0], p[1]];
            let time = elapsed(Pair(a.guide, a.mass), Pair(b.guide, b.mass), side)?;
            let da = b.area - a.area;
            let de = b.dose - a.dose;
            if !(da > 1e-14 && de > 1e-14 && a.area >= 0. && a.dose >= 0.) {
                return None;
            }
            let gain = de / da;
            r.apparent += time;
            r.incident += time * gain;
            r.min_gain = r.min_gain.min(gain);
            r.max_gain = r.max_gain.max(gain);
        }
        // On the left the other beam is the right stroke, and conversely.
        if self.other_first == (side == 0) {
            r.incident = -r.incident;
            r.apparent = -r.apparent;
        }
        (r.apparent.is_finite() && r.incident.is_finite() && r.min_gain > 0.).then_some(r)
    }
    pub fn thin(&self) -> Self {
        let mut v: Vec<_> = self.samples.iter().step_by(2).copied().collect();
        if !v.is_empty() && self.samples.len() % 2 == 0 {
            v.push(*self.samples.last().unwrap());
        }
        Self {
            other_first: self.other_first,
            samples: v,
        }
    }
}

fn lerp(x: f64, y: f64, f: f64) -> f64 {
    x + (y - x) * f
}
fn between(a: Sight, b: Sight, f: f64) -> Sight {
    let l = |x, y| lerp(x, y, f);
    let pay = |a: Payment, b: Payment| Payment {
        travel: l(a.travel, b.travel),
        energy: l(a.energy, b.energy),
    };
    let x = a.dials;
    let y = b.dials;
    Sight {
        dials: Dials {
            here: l(x.here, y.here),
            once: l(x.once, y.once),
            twice: l(x.twice, y.twice),
            thrice: l(x.thrice, y.thrice),
        },
        mass: l(a.mass, b.mass),
        other: pay(a.other, b.other),
        echo: pay(a.echo, b.echo),
        returned: l(a.returned, b.returned),
        kept: l(a.kept, b.kept),
    }
}

// The following methods are cameras in the simulator. They record
// positions at a local event, or at a pitch of a moving body.
impl Run {
    pub fn at(&self, side: usize, time: f64) -> Option<Sight> {
        let log = self.log.get(side)?;
        let pos = time * self.bench.n as f64;
        if !(0.0..=(log.len() - 1) as f64).contains(&pos) {
            return None;
        }
        let i = (pos as usize).min(log.len() - 2);
        Some(between(log[i], log[i + 1], pos - i as f64))
    }
    pub(crate) fn positions(
        &self,
        side: usize,
        lo: Sight,
        hi: Sight,
        marks: usize,
    ) -> Option<Vec<Sight>> {
        if !(4..=8192).contains(&marks) || hi.dials.here <= lo.dials.here + 1e-12 {
            return None;
        }
        let log = self.log.get(side)?;
        let mut row = vec![lo];
        let m = marks as f64;
        let mut k = (lo.dials.here * m).floor() as usize + 1;
        let mut j = 1;
        loop {
            let y = k as f64 / m;
            if y >= hi.dials.here - 1e-12 {
                break;
            }
            if y > lo.dials.here + 1e-12 {
                while log.get(j)?.dials.here < y {
                    j += 1
                }
                let (a, b) = (log[j - 1], log[j]);
                row.push(between(
                    a,
                    b,
                    (y - a.dials.here) / (b.dials.here - a.dials.here),
                ));
            }
            k += 1;
        }
        row.push(hi);
        Some(row)
    }
    /// Shuttle's original one-receipt exposure, now closed by the
    /// selected physical trigger. No second replay of a quiet clock.
    pub fn card(&self, side: usize, marks: usize) -> Option<Card> {
        let p = self.catches.get(side)?;
        let own = self.at(side, p.own?)?.dials.here;
        let end = self.at(side, p.closed?)?;
        if own >= end.dials.here {
            return None;
        }
        let motion = self
            .positions(side, Sight::default(), end, marks)?
            .iter()
            .map(|s| Pair(s.dials.here, s.mass))
            .collect();
        Some(Card {
            motion,
            own,
            receipt: end.dials,
        })
    }
    /// Watch from the first to the second of the two paid travel marks.
    /// A missing mark is distinct from a zero interval.
    pub fn strip(&self, side: usize, marks: usize) -> Option<Strip> {
        let p = self.catches.get(side)?;
        let other = self.at(side, p.remote?)?;
        let echo = self.at(side, p.echo?)?;
        let other_first = other.dials.here < echo.dials.here;
        let (lo, hi) = if other_first {
            (other, echo)
        } else {
            (echo, other)
        };
        let rho = self.bench.meter.reflect;
        let samples = self
            .positions(side, lo, hi, marks)?
            .iter()
            .map(|s| Notch {
                guide: s.dials.here,
                mass: s.mass,
                area: s.other.travel * (1. - rho).sqrt() + s.echo.travel * rho.sqrt(),
                dose: s.other.energy + s.echo.energy,
            })
            .collect();
        Some(Strip {
            samples,
            other_first,
        })
    }

    /// Keep the divider's native outlet separate from any returned
    /// work. This is the thermal camera used in Shuttle.
    pub fn heat(&self, marks: usize, capture: f64) -> Option<Vec<Sample>> {
        if !(64..=8192).contains(&marks) || marks % 16 != 0 || !(0.0..=1.).contains(&capture) {
            return None;
        }
        let count = marks * (if self.bench.extra { 13 } else { 7 }) / 16;
        let mut out = Vec::with_capacity(count);
        let mut arc = 0.;
        for pair in self.left.windows(2) {
            let turn = (pair[1].angle - pair[0].angle).abs();
            while turn > 0. && out.len() < count {
                let next = (out.len() + 1) as f64 / marks as f64;
                if next > arc + turn {
                    break;
                }
                let f = ((next - arc) / turn).clamp(0., 1.);
                let (x, y) = (pair[0].values(), pair[1].values());
                let mut sample = Sample::new(std::array::from_fn(|i| lerp(x[i], y[i], f)));
                sample.heat *= capture;
                out.push(sample);
            }
            if out.len() == count {
                return Some(out);
            }
            arc += turn;
        }
        None
    }
}

impl Run {
    /// Expose ten optical and contact readings at fixed guide pitches, ending
    /// on the fourth pitch. The index of a row is a position mark.
    pub fn window(&self, side: usize, marks: usize) -> Option<Vec<[f64; 10]>> {
        let log = self.log.get(side)?;
        let last = log.partition_point(|s| s.dials.here < 4.);
        let a = *log.get(last.checked_sub(1)?)?;
        let b = *log.get(last)?;
        let end = between(a, b, (4. - a.dials.here) / (b.dials.here - a.dials.here));
        let row = self.positions(side, Sight::default(), end, marks)?;
        Some(
            row.into_iter()
                .map(|s| {
                    let [here, one, two, three] = s.dials.values();
                    [
                        here,
                        s.mass,
                        one,
                        two,
                        three,
                        s.other.travel,
                        s.other.energy,
                        s.echo.travel,
                        s.echo.energy,
                        s.returned,
                    ]
                })
                .collect(),
        )
    }
}
