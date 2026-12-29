#![forbid(unsafe_code)]
//! Check a display of two mechanical spins against four stop histories.
//! The bench controls history. Neither wheel receives a date or a label.
#[path = "../src/split.rs"]
mod split;
use aether_harp::{
    lab::{Control, Lab},
    rig::{duet_signal, early_signal, prepare},
    Intervention, Reading, Setup, Spring, Sum,
};
use split::{Wheels, LOWER, UPPER};
use std::{env, fmt::Write, fs, path::PathBuf};

fn set(t: &mut usize, k: usize, condition: bool) {
    if *t == 0 && condition {
        *t = k;
    }
}

#[derive(Default, Clone, Copy)]
struct Test {
    trip: usize,
    accepted: Wheels,
    power: f64,
    best: usize,
    state: Wheels,
    intensity: f64,
    distance: f64,
}
impl Test {
    fn check(&mut self, k: usize, w: Wheels, flux: f64, level: bool) {
        if let Some(x) = w.measure(flux, level).unwrap() {
            let margin = (x - LOWER).min(UPPER - x);
            if self.best == 0 || margin > self.distance {
                self.best = k;
                self.state = w;
                self.intensity = flux;
                self.distance = margin;
            }
        }
        if self.trip == 0 && w.accepts(flux, level).unwrap() {
            self.trip = k;
            self.accepted = w;
            self.power = flux;
        }
    }
    fn save(&self, table: &mut String) {
        let e = self.accepted;
        write!(
            table,
            ",{},{:.16e},{:.16e},{:.16e},{:.16e}",
            self.trip, e.axial, e.reference, e.moving, self.power
        )
        .unwrap();
        let a = self.state;
        write!(
            table,
            ",{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
            self.best, a.axial, a.reference, a.moving, self.intensity, self.distance
        )
        .unwrap()
    }
}

#[derive(Clone)]
struct World {
    lab: Lab,
    w: Wheels,
    most_error: f64,
    cost_error: f64,
    first: usize,
    release: usize,
    again: usize,
    reaction: usize,
    changed: usize,
    split: usize,
    old: usize,
    early: usize,
    test: [Test; 2],
}
impl World {
    fn start(s: Setup) -> Self {
        let lab = Lab::new(s);
        let w = Wheels::launch(lab.world().lamp());
        Self {
            lab,
            w,
            most_error: 0.,
            cost_error: 0.,
            first: 0,
            release: 0,
            again: 0,
            reaction: 0,
            changed: 0,
            split: 0,
            old: 0,
            early: 0,
            test: Default::default(),
        }
    }
    fn step(&mut self, bare: Option<&Reading>) -> Reading {
        let step = self.lab.step();
        let k = self.lab.tick;
        let w = self.lab.world();
        let s = w.setup();
        let q = w.pairs().iter().any(|x| s.load.pad_density(x.q) > 0.);
        set(&mut self.first, k, q);
        set(&mut self.release, k, self.first > 0 && !q);
        set(&mut self.again, k, self.release > 0 && q);
        let power = self.w.receive(&step, s.n).unwrap();
        self.most_error = self.most_error.max(self.w.check(w.lamp()));
        self.cost_error = self.cost_error.max((self.w.dose() - s.dose).abs());
        set(&mut self.split, k, self.w.moving > 0.);
        if power > 0. {
            for (i, v) in self.test.iter_mut().enumerate() {
                v.check(k, self.w, power, i == 1);
            }
            set(&mut self.old, k, duet_signal(w.lamp().spin, power));
            set(&mut self.early, k, early_signal(w.lamp().spin, power));
        }
        if let Some(b) = bare {
            set(
                &mut self.reaction,
                k,
                step.cells.iter().zip(&b.cells).any(|(x, y)| x.j != y.j),
            );
            set(&mut self.changed, k, power != b.absorbed_power(s.n));
        }
        if k % s.n == 0 {
            self.lab.audit();
        }
        step
    }
    fn save(mut self, table: &mut String, case: &str, key: &str) {
        let s = self.lab.world().setup();
        let inv = self.lab.audit();
        let a = self.w;
        write!(
            table,
            "{case},{},{key},{},{},{},{},{},{},{},{},{}",
            s.n,
            self.first,
            self.release,
            self.again,
            self.reaction,
            self.changed,
            self.split,
            self.old,
            self.early,
            self.lab.tick
        )
        .unwrap();
        for v in self.test {
            v.save(table)
        }
        for v in [
            inv.light(),
            a.axial,
            a.reference,
            a.moving,
            self.most_error,
            self.cost_error,
            self.lab.balance_error,
            self.lab.momentum_error,
            self.lab.work_error,
            self.lab.unresolved.get(),
        ] {
            write!(table, ",{v:.16e}").unwrap();
        }
        table.push('\n')
    }
}

fn isolated(mut x: Lab, cut: usize, clearance: f64) -> f64 {
    let s = x.world().setup();
    let mut max = 0_f64;
    while x.tick < cut {
        x.step();
        for p in x.world().pairs() {
            max = max.max(p.q);
        }
    }
    x.audit();
    // A free continuation of a still slack pair could also get there.
    if max < clearance {
        for p in x.world().pairs() {
            max = max.max(p.q.hypot(p.p / (s.load.mu * s.load.omega())));
        }
    }
    max
}

