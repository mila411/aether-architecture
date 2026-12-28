//! Three mobile bodies. The seat, the striker and the die share one force
//! calculation even when both contacts are loaded.
use crate::{
    motion::{Bench, Guide, Material, Reading, Stress},
    Body, Ledger, Light, Load, Motion, Result,
};

#[derive(Clone, Copy, Debug)]
pub struct Anvil {
    /// Seat, striker, die
    pub mass: [f64; 3],
    pub rear: f64,
    pub front: f64,
    pub preload: f64,
    pub spring: f64,
    pub radiation: f64,
    pub load: Load,
}

impl Default for Anvil {
    fn default() -> Self {
        Self {
            mass: [2., 0.125, 0.5],
            rear: 4096.,
            front: 128.,
            preload: 0.125,
            spring: 1.,
            radiation: 1.,
            load: Load {
                depth: 9. / 2048.,
                drag: 4096.,
            },
        }
    }
}

impl Anvil {
    fn validate(self, h: f64) -> Result<()> {
        let [a, b, c] = self.mass;
        if !(self.load.valid()
            && self.mass.iter().all(|m| m.is_finite() && *m > 0.)
            && [
                self.rear,
                self.front,
                self.preload,
                self.spring,
                self.radiation,
            ]
            .into_iter()
            .all(|x| x >= 0. && x.is_finite())
            && self.rear > 0.
            && self.front > 0.
            && h > 0.)
        {
            return Err("invalid anvil");
        }
        let fastest =
            ((self.rear + self.spring) * (1. / a + 1. / b) + self.front * (1. / b + 1. / c)).sqrt()
                + self.radiation * (1. / a + 1. / b);
        if fastest * h > 0.15 {
            return Err("under-resolved contact");
        }
        Ok(())
    }
    /// Includes the precompressed seat. Its minimum is zero at q=0.
    pub fn potential(self, q: f64) -> f64 {
        let p = self.preload;
        if self.rear * q < p {
            0.5 * (self.rear + self.spring) * q * q
        } else {
            q * (p + 0.5 * self.spring * q) - 0.5 * p * p / self.rear
        }
    }

    pub fn available(self, m: [Body; 3]) -> f64 {
        let drift = m.iter().zip(self.mass).map(|(x, w)| x.v * w).sum::<f64>()
            / self.mass.iter().sum::<f64>();
        let relative = m
            .iter()
            .zip(self.mass)
            .map(|(x, w)| 0.5 * w * (x.v - drift).powi(2))
            .sum::<f64>();
        relative + self.stress(&m).elastic
    }
    pub fn barrier(self) -> f64 {
        0.5 * self.front * self.load.depth.powi(2)
    }
}

