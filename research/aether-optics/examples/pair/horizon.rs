//! Long-run cross-check for exactly the disjoint, opposite-spin, 180°
//! preparation. z=w=0 identically. Store the first quadrant of the odd
//! periodic mesh at consecutive half steps. This is the position-only
//! form of the same drift-kick-drift integrator, not a radial truncation.
mod modes;
mod rim;

use super::{number, Mesh, Result};
pub(super) use modes::run as modes;
pub(super) use rim::run as rim;

type Plane = [f64; 2];

// A resolved reversal spans both thresholds, even across windows.
fn reversal(sign: &mut i8, q: f64, floor: f64) -> usize {
    if q.abs() < floor {
        return 0;
    }
    let next = if q > 0. { 1 } else { -1 };
    let changed = *sign * next < 0;
    *sign = next;
    usize::from(changed)
}

struct Quadrant {
    mesh: Mesh,
    edge: usize,
    stride: usize,
    old: Vec<Plane>,
    now: Vec<Plane>,
    drag: Vec<f64>,
    work: f64,
}

// One layer of ghosts. Across X=0 the first component is odd, the
// second even. Across Y=0 both are even. The far ghost is the OTHER
// edge sample because neither endpoint of the period is duplicated.
fn ghosts(a: &mut [Plane], m: usize, n: usize) {
    let flip = |[x, y]: Plane| [-x, y];
    for row in a.chunks_exact_mut(n).skip(1).take(m + 1) {
        row[0] = flip(row[2]);
        row[m + 2] = flip(row[m + 1]);
    }
    a.copy_within(2 * n..3 * n, 0);
    a.copy_within((m + 1) * n..(m + 2) * n, (m + 2) * n);
}

impl Quadrant {
    fn born(mesh: Mesh) -> Self {
        Self::start(mesh, false)
    }

    fn start(mesh: Mesh, absorb: bool) -> Self {
        let edge = mesh.width * mesh.cells / 2;
        let stride = edge + 3;
        let mut q = Self {
            mesh,
            edge,
            stride,
            old: vec![[0.; 2]; stride * stride],
            now: vec![[0.; 2]; stride * stride],
            drag: Vec::new(),
            work: 0.,
        };
        if absorb {
            q.enable_rim();
        }
        q.strike(0, -1.);
        for _ in 0..mesh.steps * 3 / 2 {
            q.step();
        }
        q.strike(1, 1.);
        q.work = 0.;
        q
    }
    fn strike(&mut self, axis: usize, sign: f64) {
        let h = 1. / self.mesh.cells as f64;
        for j in 0..=self.edge {
            for i in 0..=self.edge {
                let (x, y) = (i as f64 * h - 5., j as f64 * h);
                let f = 0.5 * self.mesh.dt() * sign * (1. - (x * x + y * y) / 25.).max(0.).powi(2);
                let z = (j + 1) * self.stride + i + 1;
                self.now[z][axis] += f;
                self.old[z][axis] -= f;
            }
        }
    }

    fn step(&mut self) {
        let n = self.stride;
        ghosts(&mut self.now, self.edge, n);
        let u = &self.now;
        let dt2 = self.mesh.dt().powi(2);
        let r = dt2 * (self.mesh.cells * self.mesh.cells) as f64;
        let mut lost = 0.;
        for j in 1..=self.edge + 1 {
            for i in 1..=self.edge + 1 {
                let z = j * n + i;
                let s = u[z][0] * u[z][0] + u[z][1] * u[z][1];
                let factor = 2. - 4. * r - dt2 * (1. + 0.5 * s * (3. * s - 4.));
                let force = |k: usize| {
                    let sum = (u[z + n][k] + u[z - n][k]) + (u[z - 1][k] + u[z + 1][k]);
                    (u[z][k] * factor, r * sum)
                };
                let a = self.drag.get(z).copied().unwrap_or_default();
                let prev = self.old[z];
                if a == 0. {
                    self.old[z] = [0, 1].map(|k| {
                        let (local, bonds) = force(k);
                        local - prev[k] + bonds
                    });
                } else {
                    // Centred damping of the mean of the two velocities.
                    let inv = 1. / (1. + a);
                    let next = [0, 1].map(|k| {
                        let (local, bonds) = force(k);
                        (local - prev[k] * (1. - a) + bonds) * inv
                    });
                    let wx = if i == 1 { 1. } else { 2. };
                    let wy = if j == 1 { 1. } else { 2. };
                    lost +=
                        wx * wy * a * ((next[0] - prev[0]).powi(2) + (next[1] - prev[1]).powi(2));
                    self.old[z] = next;
                }
            }
        }
        self.work += lost / (2. * r);
        std::mem::swap(&mut self.old, &mut self.now);
    }

    fn displacement(&self, z: usize) -> Plane {
        [0, 1].map(|k| 0.5 * (self.now[z][k] + self.old[z][k]))
    }

