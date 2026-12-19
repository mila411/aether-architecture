//! Diagnostics for reflection about the Y axis. Column x=0 contributes
//! half to each side. Report a missing length even if an integral exists.
use super::{Lattice, Result, Site};

#[derive(Default)]
struct Weights {
    mass: [f64; 2],
    moment: [f64; 2],
}

impl Weights {
    fn add(&mut self, x: f64, w: f64) {
        if x == 0. {
            self.mass[0] += 0.5 * w;
            self.mass[1] += 0.5 * w;
        } else {
            let side = usize::from(x > 0.);
            self.mass[side] += w;
            self.moment[side] += x * w;
        }
    }
    fn gap(&self) -> Option<f64> {
        if self.mass[0] <= 0. || self.mass[1] <= 0. {
            return None;
        }
        Some(self.moment[1] / self.mass[1] - self.moment[0] / self.mass[0])
    }
}

pub(super) struct Shape {
    pub gap: Option<f64>,
    pub valley: f64,
    pub spin_gap: Option<f64>,
    pub right: f64,
}

pub(super) fn shape(space: &Lattice) -> Shape {
    let n = space.side();
    let mut columns = vec![0.; n];
    let mut body = Weights::default();
    let mut spin = Weights::default();
    let mut right = 0.;
    for (i, (x, _, site)) in space.samples().enumerate() {
        let w = site.amplitude2().powi(2);
        let ell = site.spin();
        columns[i % n] += w;
        body.add(x, w);
        spin.add(x, ell * ell);
        if x > 0. {
            right += ell;
        } else if x == 0. {
            right += ell / 2.;
        }
    }
    let peak = |s: &[f64]| s.iter().copied().fold(0., f64::max);
    let lower = peak(&columns[..=n / 2]).min(peak(&columns[n / 2..]));
    let valley = if lower > 0. {
        columns[n / 2] / lower
    } else {
        1.
    };
    Shape {
        gap: if valley < 0.5 { body.gap() } else { None },
        valley,
        spin_gap: spin.gap(),
        right: right * space.spacing().powi(2),
    }
}

#[derive(Clone, Copy)]
pub(super) struct Tip {
    pub x: f64,
    pub spin: f64,
}

// Two axial marks, made entirely of local rotation. Select each side
// independently. Parabolic interpolation uses three neighbouring sites.
pub(super) fn tips(space: &Lattice) -> Option<[Tip; 2]> {
    let n = space.side();
    let m = n / 2;
    let row = &space.sites()[m * n..m * n + n];
    let locate = |lo, hi| {
        let i = (lo..hi)
            .max_by(|&a: &usize, &b: &usize| row[a].spin().abs().total_cmp(&row[b].spin().abs()))?;
        if i == 0 || i + 1 == n {
            return None;
        }
        let spin = row[i].spin();
        let [a, b, c] = [i - 1, i, i + 1].map(|k| row[k].spin().abs());
        if b <= a || b <= c {
            return None;
        }
        let f = 0.5 * (c - a) / (2. * b - a - c);
        Some(Tip {
            x: space.spacing() * (i as f64 - m as f64 + f),
            spin,
        })
    };
    Some([locate(0, m)?, locate(m + 1, n)?])
}

pub(super) fn relative_momentum(space: &Lattice) -> f64 {
    let half = |right: bool| {
        space
            .balance_in(|x, _| x != 0. && (x > 0.) == right)
            .momentum[0]
    };
    (half(true) - half(false)) / 2.
}

// Measure signed transfer at the actual force evaluation. During the two
// drifts q × p is unchanged. During the kick only the bonds contribute.
// The periodic seam is a second entrance to the right half.
#[derive(Default)]
pub(super) struct Flux {
    pub middle: f64,
    pub seam: f64,
}
impl Flux {
    pub fn step(&mut self, space: &mut Lattice, dt: f64) -> Result {
        let n = space.side();
        let m = n / 2;
        let half = |s: Site| [s.q[0] + dt * 0.5 * s.p[0], s.q[1] + dt * 0.5 * s.p[1]];
        let flow = |a: Site, b: Site| {
            let [x, y] = half(a);
            let [u, v] = half(b);
            y * u - x * v
        };
        let (mut middle, mut seam) = (0., 0.);
        for row in space.sites().chunks_exact(n) {
            middle += (flow(row[m - 1], row[m]) + flow(row[m], row[m + 1])) * 0.5;
            seam += flow(row[0], row[n - 1]);
        }
        space.step(dt)?;
        let scale = space.law().bond_speed.powi(2) * dt;
        self.middle += middle * scale;
        self.seam += seam * scale;
        Ok(())
    }
}

// Compare fields before squaring. The weights of q and p use the
// small-amplitude frequency (unity). Both histories are dark, z=w=0.
pub(super) fn relative_difference(space: &Lattice, free: &Lattice) -> f64 {
    let (mut diff, mut norm) = (0., 0.);
    for (a, b) in space.sites().iter().zip(free.sites()) {
        for k in 0..2 {
            diff += (a.q[k] - b.q[k]).powi(2) + (a.p[k] - b.p[k]).powi(2);
            norm += b.q[k] * b.q[k] + b.p[k] * b.p[k];
        }
    }
    (diff / norm).sqrt()
}
