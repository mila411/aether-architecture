//! A dark preparation, followed by three passive labels in the spin flow.
//! The field advances even where there is no label. Labels exert no force.
use super::Result;
use aether_optics::matter::{Law, Site, Volume, VolumeReading};

pub type Point = [f64; 3];
pub const MID: usize = 1;
const FLOOR: f64 = 0.01;

#[derive(Clone, Copy)]
pub struct Mesh {
    pub n: usize,
    pub width: f64,
    pub ticks: usize,
}

impl Mesh {
    pub fn dt(self) -> f64 {
        1. / self.ticks as f64
    }

    pub fn start(self, law: Law, seed: f64) -> Result<Volume> {
        let a: f64 = 0.55;
        let omega = (1. + law.binding * a * a * (3. * a * a - 4.)).sqrt();
        Volume::from_fn(self.n, self.width / self.n as f64, law, |r| {
            let radius2 = r.iter().map(|x| x * x).sum::<f64>();
            let bump = seed * (-radius2 / 2.5_f64.powi(2)).exp();
            Site {
                q: [a, 0., 0.],
                p: [0., a * omega * (1. + bump), 0.],
                ..Site::default()
            }
        })
    }
}

fn read(v: &Volume, point: Point) -> Result<VolumeReading> {
    v.read(point).ok_or("mark crossed the seam")
}

// Locate the first crossing by linear interpolation along the chosen axis.
// No half-height crossing -> no ruler, including in a uniform rotation.
fn edge(v: &Volume, axis: usize, sign: f64) -> Result<Point> {
    let mut position = [0.; 3];
    let centre = read(v, [0.; 3])?.spin;
    let mut last = centre;
    for k in 1..=v.side() / 2 {
        position[axis] = sign * k as f64 * v.spacing();
        let s = read(v, position)?.spin;
        if s <= 0.5 * centre {
            let d = (last - 0.5 * centre) / (last - s);
            position[axis] = sign * (k as f64 - 1. + d) * v.spacing();
            return Ok(position);
        }
        last = s;
    }
    Err("no material edge")
}

#[derive(Clone, Copy)]
pub struct Ruler(pub [Point; 3]);

impl Ruler {
    pub fn form(v: &Volume) -> Result<Self> {
        Self::along(v, 2)
    }

    pub fn transverse(v: &Volume) -> Result<Self> {
        Self::along(v, 1)
    }

    fn along(v: &Volume, axis: usize) -> Result<Self> {
        if v.side().is_multiple_of(2) || read(v, [0.; 3])?.spin <= 2. * FLOOR {
            return Err("no supported central site");
        }
        Ok(Self([edge(v, axis, -1.)?, [0.; 3], edge(v, axis, 1.)?]))
    }

    pub fn sample(self, v: &Volume) -> Result<[VolumeReading; 3]> {
        let [a, b, c] = self.0.map(|p| read(v, p));
        Ok([a?, b?, c?])
    }

    // Heun predictor and corrector, with the two native time levels
    // straddling v.step. No recentring on the peak or projection onto X=0.
    pub fn step(&mut self, v: &mut Volume, dt: f64) -> Result<()> {
        let before = self.sample(v)?;
        v.step(dt)?;
        for (p, old) in self.0.iter_mut().zip(before) {
            let a = old.transport(FLOOR).ok_or("mark lost")?;
            let predicted = std::array::from_fn(|i| p[i] + dt * a[i]);
            let b = read(v, predicted)?
                .transport(FLOOR)
                .ok_or("predictor lost")?;
            for i in 0..3 {
                p[i] += 0.5 * dt * (a[i] + b[i]);
            }
            if read(v, *p)?.spin <= FLOOR {
                return Err("corrected mark lost");
            }
        }
        Ok(())
    }
}
