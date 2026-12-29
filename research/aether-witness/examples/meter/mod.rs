//! The recorded planes are a laboratory speedup. Absorption in Harp
//! depends only on their compensated sum. Rotor motion cannot change
//! this optical boundary. Insert every dark interval, even after exit.
use aether_harp::{Lamp, Reading, Sum, C};
use aether_witness::{bench::HISTORIES, LampEnd, Load, Transfer};
use std::{fs, path::Path};
pub mod carriage;
pub mod cross;
pub mod flight;
pub mod loss;
pub mod sharing;
pub mod throw;
pub struct Tape {
    pub case: String,
    pub n: usize,
    pub start: Lamp,
    pub planes: Vec<[f64; 4]>,
    pub first: [usize; 4],
    pub contact: [(usize, String); 4],
    pub ideal: [usize; 4],
    pub qualified: bool,
}
impl Tape {
    pub fn key(&self) -> String {
        format!("{},{}", self.case, self.n)
    }
    pub fn primary(&self) -> bool {
        self.case == "base" && self.n == 64
    }
    pub fn step(&self) -> f64 {
        1. / self.n as f64
    }
}

pub fn read(dir: &Path) -> Vec<Tape> {
    let roads = fs::read_to_string(dir.join("roads.csv")).unwrap();
    let fields = roads
        .lines()
        .skip(1)
        .map(|r| r.split(',').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert!(fields.len() % 4 == 0 && !fields.is_empty());
    let mut all = Vec::new();
    for group in fields.chunks_exact(4) {
        let case = group[0][0].to_string();
        let n = group[0][1].parse().unwrap();
        let dose = group[0][3].parse::<f64>().unwrap();
        let mut t = Tape {
            case,
            n,
            start: Lamp {
                axial: -dose / C,
                spin: 0.,
            },
            planes: vec![[0.; 4]; 48 * n + 1],
            first: [0; 4],
            contact: Default::default(),
            ideal: [0; 4],
            qualified: true,
        };
        for (i, row) in group.iter().enumerate() {
            assert_eq!(row[2], HISTORIES[i].name());
            assert_eq!(row[0..2], group[0][0..2]);
            t.qualified &= row[6] == "1" && row[15].parse::<f64>().unwrap() == 0.;
            t.first[i] = row[9].parse().unwrap();
            t.ideal[i] = row[10].parse().unwrap();
            t.contact[i] = (row[11].parse().unwrap(), row[12].to_string());
        }
        all.push(t)
    }
    let planes = fs::read_to_string(dir.join("planes.csv")).unwrap();
    let mut index = 0;
    let mut last = 0;
    for row in planes.lines().skip(1) {
        let p = row.split(',').collect::<Vec<_>>();
        assert_eq!(p.len(), 7);
        let n = p[1].parse::<usize>().unwrap();
        if p[0] != all[index].case || n != all[index].n {
            assert!(last > 0);
            index += 1;
            last = 0;
        }
        let t = &mut all[index];
        assert_eq!(p[0], t.case);
        assert_eq!(n, t.n);
        let k = p[2].parse::<usize>().unwrap();
        assert!(k > last);
        last = k;
        for (e, bits) in t.planes[k].iter_mut().zip(&p[3..]) {
            *e = f64::from_bits(u64::from_str_radix(bits, 16).unwrap());
            assert!(*e >= 0. && e.is_finite());
        }
    }
    assert_eq!(all.len(), index + 1);
    for t in &all {
        for (i, &k) in t.first.iter().enumerate() {
            assert_eq!(k, t.planes.iter().position(|p| p[i] != p[3]).unwrap_or(0))
        }
    }
    all
}
/// Every balance below is out of band. The next mechanical contact
/// receives only current shaft speeds and a step length.
#[derive(Default, Clone, Copy)]
pub struct Audit {
    pub heat: Sum,
    pub work: [Sum; 2],
    pub absorbed: Sum,
    pub error: f64,
    pub torque_error: f64,
    pub split: usize,
    pub changes: usize,
}
impl Audit {
    fn absorb<L: Load>(
        &mut self,
        m: &mut LampEnd<L>,
        e: f64,
        n: usize,
        k: usize,
        plane: &mut Reading,
    ) {
        if e > 0. {
            plane.received.clear();
            plane.received.push(e);
            let t = m.wheels.moving;
            let r = m.wheels.reference;
            let flux = m.absorb(plane, n).unwrap();
            assert_eq!(flux, n as f64 * e);
            if t == 0. && m.wheels.moving > 0. {
                if self.split == 0 {
                    self.split = k
                }
                self.changes += 1;
            }
            assert!((m.wheels.reference > r) ^ (m.wheels.moving > t) || e < 1e-15);
            self.absorbed.add(e);
        }
    }
    fn move_for<L: Load>(&mut self, m: &mut LampEnd<L>, dt: f64) -> Transfer {
        let w = m.wheels;
        let initial = m.load.energy();
        let t = m.move_for(dt).unwrap();
        self.heat.add(t.heat);
        assert!(t.heat >= 0.);
        for (i, (u, v)) in [
            (w.reference, m.wheels.reference),
            (w.moving, m.wheels.moving),
        ]
        .into_iter()
        .enumerate()
        {
            self.work[i].add(t.work[i]);
            self.torque_error = self.torque_error.max(((u - v) * (u + v) - t.work[i]).abs());
        }
        self.torque_error = self
            .torque_error
            .max((m.load.energy() - initial + t.heat - t.work[0] - t.work[1]).abs());
        t
    }
    fn check<L: Load>(&mut self, t: &Tape, m: &LampEnd<L>) {
        let de = m.energy() + self.heat.get() - t.start.energy() - self.absorbed.get();
        let dp = m.wheels.axial - t.start.axial - self.absorbed.get() / C;
        let dw = m.load.energy() + self.heat.get() - self.work[0].get() - self.work[1].get();
        assert!(
            de.abs() < 1e-11 && dp.abs() < 1e-12 && dw.abs() < 1e-11 && self.torque_error < 1e-13
        );
        self.error = self.error.max(de.abs()).max(dp.abs()).max(dw.abs());
    }
}
