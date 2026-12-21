//! External preparations and measurements. No record here enters the
//! constitutive law. The field cannot ask which sites have ever opened.
use crate::*;

#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub center: usize,
    pub radius: usize,
    pub beam: Beam,
}
impl Patch {
    pub fn standard(center: usize) -> Self {
        Self {
            center,
            radius: 3,
            beam: Beam::new(H * 2., false),
        }
    }
    pub fn at(self, i: usize, n: usize, edge: Boundary) -> Beam {
        if distance(i, self.center, n, edge) <= self.radius {
            self.beam
        } else {
            Beam::OFF
        }
    }
}

pub fn distance(a: usize, b: usize, n: usize, edge: Boundary) -> usize {
    let d = a.abs_diff(b);
    if edge == Boundary::Ring {
        d.min(n - d)
    } else {
        d
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub open: usize,
    pub pieces: usize,
    pub total: f64,
    pub peak: f64,
    pub energy: f64,
    pub support: f64,
    pub overlap: f64,
}
impl View {
    /// Number of samples, connected openings, throughput for a unit
    /// front per sample, peak speed, energy, participation and cross term.
    pub fn inspect(s: &Sheet) -> Self {
        let is_open = |m| s.air.transmission(m) > 0.;
        let mut prev = s.edge == Boundary::Ring && is_open(*s.field.last().unwrap());
        let mut res = Self::default();
        let mut squares = 0.;
        for &m in &s.field {
            let t = s.air.transmission(m);
            let e = m.energy();
            res.total += t;
            res.energy += e;
            res.peak = res.peak.max(m.speed().abs());
            res.overlap += 2. * m.right * m.left;
            res.open += usize::from(t > 0.);
            res.pieces += usize::from(t > 0. && !prev);
            prev = t > 0.;
            squares += e * e;
        }
        if res.open == s.field.len() {
            res.pieces = 1;
        }
        if squares > 0. {
            res.support = res.energy * res.energy / squares;
        }
        res
    }
}

#[derive(Clone, Debug, Default)]
pub struct Birth {
    pub contact: usize,
    pub gap: usize,
    pub distance: usize,
    pub size: usize,
    pub pieces: usize,
    pub power: f64,
}

pub struct Record {
    pub old: Vec<bool>,
    pub dark: usize,
    pub birth: Option<Birth>,
}
impl Record {
    pub fn new(n: usize) -> Self {
        Self {
            old: vec![false; n],
            dark: 0,
            birth: None,
        }
    }
    /// First opening after at least two consecutive globally closed states
    /// following the final exposure. Count every prior open sample.
    pub fn observe(&mut self, s: &Sheet, v: View, t: usize, last: usize) {
        if v.open == 0 {
            if t > last {
                self.dark += 1;
            }
            return;
        }
        if self.birth.is_some() {
            self.dark = 0;
            return;
        }
        if self.dark >= 2 && self.old.iter().any(|x| *x) {
            let n = s.field.len();
            let mut min = n;
            for (i, _) in s
                .field
                .iter()
                .enumerate()
                .filter(|(_, m)| s.air.transmission(**m) > 0.)
            {
                for (j, &old) in self.old.iter().enumerate() {
                    if old {
                        min = min.min(distance(i, j, n, s.edge));
                    }
                }
            }
            self.birth = Some(Birth {
                contact: t,
                gap: self.dark,
                distance: min,
                size: v.open,
                pieces: v.pieces,
                power: v.total,
            });
            self.dark = 0;
        } else {
            for (m, b) in s.field.iter().zip(&mut self.old) {
                *b |= s.air.transmission(*m) > 0.;
            }
            self.dark = 0;
        }
    }
}
