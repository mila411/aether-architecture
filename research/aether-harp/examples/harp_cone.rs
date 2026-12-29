#![forbid(unsafe_code)]
//! The only inputs here are preparations. No stored drive is played back.
//! Check the support of the actual kicks with invariant characteristic labels.
use aether_harp::{lab::Lab, Harp, Instrument, Intervention, Setup, Spring, Sum};
use std::{env, f64::consts::TAU, fmt::Write, fs, path::Path};

const HEADER: &str = concat!(
    "case,n,gear,y,omega,d,bias,branch,pre,first_j,last_near,first_return,",
    "gap,second_j,post,first_hits,gap_hits,first_peak,gap_peak,self_peak,",
    "initial_error,free_mirror,ray_error,speed_error,eligible,",
    "u_error,j_error,drive_error,work_error,q_error,p_error,unequal,",
    "first_work,second_work,at16,carried,at24,both_error,split_error,",
    "energy_error,momentum_error,work_balance\n"
);

// At tick t the two labels of a site are k-t and k+t modulo 16n.
// A kick changes both passing labels by -j in the front-minus-back field.
// Keep multiplicities separately, so exact cancellation cannot hide arrival.
#[derive(Clone, Copy, Default)]
struct Ray {
    seed: f64,
    first: f64,
    gap: f64,
    later: f64,
    first_hits: u64,
    gap_hits: u64,
}

impl Ray {
    fn velocity(self) -> f64 {
        self.seed + self.first + self.gap + self.later
    }

    fn kick(&mut self, t: usize, n: usize, j: f64) {
        if t < 15 * n {
            self.first -= j;
            self.first_hits += 1;
        } else if t < 19 * n {
            self.gap -= j;
            self.gap_hits += 1;
        } else {
            self.later -= j;
        }
    }
}

fn labels(k: usize, t: usize, n: usize) -> [usize; 2] {
    let age = t - 11 * n;
    [(k + 16 * n - age) % (16 * n), (k + age) % (16 * n)]
}

fn waves(world: &Harp, k: usize) -> [f64; 2] {
    let [front, back] = world.skins();
    let ((r, l), (s, m)) = (front.waves(), back.waves());
    [r[k] - s[k], l[k] - m[k]]
}

#[derive(Clone, Default)]
struct Probe {
    rays: Vec<[Ray; 2]>,
    pre: usize,
    first_j: usize,
    last_near: i64,
    first_return: i64,
    gap: usize,
    second_j: usize,
    post: usize,
    first_hits: u64,
    gap_hits: u64,
    first_peak: f64,
    gap_peak: f64,
    self_peak: f64,
    initial_error: f64,
    free_mirror: f64,
    ray_error: f64,
    speed_error: f64,
    mismatch: [f64; 6],
    unequal: usize,
    work: [Sum; 2],
}

impl Probe {
    fn start(actual: &mut Lab, bare: &mut Lab) -> Self {
        let n = actual.world().setup().n;
        let mut probe = Self {
            last_near: -1,
            first_return: -1,
            ..Self::default()
        };
        while actual.tick < 11 * n {
            for e in actual.step().cells {
                probe.pre += usize::from(e.j != 0. || e.drive != 0.);
            }
        }
        // From this cut on there can be no new pressure in either world.
        assert_eq!(actual.audit().light(), 0.);
        assert_eq!(bare.through(11 * n).light(), 0.);
        for k in 0..16 * n {
            let initial = waves(actual.world(), k);
            let free = waves(bare.world(), k);
            for (x, y) in initial.into_iter().zip(free) {
                probe.initial_error = probe.initial_error.max((x - y).abs());
            }
            probe.rays.push(initial.map(|seed| Ray {
                seed,
                ..Ray::default()
            }));
        }
        probe
    }

    // Check the full ring at the cuts, including waves absent from the strip.
    fn check_ring(&mut self, lab: &Lab) {
        let n = lab.world().setup().n;
        for k in 0..16 * n {
            let idx = labels(k, lab.tick, n);
            for (side, v) in waves(lab.world(), k).into_iter().enumerate() {
                let ray = self.rays[idx[side]][side];
                self.ray_error = self.ray_error.max((ray.velocity() - v).abs());
                self.first_peak = self.first_peak.max(ray.first.abs());
            }
        }
        assert!(self.ray_error < 1e-10);
    }