impl Material<3> for Anvil {
    fn masses(&self) -> [f64; 3] {
        self.mass
    }
    fn stress(&self, [s, h, d]: &[Body; 3]) -> Stress<3> {
        let q = h.x - s.x;
        let u = h.v - s.v;
        let delta = h.x - d.x;
        let v = h.v - d.v;
        let rear = self.preload - self.rear * q;
        let f = rear.max(0.) - self.preload - self.spring * q - self.radiation * u;
        let load = self.load.force(delta, v);
        let g = self.front * delta.max(0.) + load;
        Stress {
            forces: [-f, f - g, g],
            elastic: self.potential(q) + 0.5 * self.front * delta.max(0.).powi(2),
            loss: self.radiation * u * u,
            work: load * v,
            cuts: [rear, delta, delta - self.load.depth, v],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub t: f64,
    pub bodies: [Body; 3],
    pub rear: f64,
    pub compression: f64,
    pub closing: f64,
    pub power: f64,
    pub energy: f64,
    pub momentum: f64,
    pub ledger: Ledger,
}

impl Snapshot {
    /// A complete stroke can fit between entry at the recess and maximum
    /// compression. Both endpoint powers then vanish. A positive quadrature
    /// plus the two bounding surfaces witnesses the open interval between.
    pub fn began_after(self, p: Self, depth: f64) -> Option<f64> {
        let inside = p.compression <= depth
            && self.compression > depth
            && p.closing > 0.
            && self.closing <= 0.
            && self.ledger.work > p.ledger.work;
        if p.power > 0. || (self.power <= 0. && !inside) {
            return None;
        }
        let part = if p.compression <= depth {
            (depth - p.compression) / (self.compression - p.compression)
        } else if p.closing <= 0. {
            -p.closing / (self.closing - p.closing)
        } else {
            0.
        };
        Some(p.t + part * (self.t - p.t))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    pub peak: f64,
    pub joint_peak: f64,
    pub first_touch: Option<f64>,
    pub first_release: Option<f64>,
    pub first_work: Option<f64>,
    pub contacts: usize,
    pub deliveries: usize,
    pub joint_duration: f64,
}

/// External diagnostics. These do not appear in the state or the material.
#[derive(Default)]
struct Record {
    report: Report,
    last: Option<Snapshot>,
}

impl Record {
    fn read<const B: usize, const L: usize>(&mut self, solid: Anvil, r: Reading<B, L>) -> Snapshot {
        let [s, h, d] = std::array::from_fn(|i| r.motion.bodies[i]);
        let x = Snapshot {
            t: r.t,
            bodies: [s, h, d],
            rear: solid.preload - solid.rear * (h.x - s.x),
            compression: h.x - d.x,
            closing: h.v - d.v,
            power: r.power,
            energy: r.energy,
            momentum: r.momentum,
            ledger: r.ledger,
        };
        let a = &mut self.report;
        a.peak = a.peak.max(x.compression);
        if x.rear > 0. {
            a.joint_peak = a.joint_peak.max(x.compression);
        }
        if let Some(p) = self.last {
            // The integration splits at a change of contact. Count positive
            // intervals from their interiors, never by polling for equality.
            let mid = 0.5 * (x.compression + p.compression);
            if mid > 0. && x.rear + p.rear > 0. {
                a.joint_duration += x.t - p.t;
            }
            if x.compression > 0. && p.compression <= 0. {
                a.contacts += 1;
                let part = -p.compression / (x.compression - p.compression);
                a.first_touch.get_or_insert(p.t + part * (x.t - p.t));
            }
            if x.compression <= 0. && p.compression > 0. {
                let part = p.compression / (p.compression - x.compression);
                a.first_release.get_or_insert(p.t + part * (x.t - p.t));
            }
            if let Some(t) = x.began_after(p, solid.load.depth) {
                a.deliveries += 1;
                a.first_work.get_or_insert(t);
            }
        } else {
            if x.compression > 0. {
                a.contacts = 1;
                a.first_touch = Some(0.);
            }
            if x.power > 0. {
                a.deliveries = 1;
                a.first_work = Some(0.);
            }
        }
        self.last = Some(x);
        x
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub report: Report,
    pub end: Snapshot,
}

impl Anvil {
    pub fn press(
        self,
        bodies: [Body; 3],
        duration: f64,
        step: f64,
        mut observe: impl FnMut(Snapshot),
    ) -> Result<Cut> {
        self.validate(step)?;
        let bench = Bench {
            solid: self,
            c: 4.,
            guides: [],
        };
        let mut log = Record::default();
        bench.follow(Motion { bodies, light: [] }, duration, step, |r| {
            observe(log.read(self, r));
            false
        })?;
        Ok(Cut {
            report: log.report,
            end: log.last.ok_or("empty cut")?,
        })
    }
}

/// An axial mode between the moving fourth body and the striker.
#[derive(Clone, Copy, Debug)]
pub struct Circuit {
    pub solid: Anvil,
    pub end_mass: f64,
    pub c: f64,
    pub force: f64,
}

impl Material<4> for Circuit {
    fn masses(&self) -> [f64; 4] {
        let [s, h, d] = self.solid.mass;
        [s, h, d, self.end_mass]
    }
    fn stress(&self, [s, h, d, _]: &[Body; 4]) -> Stress<4> {
        let v = self.solid.stress(&[*s, *h, *d]);
        let [a, b, c] = v.forces;
        Stress {
            forces: [a, b, c, 0.],
            elastic: v.elastic,
            loss: v.loss,
            work: v.work,
            cuts: v.cuts,
        }
    }
}

pub type Section = Motion<4, 1>;

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub state: Section,
    pub energy: f64,
    pub thrust: f64,
    pub speed: f64,
    pub contact: Snapshot,
}

#[derive(Clone, Debug)]
pub struct Journey {
    pub end: Flight,
    pub report: Report,
    pub turns: Vec<Flight>,
    pub returns: Vec<Flight>,
    pub releases: Vec<Flight>,
}

/// Sufficient conditions for no further contact after a flying section.
/// These bounds are diagnostics only. See CONTACT.md for the momentum test.
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub speed: f64,
    pub required: f64,
    pub gap: f64,
    pub extension: f64,
    pub excluded: bool,
}

impl Circuit {
    /// Evaluate only for this circuit's own output, with no new input.
    pub fn reach(self, x: Flight) -> Result<Reach> {
        let [m, b, d] = self.solid.mass;
        let [s, h, die, _] = x.state.bodies;
        let a = x.contact;
        let total = m + b + d;
        let speed = (total * die.v - a.momentum) / self.end_mass;
        let required = 0.5 * (total * die.v * die.v + self.end_mass * speed * speed);
        let gap = die.x - (m * s.x + b * h.x) / (m + b);
        let extension = m / (m + b) * (2. * a.energy / self.solid.spring).sqrt();
        if ![speed, required, gap, extension]
            .iter()
            .all(|x| x.is_finite())
        {
            return Err("no finite reach bound");
        }
        let excluded =
            die.v >= 0. && speed >= 0. && speed <= self.c && required > a.energy && gap > extension;
        Ok(Reach {
            speed,
            required,
            gap,
            extension,
            excluded,
        })
    }
}

impl Circuit {
    /// A single emission recoil is still part of the preparation.
    pub fn launch(self, span: f64, e: f64) -> Result<(Section, f64)> {
        if !(span > 0. && e > 0. && span.is_finite() && e.is_finite() && self.c > 0.) {
            return Err("invalid preparation");
        }
        let v = e / (self.c * self.solid.mass[1]);
        if !v.is_finite() || !self.c.is_finite() || v <= 0. || v >= self.c {
            return Err("emission too strong");
        }
        let start = Motion {
            bodies: [
                Body::default(),
                Body { x: 0., v },
                Body { x: 1. / 16., v: 0. },
                Body { x: -span, v: 0. },
            ],
            light: [Light {
                x: 0.,
                p: -e / self.c,
            }],
        };
        Ok((start, e + 0.5 * self.solid.mass[1] * v * v))
    }

    /// With the far port open the ray leaves with its energy and momentum.
    pub fn travel(
        self,
        start: Section,
        closed: bool,
        duration: f64,
        step: f64,
        mut see: impl FnMut(Flight),
    ) -> Result<Journey> {
        self.solid.validate(step)?;
        let bench = Bench {
            solid: self,
            c: self.c,
            guides: [Guide {
                left: closed.then_some(3),
                right: Some(1),
                force: self.force,
            }],
        };
        let mut log = Record::default();
        let mut last: Option<Flight> = None;
        let mut turns = Vec::new();
        let mut returns = Vec::new();
        let mut releases = Vec::new();
        let mut coarse = false;
        bench.follow(start, duration, step, |r| {
            let ray = r.rays[0];
            if self.c * self.force * step > 0.12 * ray.energy && (closed || ray.thrust > 0.) {
                coarse = true;
            }
            let frame = Flight {
                state: r.motion,
                energy: ray.energy,
                thrust: ray.thrust,
                speed: ray.speed,
                contact: log.read(self.solid, r),
            };
            if let Some(prev) = last {
                if frame.thrust < 0. && prev.thrust >= 0. {
                    turns.push(if prev.state.light[0].x == prev.state.bodies[3].x {
                        prev
                    } else {
                        frame
                    });
                }
                if frame.thrust > 0. && prev.thrust <= 0. {
                    returns.push(if prev.state.light[0].x == prev.state.bodies[1].x {
                        prev
                    } else {
                        frame
                    });
                }
                if frame.thrust <= 0. && prev.thrust > 0. {
                    releases.push(frame);
                }
            }
            see(frame);
            last = Some(frame);
            coarse
        })?;
        if coarse {
            return Err("under-resolved travelling light");
        }
        Ok(Journey {
            end: last.ok_or("empty journey")?,
            report: log.report,
            turns,
            returns,
            releases,
        })
    }
}