    fn velocity(&self, z: usize) -> Plane {
        [0, 1].map(|k| (self.now[z][k] - self.old[z][k]) * self.mesh.steps as f64)
    }

    fn sample(&mut self, index: usize) -> Result<Row> {
        self.measure(index, false)
    }

    // A disk-only measurement evaluates energy on every sample and avoids
    // summing the outer mesh. Evolution always uses the entire quadrant.
    fn measure(&mut self, index: usize, disk_only: bool) -> Result<Row> {
        let n = self.stride;
        let h = 1. / self.mesh.cells as f64;
        let ledger = disk_only || index.is_multiple_of(16);
        let edge = if disk_only {
            10 * self.mesh.cells
        } else {
            self.edge
        };
        let mut squared = [0.; 2];
        if ledger {
            ghosts(&mut self.now, self.edge, n);
            ghosts(&mut self.old, self.edge, n);
        }
        let mut all = Moment::default();
        let mut inner = Moment::default();
        let mut max_spin: f64 = 0.;
        let mut columns = vec![0.; edge + 1];
        let norm = |[x, y]: Plane| x * x + y * y;
        for j in 0..=edge {
            let wy = if j == 0 { 1. } else { 2. };
            for (i, column) in columns.iter_mut().enumerate() {
                let z = (j + 1) * n + i + 1;
                let q = self.displacement(z);
                let p = self.velocity(z);
                let l = q[0] * p[1] - q[1] * p[0];
                let disk = i * i + j * j <= 100 * self.mesh.cells * self.mesh.cells;
                if disk_only && !disk {
                    continue;
                }
                let weight = h * h * wy;
                let mut energy = 0.;
                if ledger {
                    let s = norm(q);
                    let bonds = [z - 1, z + 1, z + n, z - n].map(|u| {
                        let [x, y] = self.displacement(u);
                        norm([x - q[0], y - q[1]])
                    });
                    let wx = if i == 0 { 1. } else { 2. };
                    energy = wx
                        * wy
                        * (0.5 * h * h * (norm(p) + s * (1. + 0.5 * s * (s - 2.)))
                            + 0.25 * bonds.iter().sum::<f64>());
                    if disk {
                        *column += energy / wx;
                        for k in 0..2 {
                            squared[k] += h * h * wx * wy * q[k] * q[k];
                        }
                    }
                }
                all.add(i, l, weight, energy);
                if disk {
                    inner.add(i, l, weight, energy);
                    max_spin = max_spin.max(l.abs());
                }
            }
        }
        if ![&all, &inner].into_iter().all(|m| {
            [m.first, m.weight, m.spin, m.energy]
                .into_iter()
                .all(f64::is_finite)
        }) {
            return Err("divergent field");
        }
        // Vanishing rotation is a physical outcome. Keep measuring the
        // energy and leave the corresponding length blank.
        let lengths = [&all, &inner].map(|m| (m.weight > 0.).then(|| 2. * h * m.first / m.weight));
        Ok(Row {
            index,
            right: all.spin,
            core: inner.spin,
            lengths,
            max_spin,
            squared,
            valley: ledger.then(|| {
                let max = columns.iter().copied().fold(0., f64::max);
                if max > 0. {
                    columns[0] / max
                } else {
                    1.
                }
            }),
            energy: ledger.then_some([all.energy, inner.energy]),
        })
    }
}

#[derive(Default)]
struct Moment {
    spin: f64,
    first: f64,
    weight: f64,
    energy: f64,
}
impl Moment {
    fn add(&mut self, i: usize, l: f64, area: f64, energy: f64) {
        self.spin += area * l;
        self.weight += area * l * l;
        self.first += i as f64 * (area * l * l);
        self.energy += energy;
    }
}

struct Row {
    index: usize,
    right: f64,
    core: f64,
    lengths: [Option<f64>; 2],
    energy: Option<Plane>,
    max_spin: f64,
    squared: Plane,
    valley: Option<f64>,
}

fn report(mesh: Mesh, rows: &[Row]) {
    let key = |s: &Row| s.core >= 0.;
    println!("cells_per_unit,steps_per_unit,span,time,interval,censored,extremum,q_right,q_right_r10,spin_length,spin_length_r10,energy,energy_r10");
    for (interval, run) in rows.chunk_by(|a, b| key(a) == key(b)).enumerate() {
        let peak = run
            .iter()
            .max_by(|a, b| a.core.abs().total_cmp(&b.core.abs()))
            .unwrap()
            .index;
        let censored = interval == 0 || run.last().unwrap().index + 1 == rows.len();
        for r in run {
            if r.index != peak && r.index != run[0].index && r.energy.is_none() {
                continue;
            }
            let e = r
                .energy
                .map(|[a, b]| format!("{a:.8},{b:.8}"))
                .unwrap_or_else(|| ",".into());
            println!(
                "{},{},{},{:.1},{interval},{censored},{},{:.8},{:.8},{},{},{e}",
                mesh.cells,
                mesh.steps,
                mesh.width,
                r.index as f64 / 2.,
                r.index == peak,
                r.right,
                r.core,
                number(r.lengths[0]),
                number(r.lengths[1])
            );
        }
    }
}