    fn step(&mut self, lab: &mut Lab, first: &mut Vec<[f64; 6]>) {
        let t = lab.tick;
        let n = lab.world().setup().n;
        let early = t < 15 * n;
        let late = (19 * n..23 * n).contains(&t);
        // The dark strip is disjoint from both optical contacts.
        let speeds: Vec<_> = (0..2 * n).map(|i| lab.world().local_speed(i)).collect();
        let update = lab.step();
        for (i, e) in update.cells.iter().enumerate() {
            let [r, l] = labels(7 * n + i, t, n);
            let (right, left) = (self.rays[r][0], self.rays[l][1]);
            let u = speeds[i];
            self.speed_error = self
                .speed_error
                .max((right.velocity() + left.velocity() - u).abs());
            let x = lab.world().pairs()[i];
            let sample = [u, e.j, e.drive, e.work, x.q, x.p];
            if early {
                first.push(sample);
                self.work[0].add(e.work / n as f64);
                if e.j != 0. {
                    self.first_j += 1;
                    // The farther edge is max(i,2n-1-i) steps away. The
                    // earliest return in either direction takes 16n minus that.
                    let distance = i.max(2 * n - 1 - i);
                    self.last_near = self.last_near.max((t + distance) as i64);
                    let back = (t + 16 * n - distance) as i64;
                    if self.first_return < 0 || back < self.first_return {
                        self.first_return = back;
                    }
                }
            } else if late {
                self.second_j += usize::from(e.j != 0.);
                self.work[1].add(e.work / n as f64);
                self.first_hits += right.first_hits + left.first_hits;
                self.gap_hits += right.gap_hits + left.gap_hits;
                self.gap_peak = self.gap_peak.max(right.gap.abs()).max(left.gap.abs());
                self.self_peak = self.self_peak.max(right.later.abs()).max(left.later.abs());
                // Compare the unforced continuation at both sites first.
                let j = 2 * n - 1 - i;
                let [a, b] = labels(7 * n + j, t - 8 * n, n);
                self.free_mirror = self
                    .free_mirror
                    .max((self.rays[a][0].seed - left.seed).abs())
                    .max((self.rays[b][1].seed - right.seed).abs());
                let old = first[(t - 19 * n) * 2 * n + j];
                let mut different = false;
                for ((max, x), y) in self.mismatch.iter_mut().zip(sample).zip(old) {
                    *max = max.max((x - y).abs());
                    different |= x.to_bits() != y.to_bits();
                }
                self.unequal += usize::from(different);
            } else if e.drive != 0. || e.j != 0. {
                if t < 19 * n {
                    self.gap += 1;
                } else {
                    self.post += 1;
                }
            }
            if e.j != 0. {
                self.rays[r][0].kick(t, n, e.j);
                self.rays[l][1].kick(t, n, e.j);
            }
        }
    }

    fn eligible(&self) -> bool {
        self.pre == 0
            && self.first_j > 0
            && self.gap == 0
            && self.initial_error == 0.
            && self.free_mirror == 0.
            && self.first_hits == 0
    }

    fn record(
        &self,
        rows: &mut String,
        run: &mut Lab,
        cut: f64,
        name: &str,
        branch: &str,
        symmetry: [f64; 2],
    ) {
        let end = run.audit().receiver;
        let s = run.world().setup();
        let d = match s.load.spring {
            Spring::Wells { d, .. } => d,
            _ => 0.,
        };
        assert!(self.speed_error < 1e-10 && self.first_hits == 0);
        if self.first_j > 0 {
            assert!(self.last_near < (19 * s.n) as i64 && self.first_return >= (23 * s.n) as i64);
        }
        write!(
            rows,
            "{name},{},{},{},{:.16e},{d:.16e},{},{branch}",
            s.n,
            s.load.gear,
            s.load.yield_speed,
            s.load.omega(),
            s.bias.unwrap_or(0.)
        )
        .unwrap();
        for count in [
            self.pre as i64,
            self.first_j as i64,
            self.last_near,
            self.first_return,
            self.gap as i64,
            self.second_j as i64,
            self.post as i64,
            self.first_hits as i64,
            self.gap_hits as i64,
        ] {
            write!(rows, ",{count}").unwrap();
        }
        for y in [
            self.first_peak,
            self.gap_peak,
            self.self_peak,
            self.initial_error,
            self.free_mirror,
            self.ray_error,
            self.speed_error,
        ] {
            write!(rows, ",{y:.16e}").unwrap();
        }
        write!(rows, ",{}", self.eligible() as u8).unwrap();
        for y in self.mismatch {
            write!(rows, ",{y:.16e}").unwrap();
        }
        write!(rows, ",{}", self.unequal).unwrap();
        for y in [
            self.work[0].get(),
            self.work[1].get(),
            cut,
            run.carried.get(),
            end,
            symmetry[0],
            symmetry[1],
            run.balance_error,
            run.momentum_error,
            run.work_error,
        ] {
            write!(rows, ",{y:.16e}").unwrap();
        }
        rows.push('\n');
    }
}

