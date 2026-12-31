#![forbid(unsafe_code)]
//! Look at a fixed-energy chamber without inserting either writer.
#[path = "angles/mod.rs"]
mod angles;
mod common;
use aether_murmur::{
    lab::{dot, max_error, sign, Blank, Draw, Watch},
    shell::{entries, tail},
    Chamber, Material, State, HAND, TIP,
};
use angles::Pair;
use common::Run;
use std::fmt::Write;

const COUNT: usize = 16_384;
const LEVELS: [f64; 4] = [0.75, 1., 1.25, 1.5];
const SPAN: usize = 128;
const FREQ: usize = 4;
const APPOINTMENT: usize = 10;

#[derive(Default, Clone, Copy)]
struct Count {
    first: usize,
    instant: usize,
    onsets: usize,
    max: f64,
    before: i8,
}
impl Count {
    fn add(&mut self, a: f64, level: f64, j: usize) {
        self.max = self.max.max(a.abs());
        let s = sign(a, level);
        if s != 0 {
            if self.before != s {
                self.onsets += 1;
            }
            if self.first == 0 {
                self.first = j + 1;
            }
            if j == APPOINTMENT * FREQ {
                self.instant = 1;
            }
        }
        self.before = s;
    }
}
#[derive(Default)]
struct Sum {
    now: [usize; 2],
    any: [usize; 2],
    count: [usize; 2],
    both: usize,
    hit: [usize; 4],
    quiet: [usize; 2],
    twice: [usize; 2],
    start: [usize; 2],
    start_then: [usize; 2],
    first_seed: [Option<usize>; 2],
    first_twice: [Option<usize>; 2],
    first_quiet: [Option<usize>; 2],
    power: [f64; 2],
}
impl Sum {
    fn add(&mut self, seed: usize, records: &[[f64; 4]], factor: f64, h: f64) {
        let mut count = [Count::default(); 2];
        let mut watch = [Watch::default(); 2];
        for (j, point) in records.iter().enumerate() {
            for i in 0..2 {
                let x = factor * point[2 * i];
                count[i].add(x, h, j);
                watch[i].update(j, x / h, factor * point[2 * i + 1] / h);
            }
        }
        let now = records[FREQ * APPOINTMENT];
        self.both += usize::from(now[0] * factor >= h && now[2] * factor >= h);
        for (k, window) in [8, 32, 64, 128].into_iter().enumerate() {
            self.hit[k] += usize::from(count[1].first != 0 && count[1].first <= window * FREQ + 1);
        }
        for i in 0..2 {
            let c = count[i];
            self.power[i] += (factor * now[2 * i]).powi(2);
            self.now[i] += c.instant;
            self.count[i] += c.onsets;
            self.quiet[i] += usize::from(watch[i].quiet.is_some());
            let start =
                (records[0][2 * i].powi(2) + records[0][2 * i + 1].powi(2)) * factor * factor
                    <= 0.01 * h * h;
            if start {
                self.start[i] += 1;
            }
            if c.first != 0 {
                self.any[i] += 1;
                self.first_seed[i].get_or_insert(seed);
                if start {
                    self.start_then[i] += 1;
                    self.first_quiet[i].get_or_insert(seed);
                }
            }
            if watch[i].again.is_some() {
                self.twice[i] += 1;
                self.first_twice[i].get_or_insert(seed);
            }
        }
    }
}

fn rows(w: &Chamber) -> Vec<[State; 4]> {
    let mut a = [HAND, HAND + 1, TIP, TIP + 1].map(|i| w.unit(i));
    let mut rows = Vec::new();
    for tick in 0..=SPAN * w.rate() {
        if tick > 0 {
            for r in &mut a {
                w.back(r);
            }
        }
        if tick % (w.rate() / FREQ) == 0 {
            rows.push(a.clone());
        }
    }
    rows
}
fn response(rows: &[[State; 4]], x: &State) -> Vec<[f64; 4]> {
    rows.iter()
        .map(|r| r.each_ref().map(|a| dot(a.values(), x.values())))
        .collect()
}

