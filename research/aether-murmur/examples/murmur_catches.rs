#![forbid(unsafe_code)]
//! Responding to a rare fluctuation costs just as much as responding
//! to a writer. Screen all free substeps, then attach the actual masses.
#[path = "angles/mod.rs"]
mod angles;
mod common;
use aether_murmur::{
    lab::{dot, Blank, Draw},
    output::{Hardware, Machine},
    Chamber, Material, State, TIP,
};
use angles::Pair;
use common::Run;
use std::fmt::Write;
const GAP: f64 = 1.5;
const AGE: usize = 128;
const STRIDE: usize = 8;

/// Bound every free reading between two recorded samples by the
/// larger absolute endpoint plus the chord residual times the radius.
fn screen(w: &Chamber, e: f64) -> (Vec<State>, f64) {
    let a = w.unit(TIP);
    let mut b = a.clone();
    for _ in 0..STRIDE {
        w.back(&mut b);
    }
    let v: Vec<_> = b
        .values()
        .iter()
        .zip(a.values())
        .map(|(x, y)| x - y)
        .collect();
    let mut miss = 0_f64;
    let mut short = w.tip_rows();
    for _ in 0..STRIDE {
        for row in &mut short {
            let u: Vec<_> = row
                .values()
                .iter()
                .zip(a.values())
                .map(|(x, y)| x - y)
                .collect();
            let t = (dot(&u, &v) / dot(&v, &v)).clamp(0., 1.);
            let d = u
                .iter()
                .zip(&v)
                .map(|(x, y)| (x - t * y).powi(2))
                .sum::<f64>()
                .sqrt();
            miss = miss.max(d);
            w.back(row);
        }
    }
    let mut rows = vec![a];
    for _ in 0..(w.rate() * AGE / STRIDE) {
        let mut next = rows.last().unwrap().clone();
        for _ in 0..STRIDE {
            w.back(&mut next);
        }
        rows.push(next);
    }
    (rows, miss * (2. * e).sqrt() + 1e-8)
}
#[derive(Default)]
struct ResultRow {
    negative: i64,
    positive: i64,
    left: f64,
    right: f64,
    error: f64,
    escaped: [bool; 2],
}
impl ResultRow {
    fn both(&self) -> bool {
        self.left > 0. && self.right > 0.
    }
}
struct Book {
    table: String,
    traces: String,
}
impl Book {
    fn play(
        &mut self,
        w: &Chamber,
        source: &str,
        seed: usize,
        z: &State,
        details: bool,
    ) -> ResultRow {
        let mut free = z.clone();
        let mut m = Machine::new(w, z.clone(), Hardware::default()).unwrap();
        let mut marks = [-1; 2];
        let mut error = 0_f64;
        let e = m.energy();
        for n in 0..=w.rate() * AGE {
            if n > 0 {
                let hit = m.step();
                for i in 0..2 {
                    if hit[i] > 0. && marks[i] < 0 {
                        marks[i] = n as i64;
                    }
                }
                if details {
                    w.step(&mut free);
                }
            }
            if n % STRIDE == 0 {
                error = error.max((m.energy() - e).abs());
                if details && (n <= 24 * w.rate() || n % w.rate() == 0) {
                    let sample = w.read(m.state());
                    let [q, p] = m.bodies();
                    let [a, b] = m.travel();
                    writeln!(self.traces,"{source},{seed},{:.2},{:.12},{:.12},{:.12},{:.12},{:.12},{a:.12},{b:.12},{:.12},{:.12},{:.12}",
                        n as f64/w.rate() as f64,sample.hand,sample.tip,w.read(&free).tip,q.distance,p.distance,m.contact(),m.state().energy(),w.heat(m.state())).unwrap();
                }
            }
        }
        assert!(error < 1e-9);
        let [negative, positive] = marks;
        let [left, right] = m.travel();
        ResultRow {
            negative,
            positive,
            left,
            right,
            error,
            escaped: m.clear(),
        }
    }
    fn row(&mut self, label: &str, seed: usize, r: &ResultRow, raw: [f64; 3]) {
        writeln!(
            self.table,
            "{label},{seed},{:.12},{:.12},{:.12},{},{},{:.12e},{:.12e},{},{},{:.6e}",
            raw[0],
            raw[1],
            raw[2],
            r.negative,
            r.positive,
            r.left,
            r.right,
            r.escaped[0],
            r.escaped[1],
            r.error
        )
        .unwrap();
    }
}
fn main() {
    let run = Run::start();
    let w = Chamber::new(Material::default(), 32, false).unwrap();
    let mut original = w.pair(1, 1);
    w.run(&mut original, w.rate() * 32);
    w.rest(&mut original);
    let e = original.energy();
    let (rows, pad) = screen(&w, e);
    let neg = w
        .state(rows[54].values().iter().map(|x| -x).collect())
        .unwrap();
    let cone = [neg, w.blank(), rows[66].clone(), w.blank()];
    let summarize = |z: &State| {
        let mut peak = 0_f64;
        let mut a = [0.; 2];
        for (j, v) in rows.iter().enumerate() {
            let y = dot(v.values(), z.values());
            peak = peak.max(y.abs());
            if j == 54 {
                a[0] = y;
            }
            if j == 66 {
                a[1] = y;
            }
        }
        [peak, a[0], a[1]]
    };
    let mut totals=String::from("ensemble,n,energy,pad,screened,preload,hit,moved,both,conditioned,excluded,pair_prob,paired,ordered,faster,clear\n");
    let mut book=Book{
        table:String::from("case,seed,free_peak,at_13_5,at_16_5,hit_minus,hit_plus,k_minus,k_plus,clear_minus,clear_plus,error\n"),
        traces:String::from("case,seed,time,hand,tip,free,q_minus,q_plus,k_minus,k_plus,contact,remaining,internal\n"),
    };
    let r = book.play(&w, "written", 0, &original, true);
    book.row("written", 0, &r, summarize(&original));
    let n = if run.small { 4 } else { 16_384 };
    let draws = if run.small { 3 } else { 256 };
    for kind in [Blank::Whole, Blank::Seated, Blank::Bath] {
        let mut screened = 0;
        let mut rejected = 0;
        let mut hit = 0;
        let mut moved = 0;
        let mut both = 0;
        for i in 0..n {
            let seed = if run.small { [0, 1, 6699, 12748][i] } else { i };
            let z = w.sample(kind, seed as u64, e);
            let raw = summarize(&z);
            if raw[0] + pad < GAP {
                screened += 1;
                continue;
            }
            if w.read(&z).tip.abs() > GAP {
                rejected += 1;
                continue;
            }
            let label = format!("{kind:?}_plain");
            let r = book.play(&w, &label, seed, &z, false);
            hit += usize::from(r.negative >= 0 || r.positive >= 0);
            both += usize::from(r.both());
            if r.left + r.right > 0. {
                if moved < 2 {
                    book.play(&w, &label, seed, &z, true);
                }
                moved += 1;
            }
            book.row(&label, seed, &r, raw);
        }
        let pair = Pair::new(&w, kind, &cone).unwrap();
        let probability = pair.joint(e, GAP);
        let mut excluded = 0;
        let mut paired = 0;
        let mut ordered = 0;
        let mut faster = 0;
        let mut clear = 0;
        for seed in 0..draws {
            let z = pair.draw(&w, &mut Draw::new(seed as u64), e, GAP);
            if w.read(&z).tip.abs() > GAP {
                excluded += 1;
                continue;
            }
            let raw = summarize(&z);
            assert!(raw[1] <= -GAP && raw[2] >= GAP);
            let label = format!("{kind:?}_selected");
            let r = book.play(&w, &label, seed, &z, false);
            if r.both() {
                paired += 1;
                if r.negative < r.positive {
                    ordered += 1;
                    if r.right > r.left {
                        faster += 1;
                        if r.escaped == [true; 2] {
                            if clear == 0 {
                                book.play(&w, &label, seed, &z, true);
                            }
                            clear += 1;
                        }
                    }
                }
            }
            book.row(&label, seed, &r, raw);
        }
        writeln!(totals,"{kind:?},{n},{e:.12},{pad:.12},{screened},{rejected},{hit},{moved},{both},{draws},{excluded},{probability:.12e},{paired},{ordered},{faster},{clear}").unwrap();
    }
    run.write("screen", totals);
    run.write("strokes", book.table);
    run.write("copies", book.traces);
}
