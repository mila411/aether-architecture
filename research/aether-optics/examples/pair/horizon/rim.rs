//! Can the central pattern survive if the outgoing waves cannot circle
//! back freely? No alterations inside the disk of radius span/2 - 24.
use super::{Mesh, Quadrant, Result, Row};

impl Quadrant {
    pub(super) fn enable_rim(&mut self) {
        let h = 1. / self.mesh.cells as f64;
        let start = self.mesh.width as f64 / 2. - 24.;
        assert!(start > 10.);
        self.drag = vec![0.; self.now.len()];
        for j in 0..=self.edge {
            for i in 0..=self.edge {
                let r = ((i * i + j * j) as f64).sqrt() * h;
                let t = ((r - start) / 24.).clamp(0., 1.);
                self.drag[(j + 1) * self.stride + i + 1] = self.mesh.dt() * t * t * 0.5;
            }
        }
    }
}

const THRESHOLD: f64 = 1.;

struct Window {
    density: f64,
    peak: f64,
    at: usize,
    length: Option<f64>,
    swaps: usize,
    lowest: f64,
    split: usize,
}

impl Window {
    fn new(index: usize) -> Self {
        Self {
            density: 0.,
            peak: 0.,
            at: index,
            length: None,
            swaps: 0,
            lowest: 1.,
            split: 0,
        }
    }

    // The sign persists across the window edges and below the detection
    // threshold. One crossing must connect two resolved opposite signs.
    fn observe(&mut self, r: &Row, sign: &mut i8) {
        self.swaps += super::reversal(sign, r.core, THRESHOLD);
        if r.core.abs() > self.peak {
            self.peak = r.core.abs();
            self.at = r.index;
            self.length = r.lengths[1];
        }
        self.density = self.density.max(r.max_spin);
        if let Some(valley) = r.valley {
            self.lowest = self.lowest.min(valley);
            self.split += usize::from(valley < 0.5);
        }
    }
    fn report(&self, space: &Quadrant, row: &Row) {
        let mesh = space.mesh;
        let [energy, inside] = row.energy.unwrap();
        let length = if self.peak >= THRESHOLD {
            super::number(self.length)
        } else {
            String::new()
        };
        println!(
            "{},{},{},{},{},{energy:.9},{inside:.9},{:.9},{:.9},{:.9},{},{:.1},{length},{:.7},{}",
            mesh.cells,
            mesh.steps,
            mesh.width,
            u8::from(!space.drag.is_empty()),
            row.index / 2,
            space.work,
            self.density,
            self.peak,
            self.swaps,
            self.at as f64 / 2.,
            self.lowest,
            self.split
        );
    }
}

pub(in super::super) fn run(name: Option<&str>) -> Result {
    let (mesh, end, absorb) = match name {
        None | Some("check") => (Mesh::new(2, 8, 128), 1024, true),
        Some("small") => (Mesh::new(2, 8, 128), 65536, true),
        Some("periodic") => (Mesh::new(2, 8, 128), 32768, false),
        Some("larger") => (Mesh::new(2, 8, 192), 32768, true),
        Some("half-step") => (Mesh::new(2, 16, 128), 32768, true),
        Some("fine") => (Mesh::new(3, 12, 128), 65536, true),
        Some("finer") => (Mesh::new(4, 16, 128), 32768, true),
        _ => return Err("choose check, small, periodic, larger, half-step, fine or finer"),
    };
    let end = super::duration(end, 128, std::env::args().nth(4).as_deref())?;
    let mut space = Quadrant::start(mesh, absorb);
    let mut sign = 0;
    let mut window = Window::new(0);
    println!("cells_per_unit,steps_per_unit,span,rim,time,energy,energy_r10,work_out,max_spin_r10,peak_q_r10,swaps,peak_time,peak_length_r10,min_valley_r10,split_samples");
    for index in 0..=end * 2 {
        if index > 0 {
            for _ in 0..mesh.steps / 2 {
                space.step();
            }
        }
        let row = space.sample(index)?;
        window.observe(&row, &mut sign);
        if index % 256 == 0 {
            window.report(&space, &row);
            window = Window::new(index + 1);
        }
    }
    Ok(())
}

#[test]
fn lost_energy_agrees_with_the_outer_work_under_time_refinement() -> Result {
    let mut errors = Vec::new();
    for steps in [6, 12] {
        let mesh = Mesh::new(1, steps, 80);
        let mut space = Quadrant::start(mesh, true);
        assert_eq!(space.work, 0.);
        let before = space.sample(0)?.energy.unwrap()[0];
        for _ in 0..steps * 80 {
            let last = space.work;
            space.step();
            assert!(space.work >= last);
        }
        let after = space.sample(160)?.energy.unwrap()[0];
        assert!(space.work > before * 0.01);
        errors.push(((after + space.work) / before - 1.).abs());
    }
    assert!(
        errors[0] < 0.01 && errors[1] < errors[0] * 0.5,
        "{errors:?}"
    );
    Ok(())
}

#[test]
fn a_weak_zero_crossing_does_not_count_as_an_exchange() {
    let mut sign = 0;
    let mut window = Window::new(0);
    for (index, core) in [1., -0.5, 1.5, 0., -1.2].into_iter().enumerate() {
        if index == 2 {
            assert_eq!(window.swaps, 0);
            window = Window::new(index);
        }
        window.observe(
            &Row {
                index,
                core,
                right: core,
                lengths: [Some(3.), Some(4.)],
                energy: None,
                max_spin: 0.5,
                squared: [0.; 2],
                valley: None,
            },
            &mut sign,
        );
    }
    assert_eq!(window.swaps, 1);
    assert_eq!(window.at, 2);
    assert_eq!(window.peak, 1.5);
}
