#![forbid(unsafe_code)]
//! Coil. One initial optical thickness propagates between inertial turns
//! and opposite faces of the same elastic ring. Units and bounds are
//! specified in the experiment book under docs/coil.
mod corner;
pub mod lab;
pub mod math;
mod pipe;
pub mod skin;
pub mod tail;
use corner::Corner;
pub use math::{Sum, Vector};
use pipe::{Arm, Plane, Span};
use skin::{Face, Skin};
use std::f64::consts::PI;

pub type Result<T> = std::result::Result<T, &'static str>;
pub const C: f64 = 8.;
pub const SOURCE_MASS: f64 = 8.;

/// Fixed holds two ideal supports, Material pays for inertia but leaves
/// travel in material coordinates. Free lets the moving ends set the span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geometry {
    Fixed,
    Material,
    Free,
}

/// Uniform, unresolved entrance footprint. The axial input misses an
/// increasing fraction as the local bend slips past its entrance.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub clearance: f64,
    pub edge: f64,
}
impl Opening {
    fn missed(self, x: f64) -> f64 {
        ((x.abs() - self.clearance) / self.edge).clamp(0., 1.)
    }
}

/// Spatial sampling of the one initial field. Paired samples the left
/// half once. The two intensities then have factors 1-bias and 1+bias.
/// No later turn or transport operation knows this choice.
#[derive(Clone, Copy, Debug)]
pub enum Footprint {
    Sampled,
    Paired { bias: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub n: usize,
    pub arms: [f64; 2],
    pub geometry: Geometry,
    pub masses: [f64; 2],
    pub dose: f64,
    pub footprint: Footprint,
    /// Fraction of the outgoing energy that escapes parallel to the ray.
    pub taps: [f64; 2],
    pub opening: Option<Opening>,
    pub drag: f64,
    pub threshold: f64,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            n: 64,
            arms: [10.; 2],
            geometry: Geometry::Free,
            masses: [16.; 2],
            dose: 0.25,
            footprint: Footprint::Sampled,
            taps: [0.; 2],
            opening: None,
            drag: 4.,
            threshold: 0.125,
        }
    }
}
impl Setup {
    pub fn rest_flight(&self) -> f64 {
        1.5 + (self.arms[0] + self.arms[1]) / C
    }
    fn checked(self) -> Result<[usize; 2]> {
        if !(8..=1536).contains(&self.n) || self.n % 8 != 0 {
            return Err("resolution must be 8..1536 in multiples of eight");
        }
        if !(self.dose >= 2_f64.powi(-24)
            && self.dose <= 1.
            && (0.0..=128.).contains(&self.drag)
            && (0.0..=1.).contains(&self.threshold))
        {
            return Err("invalid preparation or load");
        }
        if !self.masses.iter().all(|m| (0.125..=1e6).contains(m))
            || !self.taps.iter().all(|p| (0.0..=1.).contains(p))
        {
            return Err("invalid corner mass or tap");
        }
        if let Some(a) = self.opening {
            if !(a.clearance.is_finite() && a.clearance >= 0. && a.edge.is_finite() && a.edge > 0.)
            {
                return Err("invalid entrance");
            }
        }
        if let Footprint::Paired { bias } = self.footprint {
            if !(-0.5..=0.5).contains(&bias) {
                return Err("invalid spatial imbalance");
            }
        }
        let cells = self.arms.map(|d| d * self.n as f64 / C);
        if !cells
            .iter()
            .all(|v| v.fract() == 0. && *v >= self.n as f64 / 2. && *v <= 16. * self.n as f64)
        {
            return Err("arm length must span whole cells and fit the incident sheet");
        }
        Ok(cells.map(|v| v as usize))
    }
}

/// Full mechanical and optical inventory of a cross-section. The source
/// block and the work and escape records live outside the evolution.
#[derive(Clone, Copy, Debug, Default)]
pub struct Inventory {
    pub front: f64,
    pub back: f64,
    pub axial: f64,
    pub steering: [Vector; 2],
    pub kinetic: [f64; 2],
    pub in_faces: f64,
    pub in_bends: f64,
    pub in_arms: f64,
    pub in_span: f64,
    pub optical_p: Vector,
    /// Signed momentum of the light currently in each turn.
    pub bend_p: [Vector; 2],
    /// Horizontal light still in flight, by direction.
    pub crossing: [f64; 2],
    pub slip: [f64; 2],
    pub width: f64,
}
impl Inventory {
    pub fn skin(self) -> f64 {
        self.front + self.back
    }
    pub fn guides(self) -> f64 {
        self.kinetic.iter().sum()
    }
    pub fn light(self) -> f64 {
        self.in_faces + self.in_bends + self.in_arms + self.in_span
    }
    pub fn energy(self) -> f64 {
        self.skin() + self.guides() + self.light()
    }
    pub fn momentum(self) -> Vector {
        self.optical_p + self.steering[0] + self.steering[1] + Vector::Z * self.axial
    }
}

