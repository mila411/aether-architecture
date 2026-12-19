//! Keep both original displacements. Start every continuation from the
//! same fusion cell trajectory. The shared branch calls the old Euler
//! stage for the radiant field and moves activity under that same drift.
//! The kinetic branches also inherit q and p, but reset directional flux.
use super::*;
use crate::lab::{
    fusion::grid::{euler, Cells},
    phase_grid::Grid,
};
use aether_sea::continuity::{local::State, Drive, Law as Original, Relaxation, Response};

#[derive(Clone)]
struct Shared {
    a: Vec<f64>,
    e: Vec<f64>,
    qp: [f64; 2],
}
impl Shared {
    fn stage(&self, g: &Grid, out: &mut Self) -> Result {
        out.qp = euler(g, Relaxation::default(), &self.e, self.qp, &mut out.e)?;
        g.flux(
            &self.a,
            g.moment(&self.e),
            Drive::default(),
            g.law.second * self.qp[0] * self.qp[0],
            &mut out.a,
        )
    }
    fn step(&mut self, g: &Grid, u: &mut Self, v: &mut Self) -> Result {
        self.stage(g, u)?;
        u.stage(g, v)?;
        for (x, y) in self
            .a
            .iter_mut()
            .chain(&mut self.e)
            .chain(&mut self.qp)
            .zip(v.a.iter().chain(&v.e).chain(&v.qp))
        {
            *x = 0.5 * (*x + *y);
        }
        Ok(())
    }
}

fn grid(n: usize, rate: usize) -> Grid {
    Grid::new(
        n,
        rate,
        Original {
            response: Response::Constant,
            ..Original::default()
        },
    )
}

pub(super) fn run() -> Result {
    println!("code,law,dose,t,q_center,p_center,stored,activity,light,regions,peaks,raw,maximum,lit_regions,lit_peaks,lit_raw,brightest");
    let l = Law::default();
    let rate = l.rate * 4;
    let g = grid(l.cells, rate);
    for code in ALL {
        let mut old = Cells::new(&g, rate, code)?;
        let mut history = std::collections::VecDeque::new();
        for k in (1..=l.radius).rev() {
            old.to(time(READ) - k as f64 * l.dt())?;
            history.push_back(old.density().to_vec());
        }
        old.to(time(READ))?;
        let [q, p] = old.qp;
        let cells: Vec<_> = old
            .density()
            .iter()
            .map(|&a| Cell {
                activity: [0.5 * a; 2],
                light: [0.5 * a; 2],
                q,
                p,
                stored: 0.,
            })
            .collect();
        for fraction in [0., 0.25, 0.5] {
            let mask = mask(&cells, Action::both(fraction), None);
            let mut field = Shared {
                a: old.density().to_vec(),
                e: old.density().to_vec(),
                qp: old.qp,
            };
            for (e, &f) in field.e.iter_mut().zip(&mask) {
                *e *= 1. - f;
            }
            let stored = cells
                .iter()
                .zip(&mask)
                .map(|(c, &f)| c.intensity() * f)
                .sum::<f64>()
                / l.cells as f64;
            let mut u = field.clone();
            let mut v = u.clone();
            let mut copies = Vec::new();
            for name in ["instant", "wave"] {
                let state = State {
                    cells: cells.clone(),
                    history: if name == "wave" {
                        history.clone()
                    } else {
                        Default::default()
                    },
                    other: Default::default(),
                };
                let mut sea = Medium::restore(law(name)?, state)?;
                sea.absorb(&mask)?;
                copies.push((name, Run::bare(sea, READ)));
            }
            for frame in READ..=END {
                if frame != READ {
                    for _ in 0..rate / 20 {
                        field.step(&g, &mut u, &mut v)?;
                    }
                }
                let show = |name: &str, a: &[f64], e: &[f64], [q, p]: [f64; 2]| -> Result {
                    let total = |f: &[f64]| f.iter().sum::<f64>() / l.cells as f64;
                    let m = total(a);
                    let light = total(e);
                    if (m - 1.).abs() > 1e-9
                        || (light + stored - 1.).abs() > 1e-9
                        || a.iter().chain(e).any(|&x| x < 0. || !x.is_finite())
                    {
                        return Err("old branch left the common ledger");
                    }
                    let x = Form::of(a, GATE);
                    let y = Form::of(e, GATE);
                    println!("{code},{name},{fraction},{},{q:.10},{p:.10},{stored:.10},{m:.10},{light:.10},{},{},{},{:.10},{},{},{},{:.10}",
                        time(frame),x.regions,x.peaks,x.raw,x.high,y.regions,y.peaks,y.raw,y.high);
                    Ok(())
                };
                show("shared", &field.a, &field.e, field.qp)?;
                for (name, r) in &mut copies {
                    r.to(frame)?;
                    let data = r.sea.cells();
                    for (i, c) in data.iter().enumerate() {
                        u.a[i] = c.density();
                        u.e[i] = c.intensity();
                    }
                    show(name, &u.a, &u.e, [data[0].q, data[0].p])?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_charge_replays_the_original_fusion_integrator() -> Result {
        let grid = grid(128, 400);
        let mut old = Cells::new(&grid, 400, "+-")?;
        old.to(time(READ))?;
        let mut x = Shared {
            a: old.density().to_vec(),
            e: old.density().to_vec(),
            qp: old.qp,
        };
        let mut u = x.clone();
        let mut v = u.clone();
        for _ in 0..100 {
            x.step(&grid, &mut u, &mut v)?;
        }
        old.to(9.)?;
        assert_eq!(x.a, old.density());
        assert_eq!(x.e, old.density());
        assert_eq!(x.qp, old.qp);
        Ok(())
    }
}
