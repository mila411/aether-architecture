//! Read two local marks on each of several independent lines. The reader
//! cannot inspect a simulation, a clock, an initial position or a band index.
use crate::lamp::{Sample, Source};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub positive: bool,
    /// Local angle in steps of 1/64 radian.
    pub angle: i16,
}
impl Mark {
    /// Gain ten at the native tap spacing. At a finer pitch either keep the
    /// original tap span or change this gain explicitly.
    pub fn from_crossing(s: Sample, gain: f64) -> Self {
        let sign = s.q.signum();
        let angle = (-gain * sign * s.difference).atan2(sign * s.rate);
        Self {
            positive: s.q > 0.,
            angle: (64. * angle).round() as i16,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub id: usize,
    pub lamp: Source,
    pub pitch: f64,
    pub u: f64,
    pub v: f64,
}
/// Fitted on the near interval [7,15]. No launch phase or intercept is
/// needed to take differences. The fit trial reproduces these constants.
pub const LANES: [Lane; 5] = [
    Lane {
        id: 0,
        lamp: Source {
            work: 7.0,
            offset: 1.5,
            delay: 1.0,
        },
        pitch: 0.9249350541499394,
        u: 2.638892441553963,
        v: -0.7004640014833962,
    },
    Lane {
        id: 1,
        lamp: Source {
            work: 7.0,
            offset: 1.5,
            delay: 1.5,
        },
        pitch: 1.2156419056519772,
        u: 2.5417711682383937,
        v: -0.6246617635625131,
    },
    Lane {
        id: 3,
        lamp: Source {
            work: 7.0,
            offset: 2.0,
            delay: 1.0,
        },
        pitch: 1.0355847230455792,
        u: 2.5248611155043426,
        v: -0.6936307175225038,
    },
    Lane {
        id: 9,
        lamp: Source {
            work: 7.5,
            offset: 1.5,
            delay: 1.0,
        },
        pitch: 1.108177426696342,
        u: 3.5560361708635306,
        v: -0.9004068877057776,
    },
    Lane {
        id: 11,
        lamp: Source {
            work: 7.5,
            offset: 1.5,
            delay: 2.0,
        },
        pitch: 1.4120399647665114,
        u: 3.14091572221869,
        v: -0.6891417959980308,
    },
];
impl Lane {
    pub fn within(self, m: Mark) -> f64 {
        let a = m.angle as f64 / 64.;
        a * (self.u + self.v * a)
    }
}

pub type Pair = [Option<Mark>; 2];
pub type Record = [Pair; 5];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub lo: f64,
    pub hi: f64,
}
impl Interval {
    pub fn contains(self, x: f64) -> bool {
        self.lo <= x && x <= self.hi
    }
    pub fn width(self) -> f64 {
        self.hi - self.lo
    }
    fn fold(self) -> Self {
        if self.hi <= 0. {
            Self {
                lo: -self.hi,
                hi: -self.lo,
            }
        } else if self.lo < 0. {
            Self {
                lo: 0.,
                hi: self.hi.max(-self.lo),
            }
        } else {
            self
        }
    }
}
fn union(mut pieces: Vec<Interval>) -> Vec<Interval> {
    pieces.sort_by(|a, b| a.lo.total_cmp(&b.lo));
    let mut result: Vec<Interval> = vec![];
    for p in pieces {
        if let Some(last) = result.last_mut() {
            if p.lo <= last.hi {
                last.hi = last.hi.max(p.hi);
                continue;
            }
        }
        result.push(p);
    }
    result
}

#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    Pending,
    /// No consistent separation when empty. More than one component is
    /// an ambiguity even if one of the components is very small.
    Distances(Vec<Interval>),
}

#[derive(Clone, Copy, Debug)]
pub struct Ruler {
    pub lanes: usize,
    pub limit: f64,
    pub tolerance: f64,
    pub use_face: bool,
    pub use_angle: bool,
}
impl Default for Ruler {
    fn default() -> Self {
        Self {
            lanes: 5,
            limit: 12.,
            tolerance: 0.2,
            use_face: true,
            use_angle: true,
        }
    }
}
impl Ruler {
    pub fn read(self, data: &Record) -> Reading {
        self.calibrated(data, &LANES)
    }
    /// Also used to test the same readout after re-fitting weaker drives.
    pub fn calibrated(self, data: &Record, fit: &[Lane; 5]) -> Reading {
        assert!((1..=LANES.len()).contains(&self.lanes));
        assert!(self.limit > 0. && self.limit <= 128. && (0.0..=1.).contains(&self.tolerance));
        let mut pieces = vec![Interval {
            lo: -self.limit,
            hi: self.limit,
        }];
        for (lane, pair) in fit.iter().zip(data).take(self.lanes) {
            assert!(
                (0.05..=10.).contains(&lane.pitch) && lane.u.abs() < 100. && lane.v.abs() < 100.
            );
            let [Some(a), Some(b)] = *pair else {
                return Reading::Pending;
            };
            // Each unknown location within its band spans a full pitch.
            // Without the angle, either parity covers the entire range.
            if !self.use_angle {
                continue;
            }
            let delta = lane.within(b) - lane.within(a);
            let mut next = vec![];
            for p in pieces {
                let first = ((p.lo - delta - self.tolerance) / lane.pitch).floor() as i32;
                let last = ((p.hi - delta + self.tolerance) / lane.pitch).ceil() as i32;
                for m in first..=last {
                    if self.use_face && (m % 2 == 0) != (a.positive == b.positive) {
                        continue;
                    }
                    let centre = delta + f64::from(m) * lane.pitch;
                    let lo = p.lo.max(centre - self.tolerance);
                    let hi = p.hi.min(centre + self.tolerance);
                    if lo <= hi {
                        next.push(Interval { lo, hi });
                    }
                }
            }
            pieces = union(next);
        }
        Reading::Distances(union(pieces.into_iter().map(Interval::fold).collect()))
    }
}