/// An exterior sensor at each face, plus observer-independent diagnostic
/// samples. A caller can discard the whole object without changing the run.
#[derive(Clone, Debug, Default)]
pub struct Reading {
    pub incoming: [f64; 2],
    pub emitted: [f64; 2],
    pub transverse: [f64; 2],
    pub escaped: [Vec<f64>; 2],
    /// Light that continues straight past an entrance, with no recoil.
    pub missed: [Vec<f64>; 2],
    /// One transfer per site of the two-unit dark band, in signed impulse
    /// and nonnegative work, including the material cell width.
    pub band: Vec<(f64, f64)>,
    /// Nominal work for which no stored characteristic moved at all.
    /// This is a resolution diagnostic, never an energy source.
    pub rounded_away: Sum,
}

#[derive(Clone, Debug)]
pub struct Coil {
    n: usize,
    moving: bool,
    slip: [Sum; 2],
    opening: Option<Opening>,
    taps: [f64; 2],
    threshold: f64,
    lambda: f64,
    skins: [Skin; 2],
    faces: [Face; 2],
    guides: [Corner; 2],
    // Outer links are indexed by face. Horizontal links by origin.
    out: [Arm; 2],
    back: [Arm; 2],
    spans: [Span; 2],
}

impl Coil {
    /// The only preparation. The leading plane occupies the entrance to A.
    /// All following planes are already travelling in the incoming arm.
    pub fn new(setup: Setup) -> Result<Self> {
        let lengths = setup.checked()?;
        let n = setup.n;
        let mut faces = [Face::new(n, 0), Face::new(n, 1)];
        let mut back = lengths.map(Arm::new);
        let h = 1. / n as f64;
        let amp = |i: usize| 2. * (2. * PI * ((i as f64 + 0.5) * h - 0.25)).cos();
        let mut field = (0..n / 2).map(|j| {
            Plane(
                (0..n / 2)
                    .map(|i| {
                        let (k, factor) = match setup.footprint {
                            Footprint::Sampled => (i, 1.),
                            Footprint::Paired { bias } => (
                                i.min(n / 2 - 1 - i),
                                if i < n / 4 { 1. - bias } else { 1. + bias },
                            ),
                        };
                        let u = setup.dose.sqrt() * amp(k) * amp(j) * h.sqrt();
                        u * u * h * factor
                    })
                    .collect(),
            )
        });
        faces[0].depth[0] = field.next().unwrap();
        back[0].prepare(field);
        let guides = std::array::from_fn(|i| {
            Corner::new(
                n / 8,
                i,
                if setup.geometry == Geometry::Fixed {
                    0.
                } else {
                    1. / setup.masses[i]
                },
            )
        });
        let coupling = setup.drag * h;
        Ok(Self {
            n,
            moving: setup.geometry == Geometry::Free,
            taps: setup.taps,
            slip: [Sum::default(); 2],
            opening: setup.opening,
            threshold: setup.threshold,
            lambda: coupling / (1. + coupling),
            skins: [Skin::new(n), Skin::new(n)],
            faces,
            guides,
            out: lengths.map(Arm::new),
            back,
            spans: [Span::new(n), Span::new(n)],
        })
    }
    pub fn resolution(&self) -> usize {
        self.n
    }
    pub fn skins(&self) -> &[Skin; 2] {
        &self.skins
    }
    pub fn width(&self) -> f64 {
        self.spans[0].width() * C / self.n as f64
    }
    pub fn displacement(&self) -> [f64; 2] {
        self.slip.map(Sum::get)
    }
    pub fn steering_momenta(&self) -> [Vector; 2] {
        self.guides.each_ref().map(|g| g.momentum)
    }
    /// Collect the entire travelling field in an external control branch.
    /// Nothing can be introduced this way. A contact cannot be split.
    pub fn intercept(&mut self) -> Result<(f64, Vector)> {
        let s = self.inventory();
        if s.in_faces != 0. || s.in_bends != 0. || s.light() <= 0. {
            return Err("interception requires light entirely in flight");
        }
        for a in self.back.iter_mut().chain(&mut self.out) {
            a.clear()
        }
        for span in &mut self.spans {
            span.clear()
        }
        Ok((s.light(), s.optical_p))
    }
    pub fn inventory(&self) -> Inventory {
        let mut s = Inventory {
            front: self.skins[0].energy(),
            back: self.skins[1].energy(),
            axial: self.skins.iter().map(Skin::momentum).sum(),
            steering: self.steering_momenta(),
            slip: self.displacement(),
            kinetic: self.guides.each_ref().map(Corner::energy),
            width: self.width(),
            ..Default::default()
        };
        for i in 0..2 {
            let sign = if i == 0 { 1. } else { -1. };
            let f = &self.faces[i];
            for (cell, &mu) in f.depth.iter().zip(&f.mu) {
                let e = cell.energy();
                s.in_faces += e;
                s.optical_p.z += e * mu / C;
            }
            for lane in &self.guides[i].passages {
                for (cell, &u) in lane.depth.iter().zip(&lane.directions) {
                    let e = cell.energy();
                    s.in_bends += e;
                    s.optical_p += u * (e / C);
                    s.bend_p[i] += u * (e / C)
                }
            }
            let (o, b) = (self.out[i].energy(), self.back[i].energy());
            s.in_arms += o + b;
            s.optical_p.z += sign * (b - o) / C;
            let x = self.spans[i].energy();
            s.in_span += x;
            s.crossing[i] = x;
            s.optical_p.x += sign * x / C;
        }
        s
    }

