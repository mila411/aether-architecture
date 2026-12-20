//! Test whether another flash can recover a position from a stopped ring.
//! All positions are scored at the exits, without using the heat profile.
use super::{rings::prepare, tune::law};
use aether_ember::{junction::Pair, transport::UNIT};
use aether_undertone::apparatus::{reflect, Ring, PEAK, SPAN};

const SPLIT: f64 = 0.8201444611715;
const DELAYS: [usize; 5] = [2048, 4096, 8192, 16384, 32768];
const WIDTH: usize = 240;
const MIN_QUESTION: f64 = 3e-8;

pub(super) fn rates() -> [f64; 2] {
    let mut p = Pair::new(law(1.056, 900.), [UNIT; 2]).unwrap();
    for _ in 0..SPAN / 2 {
        p.receive().unwrap();
    }
    let early = p.reserves();
    for _ in 0..SPAN / 2 {
        p.receive().unwrap();
    }
    let late = p.reserves();
    std::array::from_fn(|i| (early[i] - late[i]) / (SPAN / 2) as f64)
}

fn select(p: [f64; 3], minimum: bool, delta: f64) -> Option<usize> {
    let sign = if minimum { -1. } else { 1. };
    (0..3).find(|&i| (0..3).all(|j| i == j || sign * (p[i] - p[j]) > delta))
}

struct Row {
    case: &'static str,
    index: usize,
    target: usize,
    work: [f64; 2],
    first: usize,
    last: usize,
    old: [f64; 3],
    position: Option<usize>,
    delay: usize,
    mobile: f64,
    heat: f64,
    reading: [f64; 3],
    error: f64,
}
impl Row {
    fn predict(&self, rule: usize) -> Option<usize> {
        select(self.reading, rule >= 3, MIN_QUESTION).map(|i| (i + rule) % 3)
    }
}
fn ask(r: &Ring) -> [f64; 3] {
    let mut m = r.clone();
    let mut p = [0.; 3];
    let mut cost = m.stored() + 0.03;
    for k in 0..512 {
        let mut out = [0.; 3];
        cost -= m
            .step(&[if k == 0 { 0.1 } else { 0. }; 3], &mut out)
            .unwrap();
        for i in 0..3 {
            p[i] += out[i] * out[i];
        }
    }
    assert!((cost - m.stored() - p.iter().sum::<f64>()).abs() < 1e-12);
    p
}

fn trial(case: &'static str, index: usize, rates: [f64; 2], records: &mut Vec<Row>) {
    let target = 327680 + 13000 * index;
    let mut work = rates.map(|w| w * target as f64);
    if case == "unequal" {
        work = [work[0].min(work[1]); 2];
    }
    let mut d = law(1.056, 900.);
    for (s, w) in d.sources.iter_mut().zip(work) {
        s.fuel = w;
    }
    let mut pair = Pair::new(d, [UNIT; 2]).unwrap();
    let gaps = if case == "tied" { [2; 3] } else { [1, 2, 2] };
    let mut lines = gaps.map(prepare);
    let initial = pair.stored() + lines.iter().map(|m| m.stock().total()).sum::<f64>();
    let mut export = 0.;
    let drive = |src: &mut Pair, export: &mut f64| {
        let b = src.receive().unwrap();
        *export += b.dark * b.dark + (1. - SPLIT * SPLIT) * b.bright * b.bright;
        [b.bright * SPLIT / 3_f64.sqrt(); 3]
    };
    for _ in 0..SPAN {
        for (line, x) in lines.iter_mut().zip(drive(&mut pair, &mut export)) {
            let o = reflect(line, x).unwrap();
            export += o.cooled + o.light.left * o.light.left;
        }
    }
    let mut ring = Ring::close(lines.into(), 12, 0.25).unwrap();
    let mut history = [[0.; 3]; WIDTH];
    let (mut first, mut last) = (0, 0);
    let mut old = [0.; 3];
    let mut observed = 0;
    for k in SPAN + 1..=target * 2 {
        let mut p = [0.; 3];
        let x = drive(&mut pair, &mut export);
        export += ring.step(&x, &mut p).unwrap();
        export += p.iter().map(|q| q * q).sum::<f64>();
        if first == 0 {
            history[k % WIDTH] = p;
            if pair.spent.iter().any(Option::is_some) {
                first = k;
                for y in history {
                    for i in 0..3 {
                        old[i] += y[i] * y[i];
                    }
                }
            }
        }
        if last == 0 && pair.spent.iter().all(Option::is_some) {
            last = k;
        }
        if last == 0 || k != last + DELAYS[observed] {
            continue;
        }
        let position = select(old, false, WIDTH as f64 * 1e-6 * PEAK * PEAK / 4.);
        let mobile = pair.mobile() + ring.mobile();
        let heat = ring.stored() - ring.mobile();
        let error = (initial - export - pair.exported - pair.stored() - ring.stored()).abs();
        assert!(mobile < 1e-7 && error < 1e-7);
        records.push(Row {
            case,
            index,
            target,
            work,
            first,
            last,
            old,
            position,
            delay: k - last,
            mobile,
            heat,
            reading: ask(&ring),
            error,
        });
        observed += 1;
        if observed == DELAYS.len() {
            return;
        }
    }
    panic!("did not reach the last probe");
}
fn label(a: Option<usize>) -> String {
    a.map_or_else(String::new, |i| i.to_string())
}
pub fn run() {
    let rates = rates();
    let mut rows = vec![];
    for i in 0..24 {
        trial("balanced", i, rates, &mut rows);
        trial("unequal", i, rates, &mut rows);
        if i % 8 == 0 {
            trial("tied", i, rates, &mut rows);
        }
    }
    let mut best = 0;
    let mut high = 0;
    for rule in 0..6 {
        let score = rows
            .iter()
            .filter(|r| {
                r.case == "balanced"
                    && r.delay == 4096
                    && r.index < 12
                    && r.position.is_some()
                    && r.predict(rule) == r.position
            })
            .count();
        if score > high {
            high = score;
            best = rule;
        }
    }
    println!("case,index,design,charge_a,charge_b,first,last,p0,p1,p2,position,after,mobile,heat,r0,r1,r2,rule,prediction,error");
    for r in rows {
        let [a, b] = r.work;
        let [p, q, s] = r.old;
        let [x, y, z] = r.reading;
        println!("{},{},{},{a:.12e},{b:.12e},{},{},{p:.12e},{q:.12e},{s:.12e},{},{},{:.12e},{:.12e},{x:.12e},{y:.12e},{z:.12e},{best},{},{:.5e}",r.case,r.index,r.target,r.first,r.last,label(r.position),r.delay,r.mobile,r.heat,label(r.predict(best)),r.error);
    }
}