fn trace(
    out: &mut String,
    w: &Chamber,
    case: &str,
    seed: i64,
    e: f64,
    mut x: State,
    rows: &[[State; 4]],
) {
    assert!((x.energy() - e).abs() < 1e-9);
    let readings = response(rows, &x);
    let first = x.clone();
    for (j, a) in readings.iter().enumerate() {
        if j > 0 {
            w.run(&mut x, w.rate() / FREQ);
        }
        let y = w.read(&x).samples();
        let err = a
            .iter()
            .zip(y)
            .map(|(v, b)| (v - b).abs())
            .fold(0., f64::max);
        assert!(err < 1e-10 && (x.energy() - e).abs() < 1e-10);
        if j <= 24 * FREQ || j % 2 == 0 {
            writeln!(
                out,
                "{case},{seed},{:.2},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{err:.6e}",
                j as f64 / FREQ as f64,
                y[0],
                y[1],
                y[2],
                y[3],
                x.energy(),
                w.heat(&x)
            )
            .unwrap();
        }
    }
    for _ in 0..SPAN * w.rate() {
        w.back(&mut x);
    }
    assert!(max_error(&x, &first) < 1e-10);
}
fn main() {
    let run = Run::start();
    let w = Chamber::new(Material::default(), 32, false).unwrap();
    let n = if run.small { 16 } else { COUNT };
    let r = rows(&w);
    let mut past = w.pair(1, 1);
    w.run(&mut past, 32 * w.rate());
    w.rest(&mut past);
    let retained = past.energy();
    let mut paths = String::from("case,seed,time,hand,p_b,tip,p_tip,energy,bath,error\n");
    let mut chances =
        String::from("ensemble,d,time,energy,h_gain,l_gain,rho,h_tail,l_tail,both,old_h,old_l\n");
    let mut counts=String::from("ensemble,d,energy,level,n,sensor,now,both,any,entries,quiet,again,quiet_start,then,mean_square,first_seed,again_seed,quiet_seed,l8,l32,l64,l128\n");
    let mut upper = String::from(
        "rate,swapped,energy,level,sensor,dt,initial,angle,one_entry,expected,bound,press_bound\n",
    );
    let mut comparisons =
        String::from("ensemble,seed,kind,h_mark,l_mark,h_sign,l_sign,h_now,l_now,history_end\n");
    let record = response(&r, &past);
    trace(&mut paths, &w, "written", -1, retained, past.clone(), &r);
    for kind in [Blank::Whole, Blank::Seated, Blank::Bath] {
        let d = w.dimension(kind);
        for (j, p) in r.iter().enumerate() {
            if j % 2 != 0 && j > 48 {
                continue;
            }
            let pair = Pair::new(&w, kind, p);
            let [a, b] = [0, 2].map(|i| w.gain(&p[i], kind));
            let rho = pair.as_ref().map_or(0., |q| q.theta.cos());
            let joint = pair.as_ref().map_or(0., |q| q.joint(retained, 1.));
            let point = record[j];
            writeln!(chances,"{kind:?},{d},{:.2},{retained:.12},{a:.12},{b:.12},{rho:.12},{:.12e},{:.12e},{joint:.12e},{:.12},{:.12}",j as f64/FREQ as f64,
                tail(d,retained,a,1.),tail(d,retained,b,1.),point[0],point[2]).unwrap();
        }
        let pair = Pair::new(&w, kind, &r[FREQ * APPOINTMENT]).unwrap();
        let mut best = 0;
        let mut closest = None;
        // Biased illustrations. Match the two signs at time 10, then
        // compare their entire ternary prefixes. Keep the misses.
        for seed in 0..if run.small { 4 } else { 512 } {
            let z = pair.draw(&w, &mut Draw::new(seed), retained, 1.);
            let y = response(&r[..=FREQ * APPOINTMENT], &z);
            let now = y.last().unwrap();
            assert!(now[0] >= 1. && now[2] >= 1.);
            let first = |i: usize| y.iter().position(|p| p[i].abs() >= 1.).unwrap();
            let a = first(0);
            let b = first(2);
            let same = y
                .iter()
                .zip(&record)
                .take_while(|(p, q)| [0, 2].into_iter().all(|i| sign(p[i], 1.) == sign(q[i], 1.)))
                .count();
            writeln!(
                comparisons,
                "{kind:?},{seed},conditioned,{a},{b},{},{},{:.12},{:.12},{same}",
                sign(y[a][0], 1.),
                sign(y[b][2], 1.),
                now[0],
                now[2]
            )
            .unwrap();
            if seed == 0 {
                trace(
                    &mut paths,
                    &w,
                    &format!("{kind:?}_both"),
                    0,
                    retained,
                    z.clone(),
                    &r,
                );
            }
            if same > best {
                best = same;
                closest = Some((seed, z));
            }
        }
        if let Some((seed, z)) = closest {
            trace(
                &mut paths,
                &w,
                &format!("{kind:?}_longest"),
                seed as i64,
                retained,
                z,
                &r,
            );
        }
        let mut sums: [Sum; 8] = std::array::from_fn(|_| Sum::default());
        for seed in 0..n {
            let x = w.sample(kind, seed as u64, retained);
            let y = response(&r, &x);
            for (i, s) in sums.iter_mut().enumerate() {
                let factor = if i < 4 { 1. } else { (20. / retained).sqrt() };
                s.add(seed, &y, factor, LEVELS[i % 4]);
            }
        }
        for (i, s) in sums.iter().enumerate() {
            let level = LEVELS[i % 4];
            let e = if i < 4 { retained } else { 20. };
            let ix = |v: Option<usize>| v.map_or(-1, |i| i as i64);
            for (j, label) in ["hand", "load"].into_iter().enumerate() {
                let [a, b, c, d4] = s.hit;
                writeln!(counts,"{kind:?},{d},{e:.12},{level},{n},{label},{},{},{},{},{},{},{},{},{:.12},{},{},{},{a},{b},{c},{d4}",
                    s.now[j],s.both,s.any[j],s.count[j],s.quiet[j],s.twice[j],s.start[j],s.start_then[j],s.power[j]/n as f64,ix(s.first_seed[j]),ix(s.first_twice[j]),ix(s.first_quiet[j])).unwrap();
                if i == 1 {
                    for (tag, seed) in [
                        ("first", s.first_seed[j]),
                        ("repeat", s.first_twice[j]),
                        ("rest", s.first_quiet[j]),
                    ] {
                        if let Some(seed) = seed {
                            let z = w.sample(kind, seed as u64, e);
                            trace(
                                &mut paths,
                                &w,
                                &format!("{kind:?}_{label}_{tag}"),
                                seed as i64,
                                e,
                                z,
                                &r,
                            );
                        }
                    }
                }
            }
        }
    }
    for rate in [8, 16, 32, 64, 128, 256] {
        if run.small && rate != 32 {
            continue;
        }
        for swap in [false, true] {
            let w = Chamber::new(Material::default(), rate, swap).unwrap();
            let d = w.size();
            for (sensor, index) in [("hand", HAND), ("load", TIP)] {
                for freq in [FREQ, rate] {
                    let mut z = w.unit(index);
                    w.run(&mut z, rate / freq);
                    let angle = z.values()[index].clamp(-1., 1.).acos();
                    for e in [retained, 20.] {
                        for h in LEVELS {
                            let p = tail(d, e, 1., h);
                            let entry = entries(d, e, h, angle);
                            let expectation = p + (freq * SPAN) as f64 * entry;
                            let contact = if index == TIP {
                                p + (rate * SPAN) as f64
                                    * w.tip_angles()
                                        .map(|a| entries(d, e, h, a))
                                        .iter()
                                        .sum::<f64>()
                            } else {
                                -1.
                            };
                            writeln!(upper,"{rate},{swap},{e:.12},{h},{sensor},{:.12},{p:.15e},{angle:.15e},{entry:.15e},{expectation:.15e},{:.15e},{contact:.15e}",
                                1./freq as f64,expectation.min(1.)).unwrap();
                        }
                    }
                }
            }
        }
    }
    run.write("chances", chances);
    run.write("survey", counts);
    run.write("episodes", paths);
    run.write("matches", comparisons);
    run.write("bounds", upper);
}