    /// No time, emitted history, light input or completed work enters this step.
    /// If a numerical guard fails, discard this partially advanced world.
    pub fn step(&mut self) -> Result<Reading> {
        let [front, back] = &mut self.skins;
        let mut r = Reading {
            incoming: self.faces.each_ref().map(|f| f.depth[0].energy()),
            band: Vec::with_capacity(2 * self.n),
            ..Default::default()
        };
        let mut exits = [
            self.faces[0].turn(front, self.n)?,
            self.faces[1].turn(front, self.n)?,
        ];
        // Neither optical footprint overlaps the passive strip.
        let h = 1. / self.n as f64;
        for i in 7 * self.n..9 * self.n {
            let v = front.speed(i) - back.speed(i);
            let j = self.lambda * (v.abs() - self.threshold).max(0.).copysign(v);
            let work = j * (v - j);
            if !(work >= 0. && work.is_finite()) {
                return Err("invalid work at bridge");
            }
            if j != 0. {
                if j * h == 0. || work * h == 0. {
                    return Err("unresolved transfer");
                }
                let pair = |s: &Skin| {
                    let (u, v) = s.waves();
                    (u[i].to_bits(), v[i].to_bits())
                };
                let previous = (pair(front), pair(back));
                front.add(i, -j);
                back.add(i, j);
                if previous == (pair(front), pair(back)) {
                    r.rounded_away.add(work * h)
                }
            }
            r.band.push((j * h, work * h));
        }
        front.advance();
        back.advance();
        let (first, v0) = self.guides[0].turn()?;
        let (second, v1) = self.guides[1].turn()?;
        let mut departures = [first, second];
        let vx = if self.moving { [v0.x, v1.x] } else { [0., 0.] };
        for i in 0..2 {
            let other = 1 - i;
            let sign = if i == 0 { 1. } else { -1. };
            r.emitted[i] = exits[i].energy();
            r.escaped[i] = exits[i].release(self.taps[i])?;
            let turn = std::mem::take(&mut departures[i][i]);
            r.transverse[i] = turn.energy();
            let from_span = self.spans[i].fly(turn, sign * vx[i], sign * vx[other])?;
            self.guides[other].passages[i].depth[0] = from_span;
            // At the new entrance section, alignment is a local position.
            // A miss escapes axially before the next turn can act.
            self.slip[i].add(h * vx[i]);
            let mut arrival = self.out[i].fly(std::mem::take(&mut exits[i]));
            if let Some(a) = self.opening {
                r.missed[i] = arrival.release(a.missed(self.slip[i].get()))?;
            }
            self.guides[i].passages[i].depth[0] = arrival;
            let toward_face = std::mem::take(&mut departures[i][other]);
            self.faces[i].depth[0] = self.back[i].fly(toward_face);
        }
        Ok(r)
    }
}