// Optional lab time limit for a cheap prefix of any row of the parameter
// table. Never extend the selected run or silently discard a partial bin.
fn duration(end: usize, interval: usize, limit: Option<&str>) -> Result<usize> {
    let Some(limit) = limit else {
        return Ok(end);
    };
    let t = limit
        .parse::<usize>()
        .map_err(|_| "expected an integer end time")?;
    if t == 0 || t > end || !t.is_multiple_of(interval) {
        return Err("end time must be positive, within the run and on a reporting boundary");
    }
    Ok(t)
}

// Never run an extended calculation by default. Each size is an explicit
// choice so the short comparison works on the developer machine.
pub(super) fn run(name: Option<&str>) -> Result {
    let (mesh, end) = match name {
        None | Some("check") => (Mesh::new(2, 8, 128), 224),
        Some("small") => (Mesh::new(2, 8, 128), 4096),
        Some("medium") => (Mesh::new(2, 8, 256), 4096),
        Some("half-step") => (Mesh::new(2, 16, 256), 1024),
        Some("large") => (Mesh::new(2, 8, 512), 2048),
        Some("wide") => (Mesh::new(2, 8, 1152), 1024),
        Some("fine") => (Mesh::new(3, 12, 736), 672),
        Some("finer") => (Mesh::new(4, 16, 384), 320),
        _ => return Err("choose check, small, medium, half-step, large, wide, fine or finer"),
    };
    let end = duration(end, 8, std::env::args().nth(4).as_deref())?;
    let mut space = Quadrant::born(mesh);
    let mut rows = Vec::new();
    for index in 0..=end * 2 {
        if index > 0 {
            for _ in 0..mesh.steps / 2 {
                space.step();
            }
        }
        rows.push(space.sample(index)?);
    }
    report(mesh, &rows);
    Ok(())
}

#[test]
fn folded_half_steps_reproduce_every_site_including_seam_returns() -> Result {
    use super::{strikes, Law, Pair};
    let mesh = Mesh::new(1, 6, 24);
    let mut branch = Quadrant::born(mesh);
    let mut reference = strikes(mesh, Law::default(), Some(Pair::new(10, 180, -1)))?;
    // Run long enough for the fastest waves to come back across the torus.
    for t in 0..=56 {
        if t > 0 {
            mesh.advance(&mut reference, 1)?;
            for _ in 0..mesh.steps {
                branch.step();
            }
        }
        if t % 8 != 0 {
            continue;
        }
        for (x, y, s) in reference.samples() {
            let z = (y.abs() as usize + 1) * branch.stride + x.abs() as usize + 1;
            let sign = if x < 0. { -1. } else { 1. };
            let [a, b] = branch.displacement(z);
            let [u, v] = branch.velocity(z);
            for (actual, expected) in [
                (sign * a, s.q[0]),
                (b, s.q[1]),
                (sign * u, s.p[0]),
                (v, s.p[1]),
            ] {
                assert!((actual - expected).abs() < 1e-10);
            }
            assert_eq!([s.q[2], s.p[2], s.w, s.rate], [0.; 4]);
        }
        let row = branch.sample(t * 2)?;
        let [e, core] = row.energy.unwrap();
        let field = reference.balance_in(|x, y| x * x + y * y <= 100.);
        assert!((e - reference.balance().energy()).abs() < 1e-9);
        assert!((core - field.energy()).abs() < 1e-9);
        assert!(
            (row.core
                - reference
                    .balance_in(|x, y| x > 0. && x * x + y * y <= 100.)
                    .spin)
                .abs()
                < 1e-9
        );
    }
    Ok(())
}

#[test]
fn a_purely_oscillating_field_can_lose_both_marks_without_losing_its_energy() -> Result {
    let mut q = Quadrant::born(Mesh::new(1, 6, 24));
    for v in q.now.iter_mut().chain(&mut q.old) {
        v[0] = 0.;
    }
    for _ in 0..48 {
        q.step();
    }
    let row = q.sample(16)?;
    assert_eq!(row.lengths, [None; 2]);
    assert_eq!(row.core, 0.);
    assert!(row.energy.unwrap()[1] > 0.);
    Ok(())
}

#[test]
fn a_preview_can_only_shorten_a_run_on_a_complete_interval() -> Result {
    assert_eq!(duration(1024, 128, None)?, 1024);
    assert_eq!(duration(1024, 128, Some("256"))?, 256);
    for invalid in ["-", "0", "512.5", "511", "2048"] {
        assert!(duration(1024, 128, Some(invalid)).is_err());
    }
    Ok(())
}
