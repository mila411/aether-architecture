//! A ray in each oriented guide can enter only its own surface.
//! Both surfaces can move while either ray is still turning.
use crate::{
    motion::{Bench, Guide, Material, Stress},
    Body, Ledger, Light, Load, Motion, Result,
};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug)]
pub enum Mirror {
    Point,
    Faces {
        spring: f64,
        viscosity: f64,
        load: Load,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Reader {
    pub mass: f64,
    pub c: f64,
    pub force: f64,
    pub drift: f64,
    pub mirror: Mirror,
}

impl Reader {
    /// Reference scale only. A mobile face takes its own time.
    pub fn period(self, e: f64) -> f64 {
        PI * e / (self.force * self.c)
    }

    pub fn bind(mut self, omega: f64, zeta: f64, load: Load) -> Result<Self> {
        if !(omega >= 0. && zeta >= 0. && omega.is_finite() && zeta.is_finite()) {
            return Err("invalid mode");
        }
        self.mirror = Mirror::Faces {
            spring: self.mass * omega * omega / 4.,
            viscosity: zeta * self.mass * omega / 2.,
            load,
        };
        Ok(self)
    }
}

struct Point(f64);

impl Material<1> for Point {
    fn masses(&self) -> [f64; 1] {
        [self.0]
    }
    fn stress(&self, _: &[Body; 1]) -> Stress<1> {
        Stress::free()
    }
}

struct Faces {
    mass: f64,
    k: f64,
    eta: f64,
    load: Load,
}

impl Material<2> for Faces {
    fn masses(&self) -> [f64; 2] {
        [0.5 * self.mass; 2]
    }
    fn stress(&self, [l, r]: &[Body; 2]) -> Stress<2> {
        let q = l.x - r.x;
        let v = l.v - r.v;
        let load = self.load.force(q, v);
        let f = self.k * q + self.eta * v + load;
        Stress {
            forces: [-f, f],
            elastic: 0.5 * self.k * q * q,
            loss: self.eta * v * v,
            work: load * v,
            cuts: if self.load.drag > 0. {
                [q - self.load.depth, v, 0., 0.]
            } else {
                [0.; 4]
            },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum From {
    Left,
    Right,
}

impl From {
    fn sign(self) -> f64 {
        if self == Self::Left {
            1.
        } else {
            -1.
        }
    }
    fn face(self, n: usize) -> usize {
        if self == Self::Left {
            0
        } else {
            n - 1
        }
    }
}

/// Distance from a surface at preparation. No scheduled arrival.
#[derive(Clone, Copy, Debug)]
pub struct Front {
    pub from: From,
    pub energy: f64,
    pub gap: f64,
}

/// A positive lead puts the right pulse on the surface first.
pub fn opposed(e: f64, lead: f64) -> [Front; 2] {
    [
        Front {
            from: From::Left,
            energy: e,
            gap: if lead < 0. { 0. } else { lead },
        },
        Front {
            from: From::Right,
            energy: e,
            gap: if lead < 0. { -lead } else { 0. },
        },
    ]
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Passage {
    pub entry: f64,
    pub turn: f64,
    pub exit: f64,
    pub peak: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Sample<const N: usize> {
    pub t: f64,
    pub depth: [f64; N],
    pub rate: [f64; N],
    pub speed: [f64; N],
    pub thrust: [f64; N],
    pub inward: [f64; N],
    pub center: f64,
    pub compression: f64,
    pub closing: f64,
    pub drift: f64,
    pub power: f64,
    pub ledger: Ledger,
}

#[derive(Clone, Copy, Debug)]
pub struct Exposure<const N: usize> {
    /// In guide order. These are the only measurements available at the ports.
    pub outgoing: [f64; N],
    /// Laboratory diagnostics below this line.
    pub passage: [Passage; N],
    pub last_entry: Sample<N>,
    pub release: Sample<N>,
    pub end: Sample<N>,
    pub peak: f64,
    pub vibration: f64,
    pub stored: f64,
    pub surfaces: [Body; 2],
}

impl Reader {
    pub fn expose<const N: usize>(
        self,
        input: [Front; N],
        step: f64,
        watch: impl FnMut(Sample<N>),
    ) -> Result<Exposure<N>> {
        self.follow(input, step, None, watch)
    }
    /// A prepared internal motion can be the same in two worlds with
    /// opposite arrival order. Each face carries half the total mass.
    pub fn ringing<const N: usize>(
        self,
        half_speed: f64,
        input: [Front; N],
        step: f64,
    ) -> Result<Exposure<N>> {
        if !matches!(self.mirror, Mirror::Faces { .. }) {
            return Err("one body has no internal mode");
        }
        let surfaces = [half_speed, -half_speed].map(|v| Body {
            x: 0.,
            v: self.drift + v,
        });
        self.start(surfaces, input, step, None, |_| {})
    }

    /// With a fixed laboratory horizon, keep the unloaded guide open
    /// after release. No force inspects the horizon.
    pub fn follow<const N: usize>(
        self,
        input: [Front; N],
        step: f64,
        horizon: Option<f64>,
        watch: impl FnMut(Sample<N>),
    ) -> Result<Exposure<N>> {
        self.start(
            [Body {
                x: 0.,
                v: self.drift,
            }; 2],
            input,
            step,
            horizon,
            watch,
        )
    }

    /// Prepare free fronts relative to the original origin. Reuse both
    /// positions and velocities of the faces, even if they are still ringing.
    pub(crate) fn start<const N: usize>(
        self,
        surfaces: [Body; 2],
        input: [Front; N],
        step: f64,
        horizon: Option<f64>,
        watch: impl FnMut(Sample<N>),
    ) -> Result<Exposure<N>> {
        for front in input {
            if front.from.sign() * surfaces[front.from.face(2)].x + front.gap < 0. {
                return Err("front starts inside the material");
            }
        }
        if !(1..=2).contains(&N)
            || !input
                .iter()
                .all(|i| i.energy > 0. && i.energy.is_finite() && i.gap >= 0. && i.gap.is_finite())
            || !self.drift.is_finite()
            || self.drift.abs() >= self.c
        {
            return Err("need one or two incident modes in the guide");
        }
        match self.mirror {
            Mirror::Point => {
                self.measure([surfaces[0]], input, step, horizon, watch, Point(self.mass))
            }
            Mirror::Faces {
                spring: k,
                viscosity: eta,
                load,
            } => {
                if !(k >= 0. && k.is_finite() && eta >= 0. && eta.is_finite() && load.valid()) {
                    return Err("invalid bond");
                }
                self.measure(
                    surfaces,
                    input,
                    step,
                    horizon,
                    watch,
                    Faces {
                        mass: self.mass,
                        k,
                        eta,
                        load,
                    },
                )
            }
        }
    }

    pub(crate) fn quiet(
        self,
        bodies: [Body; 2],
        step: f64,
        duration: f64,
    ) -> Result<([Body; 2], Ledger)> {
        let Mirror::Faces {
            spring: k,
            viscosity: eta,
            load,
        } = self.mirror
        else {
            return Err("expected two mobile faces");
        };
        let bench = Bench {
            solid: Faces {
                mass: self.mass,
                k,
                eta,
                load,
            },
            c: self.c,
            guides: [],
        };
        let r = bench.follow(Motion { bodies, light: [] }, duration, step, |_| false)?;
        Ok((r.motion.bodies, r.ledger))
    }

    fn measure<const B: usize, const N: usize>(
        self,
        bodies: [Body; B],
        input: [Front; N],
        step: f64,
        horizon: Option<f64>,
        mut watch: impl FnMut(Sample<N>),
        solid: impl Material<B>,
    ) -> Result<Exposure<N>> {
        let bench = Bench {
            solid,
            c: self.c,
            guides: input.map(|i| Guide {
                left: (i.from == From::Right).then_some(B - 1),
                right: (i.from == From::Left).then_some(0),
                force: self.force,
            }),
        };
        let start = Motion {
            bodies,
            light: input.map(|i| Light {
                x: -i.from.sign() * i.gap,
                p: i.from.sign() * i.energy / self.c,
            }),
        };
        let mut until: f64 = 0.;
        for i in input {
            let time = self.period(i.energy);
            if !time.is_finite() || step > time / 24. {
                return Err("under-resolved light");
            }
            until = until.max(2. * i.gap / (self.c - self.drift.abs()) + 4. * time);
        }
        if let Mirror::Faces {
            spring, viscosity, ..
        } = self.mirror
        {
            if step * ((4. * spring / self.mass).sqrt() + 4. * viscosity / self.mass) > 0.25 {
                return Err("under-resolved bond");
            }
        }
        let mut entered = [false; N];
        let mut turned = [false; N];
        let mut left = [false; N];
        let mut passage = [Passage::default(); N];
        let mut peak: f64 = 0.;
        let mut last_entry = None;
        let mut end = None;
        let mut release = None;
        let stop = bench.follow(start, horizon.unwrap_or(until), step, |r| {
            let b = r.motion.bodies;
            let dx = |i: usize| r.motion.light[i].x - b[input[i].from.face(B)].x;
            let depth = std::array::from_fn(|i| input[i].from.sign() * dx(i));
            let rate = std::array::from_fn(|i| {
                input[i].from.sign() * (r.rays[i].speed - b[input[i].from.face(B)].v)
            });
            let sample = Sample {
                t: r.t,
                depth,
                rate,
                speed: r.rays.map(|u| u.speed),
                thrust: r.rays.map(|u| u.thrust),
                inward: std::array::from_fn(|i| input[i].from.sign() * r.motion.light[i].p),
                center: 0.5 * (b[0].x + b[B - 1].x),
                compression: b[0].x - b[B - 1].x,
                closing: b[0].v - b[B - 1].v,
                drift: b.iter().map(|a| a.v).sum::<f64>() / B as f64,
                power: r.power,
                ledger: r.ledger,
            };
            watch(sample);
            peak = peak.max(sample.compression);
            for i in 0..N {
                if !entered[i] && depth[i] >= 0. {
                    entered[i] = true;
                    passage[i].entry = r.t;
                    last_entry = Some(sample);
                }
                if !turned[i] && sample.inward[i] <= 0. {
                    turned[i] = true;
                    passage[i].turn = r.t;
                }
                if !left[i] && depth[i] <= 0. && turned[i] {
                    left[i] = true;
                    passage[i].exit = r.t;
                }
                passage[i].peak = passage[i].peak.max(depth[i]);
            }
            if left.iter().all(|&x| x) {
                release.get_or_insert(sample);
                end = Some(sample);
                horizon.is_none()
            } else {
                false
            }
        })?;
        let end = end.ok_or("unfinished reflection")?;
        let last_entry = last_entry.ok_or("no arrival")?;
        if passage
            .iter()
            .any(|p| !(p.entry < p.turn && p.turn < p.exit))
        {
            return Err("unresolved reflection");
        }
        let stored = bench.solid.stress(&stop.motion.bodies).elastic;
        let vibration = stored + self.mass * end.closing.powi(2) / 8.;
        Ok(Exposure {
            outgoing: stop.rays.map(|u| u.energy),
            passage,
            last_entry,
            release: release.ok_or("still inside")?,
            end,
            peak,
            vibration,
            stored,
            surfaces: [stop.motion.bodies[0], stop.motion.bodies[B - 1]],
        })
    }
}

/// Compare oriented energies to the nearest detector bin. No access to
/// contact history, travel time, internal motion or packet labels.
pub fn brighter([left, right]: [f64; 2], bin: f64) -> Result<&'static str> {
    if !(bin.is_finite()
        && bin > 0.
        && [left, right]
            .iter()
            .all(|&e| e > 0. && (e / bin) < (1u64 << 52) as f64))
    {
        return Err("invalid detector");
    }
    let d = (left / bin).round() - (right / bin).round();
    Ok(if d > 0. {
        "L"
    } else if d < 0. {
        "R"
    } else {
        "tie"
    })
}