fn test(case: &str, s: Setup, bench: &mut String, rows: &mut String) {
    let n = s.n;
    let Spring::Guarded { omega, gap, pad } = s.load.spring else {
        unreachable!()
    };
    let mut base = s;
    base.load.spring = Spring::Harmonic { omega };
    let mut bare = World::start(base);
    let mut live = World::start(s);
    let mut once: Option<World> = None;
    let mut late: Option<World> = None;
    let (mut lift, mut fit) = (0, 0);
    let mut before = Vec::new();
    let mut local = vec![Sum::default(); 2 * n];
    let (mut a, mut b, mut first, mut next, mut restricted, mut fresh) = (0., 0., 0., 0., 0., 0.);
    let mut drives = 0;
    let mut intervals = [0; 4];
    for k in 1..=48 * n {
        let b0 = bare.step(None);
        let x = live.step(Some(&b0));
        for extra in [&mut once, &mut late].into_iter().flatten() {
            extra.step(Some(&b0));
        }
        if k == 6 * n {
            let l = &live.lab;
            before = l.world().pairs().to_vec();
            restricted = isolated(l.branch(Intervention::Disconnect), 10 * n, gap);
            fresh = isolated(l.branch(Intervention::Replace), 10 * n, gap);
            a = l.world().receiver_energy();
        }
        if k > 6 * n && k <= 10 * n {
            for (acc, e) in local.iter_mut().zip(&x.cells) {
                acc.add(e.work);
            }
            if live.first == k {
                let i = live
                    .lab
                    .world()
                    .pairs()
                    .iter()
                    .position(|v| v.q > gap)
                    .unwrap();
                first = s.load.density(before[i]);
                next = local[i].get();
            }
            if k == 10 * n {
                b = live.lab.world().receiver_energy() - a;
                drives = live.lab.contacts.len();
                for (i, e) in live.lab.contacts.iter().take(2).enumerate() {
                    intervals[i * 2] = e.start;
                    intervals[i * 2 + 1] = e.end;
                }
            }
        }
        if k == live.release {
            lift = k;
            once = Some(World {
                lab: live.lab.control(Control::Lift).unwrap(),
                ..live.clone()
            });
        }
        if late.is_none()
            && lift > 0
            && live.again == 0
            && live.lab.world().pairs().iter().all(|p| p.q <= gap)
            && bare.lab.world().pairs().iter().all(|p| p.q <= gap)
        {
            fit = k;
            late = Some(World {
                lab: bare.lab.fit_slack_stop(gap, pad).unwrap(),
                ..bare.clone()
            });
        }
    }
    let [u, v, y, z] = intervals;
    let valid = drives == 2
        && v < 6 * n
        && y > 6 * n
        && z < 10 * n
        && a > 0.
        && b > 0.
        && first > 0.
        && next > 0.
        && live.first > y
        && live.first <= z
        && restricted < gap
        && fresh < gap;
    let passes = |i: usize| {
        let (Some(once), Some(late)) = (&once, &late) else {
            return false;
        };
        valid
            && fit > 10 * n
            && late.first > 10 * n
            && [once, late, &live, &bare]
                .iter()
                .all(|x| x.lab.world().inventory().light() == 0.)
            && [&live, once].iter().all(|x| {
                x.reaction >= x.first && x.changed > x.reaction && x.test[i].trip >= x.changed
            })
            && bare.test[i].trip == 0
            && late.test[i].trip == 0
    };
    let opening = s.gap.unwrap().0;
    writeln!(bench,"{case},{n},{},{},{opening},{drives},{u},{v},{y},{z},{a:.16e},{b:.16e},{first:.16e},{next:.16e},{restricted:.16e},{fresh:.16e},{lift},{fit},{},{},{}",s.dose,s.tap,u8::from(valid),u8::from(passes(0)),u8::from(passes(1))).unwrap();
    live.save(rows, case, "live");
    bare.save(rows, case, "bare");
    if let Some(x) = once {
        x.save(rows, case, "once");
    }
    if let Some(x) = late {
        x.save(rows, case, "late");
    }
}

fn main() {
    let mut a = env::args_os().skip(1);
    let arg = a.next().expect("harp_split [--sample] NEW_DIRECTORY");
    let small = arg == "--sample";
    let dir = PathBuf::from(if small { a.next().unwrap() } else { arg });
    assert!(a.next().is_none());
    fs::create_dir(&dir).unwrap();
    let mut bench=String::from("case,n,dose,tap,opening,drives,start1,end1,start2,end2,w1,w2,h1,h2,disconnect,replace,lift,fit,both,compare,level\n");
    let mut rows=String::from("case,n,branch,first,release,again,reaction,changed,split,primary,early,cut,compare,ax1,ref1,mov1,flux1,k1,p1,r1,t1,i1,margin1,level,ax2,ref2,mov2,flux2,k2,p2,r2,t2,i2,margin2,light,axial,reference,moving,energy_error,dose_error,balance,momentum,work_error,unresolved\n");
    for n in (8..=256).step_by(8) {
        if small && n != 64 {
            continue;
        }
        let s = prepare("duet", n).unwrap();
        test("base", s, &mut bench, &mut rows);
        if small || !matches!(n, 32 | 64 | 128) {
            continue;
        }
        test(
            "narrow",
            Setup {
                gap: Some((0.012, 0.002)),
                ..s
            },
            &mut bench,
            &mut rows,
        );
        for (j, ratio) in [0.99, 0.999, 0.9999, 1.0001, 1.001, 1.01]
            .into_iter()
            .enumerate()
        {
            test(
                &format!("dose{j}"),
                Setup {
                    dose: s.dose * ratio,
                    ..s
                },
                &mut bench,
                &mut rows,
            );
            test(
                &format!("tap{j}"),
                Setup {
                    tap: s.tap * ratio,
                    ..s
                },
                &mut bench,
                &mut rows,
            );
        }
    }
    fs::write(dir.join("split.csv"), bench).unwrap();
    fs::write(dir.join("wheels.csv"), rows).unwrap();
}
