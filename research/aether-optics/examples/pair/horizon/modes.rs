//! Observe the odd and even displacements at separate fixed points. The
//! frequency of integrated spin is measured independently. There is no
//! frequency, assumed beat or sinusoidal fit in the evolution.
use super::{reversal, Mesh, Quadrant, Result, Row};

const SAMPLES: usize = 1024; // 512 time units, right endpoint included

#[derive(Clone, Copy, Default)]
struct Crossings {
    count: usize,
    first: f64,
    last: f64,
}

impl Crossings {
    fn add(&mut self, index: usize, before: f64, after: f64) {
        if before < 0. && after >= 0. {
            self.last = 0.5 * (index as f64 - 1. - before / (after - before));
            if self.count == 0 {
                self.first = self.last;
            }
            self.count += 1;
        }
    }

    fn frequency(self) -> Option<f64> {
        (self.count >= 2).then(|| (self.count - 1) as f64 / (self.last - self.first))
    }

    fn fields(self) -> String {
        let f = self
            .frequency()
            .map(|v| format!("{v:.10}"))
            .unwrap_or_default();
        format!("{},{f}", self.count)
    }
}

fn signals(q: &Quadrant, r: &Row) -> [f64; 3] {
    let origin = q.stride + 1;
    let x = q.displacement(origin + 2 * q.mesh.cells)[0];
    let y = q.displacement(origin)[1];
    [x, y, r.core]
}

pub(in super::super) fn run(name: Option<&str>) -> Result {
    let (mesh, end) = match name {
        None | Some("check") => (Mesh::new(2, 8, 128), 2048),
        Some("small") => (Mesh::new(2, 8, 128), 65536),
        Some("half-step") => (Mesh::new(2, 16, 128), 65536),
        Some("fine") => (Mesh::new(3, 12, 128), 65536),
        _ => return Err("choose check, small, half-step or fine"),
    };
    let end = super::duration(end, SAMPLES / 2, std::env::args().nth(4).as_deref())?;
    let mut field = Quadrant::start(mesh, true);
    let first = field.measure(0, true)?;
    let mut previous = signals(&field, &first);
    let levels = [1., 0.5, 0.1];
    let mut signs = levels.map(|threshold| {
        let mut s = 0;
        reversal(&mut s, first.core, threshold);
        s
    });
    println!("cells_per_unit,steps_per_unit,span,time,mean_energy_r10,odd_fraction_r10,rms_y0,rms_q_r10,peak_q_r10,max_spin_r10,min_valley_r10,split_samples,n_x,f_x,n_y,f_y,n_q,f_q,swaps,swaps_half,swaps_tenth");
    for block in 0..end * 2 / SAMPLES {
        let mut zeros = [Crossings::default(); 3];
        let mut flips = [0; 3];
        let mut power = [0.; 2];
        let (mut energy, mut y2, mut q2) = (0., 0., 0.);
        let (mut peak, mut density, mut valley, mut split) = (0_f64, 0_f64, 1_f64, 0);
        for index in block * SAMPLES + 1..=(block + 1) * SAMPLES {
            for _ in 0..mesh.steps / 2 {
                field.step();
            }
            let row = field.measure(index, true)?;
            let current = signals(&field, &row);
            for k in 0..3 {
                zeros[k].add(index, previous[k], current[k]);
                flips[k] += reversal(&mut signs[k], row.core, levels[k]);
            }
            previous = current;
            power[0] += row.squared[0];
            power[1] += row.squared[1];
            energy += row.energy.unwrap()[1];
            y2 += current[1].powi(2);
            q2 += row.core.powi(2);
            peak = peak.max(row.core.abs());
            density = density.max(row.max_spin);
            let v = row.valley.unwrap();
            valley = valley.min(v);
            split += usize::from(v < 0.5);
        }
        let n = SAMPLES as f64;
        let [x, y, q] = zeros.map(Crossings::fields);
        let [strong, medium, weak] = flips;
        println!("{},{},{},{},{:.10},{:.10},{:.10},{:.10},{peak:.10},{density:.10},{valley:.10},{split},{x},{y},{q},{strong},{medium},{weak}",
            mesh.cells,mesh.steps,mesh.width,(block+1)*SAMPLES/2,
            energy/n, power[0]/(power[0]+power[1]),(y2/n).sqrt(),(q2/n).sqrt());
    }
    Ok(())
}

#[test]
fn upward_crossings_measure_cycles_and_require_two_events() {
    let mut roots = Crossings::default();
    for (i, (start, end)) in [(1., 0.), (0., -1.), (-1., 3.), (3., -1.)]
        .into_iter()
        .enumerate()
    {
        roots.add(i + 1, start, end);
    }
    assert_eq!(roots.first, 1.125);
    assert_eq!(roots.frequency(), None);
    roots.add(5, -1., 3.);
    assert_eq!(roots.frequency(), Some(1.));
}

#[test]
fn disk_and_full_ledger_agree() -> Result {
    let mut q = Quadrant::start(Mesh::new(1, 6, 80), true);
    for _ in 0..6 * 8 {
        q.step();
    }
    let all = q.sample(16)?;
    let part = q.measure(16, true)?;
    assert_eq!(all.core, part.core);
    assert_eq!(all.squared, part.squared);
    assert_eq!(all.energy.unwrap()[1], part.energy.unwrap()[1]);
    assert_eq!(all.valley, part.valley);
    Ok(())
}