// At zero yield the dark harmonic system is linear. Two copies with
// opposite initial recipient states sum to twice the replacement copy.
fn defect(a: &Lab, b: &Lab, replaced: &Lab) -> f64 {
    let mut err = 0_f64;
    for ((x, y), z) in a
        .world()
        .pairs()
        .iter()
        .zip(b.world().pairs())
        .zip(replaced.world().pairs())
    {
        err = err
            .max((x.p + y.p - 2. * z.p).abs())
            .max((x.q + y.q - 2. * z.q).abs());
    }
    err
}

fn run(rows: &mut String, name: &str, setup: Setup) {
    let n = setup.n;
    let mut bare = Lab::new(Setup {
        load: Instrument {
            gear: 0.,
            ..setup.load
        },
        ..setup
    });
    let mut keep = Lab::new(setup);
    let mut k = Probe::start(&mut keep, &mut bare);
    let mut samples = Vec::with_capacity(8 * n * n);
    while keep.tick < 16 * n {
        k.step(&mut keep, &mut samples);
    }
    assert_eq!(samples.len(), 8 * n * n);
    k.check_ring(&keep);
    let cost = keep.audit().receiver;
    let mut replaced = keep.branch(Intervention::Replace);
    let mut fresh = k.clone();
    let harmonic = matches!(setup.load.spring, Spring::Harmonic { .. });
    let mut turns = harmonic.then(|| {
        [
            Intervention::ReverseBoth,
            Intervention::ReverseQ,
            Intervention::ReverseP,
        ]
        .map(|mode| keep.branch(mode))
    });
    let mut errors = if harmonic { [0_f64; 2] } else { [-1.; 2] };
    while keep.tick < 24 * n {
        k.step(&mut keep, &mut samples);
        fresh.step(&mut replaced, &mut samples);
        if let Some([both, q, p]) = &mut turns {
            both.step();
            q.step();
            p.step();
            errors[0] = errors[0].max(defect(&keep, both, &replaced));
            errors[1] = errors[1].max(defect(q, p, &replaced));
        }
        if [19 * n, 23 * n, 24 * n].contains(&keep.tick) {
            k.check_ring(&keep);
            fresh.check_ring(&replaced);
        }
    }
    if let Some(mut branches) = turns {
        for b in &mut branches {
            b.audit();
        }
        if setup.load.yield_speed == 0. {
            assert!(errors[0] < 1e-10 && errors[1] < 1e-10);
        }
    }
    k.record(rows, &mut keep, cost, name, "keep", errors);
    fresh.record(rows, &mut replaced, cost, name, "replace", errors);
}

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (dir, sample) = match args.as_slice() {
        [dir] => (dir, false),
        [dir, flag] if flag == "--sample" => (dir, true),
        _ => panic!("usage: harp_cone NEW_DIRECTORY [--sample]"),
    };
    let path = Path::new(dir);
    assert!(!path.exists(), "choose a fresh output directory");
    let mut rows = String::from(HEADER);
    for n in [16, 32, 64, 128] {
        for gear in [1., 4.] {
            let spring = |period| Spring::Harmonic {
                omega: TAU / period,
            };
            let omega = 14. / 16.;
            let wells = |width| Spring::Wells {
                d: width / (2000. * omega),
                omega,
            };
            for (name, kind, y, bias) in [
                ("eight", spring(8.), 0.125, None),
                ("sixteen", spring(16.), 0.125, None),
                ("well22", wells(22.), 0.125, None),
                ("well40", wells(40.), 0.125, None),
                ("biased", spring(16.), 0.125, Some(0.01)),
                ("low", spring(16.), 0.03125, None),
                ("linear", spring(16.), 0., None),
            ] {
                if sample
                    && (n != 16 || gear != 1. || !matches!(name, "sixteen" | "well22" | "linear"))
                {
                    continue;
                }
                let load = Instrument {
                    gear,
                    mu: 1.,
                    yield_speed: y,
                    spring: kind,
                };
                run(
                    &mut rows,
                    name,
                    Setup {
                        n,
                        load,
                        bias,
                        ..Setup::default()
                    },
                );
            }
        }
    }
    assert!(rows
        .lines()
        .all(|line| line.split(',').count() == HEADER.split(',').count()));
    fs::create_dir(path).unwrap();
    fs::write(path.join("cone.csv"), rows).unwrap();
}
