//! Preparation and independent spatial targets. None of these quantities
//! enter the local reading. All positions are measured in bond indices.
use crate::{field::*, readout::*, witness::*};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub rate: f64,
    pub bias: f64,
    pub radius: f64,
}
impl Pulse {
    /// A compact bump of angular rate with an optional odd twist.
    pub fn at(self, j: f64) -> Motion {
        let y = j / self.radius;
        if y.abs() >= 1. {
            return Motion::default();
        }
        let f = (PI / 2. * y).cos().powi(2);
        Motion {
            q: -self.bias * y * f,
            p: self.rate * f,
        }
    }
    pub fn put(self, a: &mut Line, centre: f64) {
        assert!(
            self.radius > 0.
                && centre >= self.radius
                && centre + self.radius <= (a.sites.len() - 1) as f64
        );
        for (j, v) in a.sites.iter_mut().enumerate() {
            *v = self.at(j as f64 - centre)
        }
    }
}

/// Lab configuration. Density in sites per material length is sqrt(C).
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub root: f64,
    pub half: usize,
    pub dt: f64,
    pub steps: usize,
    pub offset: f64,
    pub rule: Pulse,
    pub eye: Pulse,
    pub rho: f64,
    pub angle: f64,
    pub split: f64,
    pub skew: f64,
    pub drag: f64,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            root: 8.,
            half: 352,
            dt: 1. / 32.,
            steps: 1024,
            offset: 0.,
            rule: Pulse {
                rate: 3.,
                bias: 0.,
                radius: 32.,
            },
            eye: Pulse {
                rate: 3.,
                bias: 4.,
                radius: 32.,
            },
            rho: 0.,
            angle: 0.125,
            split: 0.,
            skew: 0.,
            drag: 0.,
        }
    }
}
impl Setup {
    pub fn world(self) -> World {
        let mut a = Pair::new(self.half, self.root * self.root, self.dt, self.rho);
        let centre = self.half as f64 + self.offset;
        self.rule.put(&mut a.rule, centre);
        self.eye.put(&mut a.eye, centre);
        assert!(a.rule.peak() < PI && a.eye.peak() < PI);
        if self.skew != 0. {
            for (j, m) in a.eye.sites.iter_mut().enumerate() {
                m.p *= 1. + self.skew * (PI * (j as f64 - centre) / self.eye.radius).sin();
            }
        }
        let mut world = World::new(a, self.angle, self.split);
        if let Some(r) = &mut world.record {
            r.drag = self.drag
        }
        world
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Islands {
    pub count: usize,
    pub left: f64,
    pub right: f64,
    pub peak: f64,
    pub at: usize,
    pub tied: bool,
}
/// A single connected excursion beyond one ridge, with linearly
/// interpolated edges. Multiple islands have no common centre here.
pub fn islands(a: &Line) -> Islands {
    let mut z = Islands::default();
    let mut prior = 0.;
    for (j, m) in a.sites.iter().enumerate() {
        let q = m.q.abs();
        if q >= PI && prior < PI {
            z.count += 1;
            z.left = j as f64 - (q - PI) / (q - prior)
        }
        if q < PI && prior >= PI {
            z.right = j as f64 - (PI - q) / (prior - q)
        }
        if q > z.peak {
            z.peak = q;
            z.at = j;
            z.tied = false
        } else if q == z.peak {
            z.tied = true
        }
        prior = q;
    }
    z
}
impl Islands {
    pub fn centre(self) -> f64 {
        0.5 * (self.left + self.right)
    }
    pub fn shape(self, eye: usize, root: f64) -> Option<Shape> {
        (self.count == 1 && self.peak < 3. * PI).then(|| Shape {
            distance: (eye as f64 - self.centre()).abs() / root,
            width: (self.right - self.left) / root,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Visit {
    pub t: usize,
    pub j: usize,
    pub rule: Islands,
    pub eye: Islands,
    pub physical: Option<Shape>,
    pub sample: [f64; 3],
    pub contact: Contact,
    pub blanks: usize,
    pub longest: usize,
    pub energy: f64,
    pub carried: f64,
}
impl Visit {
    pub fn read(self) -> Reading {
        self.contact
            .input
            .now
            .map_or(Reading::Unresolved, Mark::read)
    }
}
#[derive(Default)]
pub struct Survey {
    pub visits: Vec<Visit>,
    pub rule_births: usize,
    pub eye_births: usize,
    pub blanks: usize,
    pub start: f64,
    pub end: f64,
    pub stored: f64,
    pub heat: f64,
    pub paid: f64,
    pub drift: f64,
}
pub fn survey(setup: Setup) -> Survey {
    follow(setup.world(), setup.steps)
}

pub fn follow(mut world: World, steps: usize) -> Survey {
    let mut s = Survey {
        start: world.energy(),
        ..Survey::default()
    };
    let mut previous = vec![];
    let (mut a_live, mut b_live) = (false, false);
    let (mut n, mut run, mut longest) = (0, 0, 0);
    let root = world.pair.rule.bond().sqrt();
    for t in 1..=steps {
        let quiet =
            !a_live && !b_live && (s.rule_births + s.eye_births > 0) && world.pair.margin() > 0.;
        if quiet {
            if run == 0 {
                n += 1;
                s.blanks += 1
            }
            run += 1;
            longest = longest.max(run)
        } else {
            run = 0
        }
        let events = world.advance(&mut previous);
        let (a, b) = (world.pair.rule.peak() >= PI, world.pair.eye.peak() >= PI);
        s.rule_births += usize::from(!a_live && a);
        s.eye_births += usize::from(!b_live && b);
        (a_live, b_live) = (a, b);
        for (j, contact) in events {
            let rule = islands(&world.pair.rule);
            let eye = islands(&world.pair.eye);
            let physical = if eye.count == 1 && !eye.tied && eye.at == j && eye.peak < 3. * PI {
                rule.shape(j, root)
            } else {
                None
            };
            let energy = world.energy();
            s.drift = s.drift.max((energy + world.heat() - s.start).abs());
            s.paid += contact.paid;
            s.visits.push(Visit {
                t,
                j,
                rule,
                eye,
                physical,
                sample: world.pair.rule.sample(j),
                contact,
                blanks: n,
                longest,
                energy,
                carried: world.record.as_ref().map_or(0., Record::energy),
            });
            n = 0;
            longest = 0;
        }
    }
    s.end = world.energy();
    s.stored = world.record.as_ref().map_or(0., Record::energy);
    s.heat = world.heat();
    s.drift = s.drift.max((s.end + s.heat - s.start).abs());
    s
}

/// Six dozen exposures, paired by the loss on the record. No training.
pub fn holdout() -> Vec<Setup> {
    let mut all = vec![];
    for a in [2.925, 3.025, 3.125] {
        for b in [2.725, 2.875, 2.975] {
            for (bias, skew) in [(0., 0.4), (0., 0.65), (0.75, 0.), (1.5, 0.)] {
                for drag in [0., 1.5] {
                    all.push(Setup {
                        skew,
                        drag,
                        rule: Pulse {
                            rate: a,
                            ..Setup::default().rule
                        },
                        eye: Pulse {
                            rate: b,
                            bias,
                            ..Setup::default().eye
                        },
                        ..Setup::default()
                    })
                }
            }
        }
    }
    all
}

impl Setup {
    /// Change the numerical resolution in both directions, preserving the
    /// preparation and horizon in material units. One tap still writes
    /// at one contact. The step must divide the duration.
    pub fn resample(mut self, root: f64, dt: f64) -> Self {
        assert!(root > 0. && root.is_finite() && dt > 0. && dt.is_finite());
        let ratio = root / self.root;
        self.half = (self.half as f64 * ratio).round() as usize;
        self.steps = (self.steps as f64 * self.dt / dt).round() as usize;
        self.rule.radius *= ratio;
        self.eye.radius *= ratio;
        self.offset *= ratio;
        self.root = root;
        self.dt = dt;
        self
    }
    /// The second preparation supplies only the other reader. The ruler
    /// and recording law come from this setup.
    pub fn paired(
        self,
        mut other: Self,
        reflect: bool,
        flip: bool,
        independent: bool,
    ) -> crate::shared::Instrument {
        if reflect {
            other.skew *= -1.;
            other.eye.bias *= -1.;
        }
        let a = self.world();
        let b = other.world();
        assert_eq!(a.pair.rule, b.pair.rule);
        assert_eq!(a.pair.dt, b.pair.dt);
        let mut eye = b.pair.eye;
        if flip {
            for v in &mut eye.sites {
                v.p *= -1.;
                v.q *= -1.;
            }
        }
        crate::shared::Instrument::new(
            a.pair,
            eye,
            a.record.expect("a recording bank"),
            independent,
        )
    }
}
