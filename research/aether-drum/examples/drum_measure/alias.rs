//! A long ring, a short ring and a retry. Test equality inside the entire
//! dark strip without sampling just the two inferred positions.

use super::csv::{table, Check};
use aether_drum::{
    apparatus::{belt, Exposure, CUT},
    drum::{Drum, Profile, Slice},
    field::{prepare, Grid},
    lab::{follow, Audit},
    marks::Recorder,
};
use std::path::Path;

#[derive(Default)]
struct View {
    // Concatenated time x position x (four travelling waves, velocity,
    // transfer). The observer never touches the optical footprint.
    values: Vec<[f64; 6]>,
    marks: Recorder,
    price: f64,
    light: [f64; 2],
    work: f64,
    de: f64,
    dp: f64,
}

impl View {
    fn see(&mut self, g: Grid, tick: usize, s: &Slice<'_>) {
        let left = g.len_x() / 2 - g.rate();
        for i in left..left + 2 * g.rate() {
            assert!(s.push[i] == 0. && s.bend[i].is_empty());
            let [a, b] = s.skins;
            self.values.push([
                a.left[i],
                a.right[i],
                b.left[i],
                b.right[i],
                s.surface[i],
                s.transfer[i],
            ]);
        }
        self.marks.observe(g, tick, s.transfer);
    }
}

fn trace(g: Grid, e: Exposure, start: f64, flight: f64) -> Check<View> {
    let mut view = View::default();
    let a = follow(
        Drum::new(g, Profile::Cosine, belt())?,
        e.light(g, start)?,
        CUT,
        Audit::EveryStep,
        |j, s| view.see(g, j, s),
    )?;
    assert_eq!(a.first_work, None);
    let beam = if flight > 0. {
        e.light(g, flight)?
    } else {
        prepare(g, 0.5, &[])?
    };
    let j0 = g.steps(CUT)?;
    let b = follow(a.medium, beam, 18. - CUT, Audit::EveryStep, |j, s| {
        view.see(g, j + j0, s)
    })?;
    view.light = a.ports;
    view.price = a.charge.price + b.charge.price;
    view.work = b.work;
    view.de = a.de.max(b.de);
    view.dp = a.dp.max(b.dp);
    Ok(view)
}

pub fn run(dir: &Path) -> Check {
    let mut out=table(dir,"alias","case,n,gap,shift,short,flight,price_a,price_b,same_ports,steps,local_prefix,work_prefix,second_end,same_two,delta_state,delta_work,count_a,count_b,wa,wb,de,dp")?;
    for n in [16, 32, 64, 128] {
        let grid = Grid::new(n)?;
        for (label, l, f, gap) in [
            ("main", 12, 6., 1.),
            ("opposite", 12, 6., -1.),
            ("close", 12, 6., 0.5),
            ("wide", 12, 6., 1.25),
            ("shorter", 10, 4., 1.),
            ("longer", 14, 8., 1.),
            ("small", 8, 2., 1.),
            ("early", 12, 6. - grid.h(), 1.),
            ("late", 12, 6. + grid.h(), 1.),
            ("quiet", 12, 0., 1.),
            ("equal_length", 16, 6., 1.),
            ("equal_quiet", 16, 0., 1.),
        ] {
            let a = trace(grid, Exposure::balanced(gap, 0.), 0., f)?;
            let shift = gap / 2.;
            let b = trace(
                Grid::ring(n, l)?,
                Exposure::balanced(0., shift),
                shift.abs(),
                0.,
            )?;
            assert_eq!(a.values.len(), b.values.len());
            let (ma, mb) = (&a.marks.marks, &b.marks.marks);
            let end = ma[1].end.max(mb[1].end);
            let same = ma[..2] == mb[..2];
            let steps = a.values.len() / (2 * n);
            let mut prefix = steps;
            let mut work = steps;
            let (mut ds, mut dw) = (0_f64, 0_f64);
            for (i, (x, y)) in a.values.iter().zip(&b.values).enumerate() {
                let j = i / (2 * n);
                for k in 0..6 {
                    if x[k].to_bits() != y[k].to_bits() {
                        prefix = prefix.min(j);
                        if k == 5 {
                            work = work.min(j);
                        }
                    }
                    if j < end {
                        let d = (x[k] - y[k]).abs();
                        if k == 5 {
                            dw = dw.max(d)
                        } else {
                            ds = ds.max(d)
                        }
                    }
                }
            }
            if label == "main" {
                assert!(same && prefix > end && work > prefix && work < steps);
                assert_eq!(a.light, b.light);
            }
            row!(
                out,
                label,
                n,
                gap,
                shift,
                l,
                f,
                a.price,
                b.price,
                a.light == b.light,
                steps,
                prefix,
                work,
                end,
                same,
                ds,
                dw,
                ma.len(),
                mb.len(),
                a.work,
                b.work,
                a.de.max(b.de),
                a.dp.max(b.dp)
            );
        }
    }
    Ok(())
}
