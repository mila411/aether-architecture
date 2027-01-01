//! The same draws visit all dates on one rig. No temperature reset.
use super::{boost, dot, energy, modes, Choice, Cradle, Run, Setting, Source, State, F};
use std::fmt::Write;
type Pair = [f64; 2];
fn project(rows: &[State; 2], x: &State) -> Pair {
    rows.each_ref().map(|r| dot(r.values(), x.values()))
}
fn plus(x: Pair, kept: Pair, scale: f64) -> Pair {
    std::array::from_fn(|i| x[i] + scale * kept[i])
}
struct Image {
    tick: usize,
    rows: [State; 2],
    old: [State; 2],
    response: [Pair; 6],
}
fn film(w: &Cradle, tick: usize, full: bool, signals: &[State; 6]) -> Vec<Image> {
    let mut rows = [w.unit(2 * F), w.unit(2 * F + 1)];
    let rate = w.setting().rate;
    let mut times = vec![tick];
    if full {
        times.extend([8, 10, 16, 32, 64, 128].map(|a| a * rate));
    }
    times.sort_unstable();
    times.dedup();
    let mut i = 0;
    times
        .into_iter()
        .map(|t| {
            while i < t {
                for r in &mut rows {
                    w.back(r);
                }
                i += 1;
            }
            let mut old = rows.clone();
            for r in &mut old {
                for _ in 0..32 * rate {
                    w.back(r);
                }
            }
            Image {
                tick: t,
                rows: rows.clone(),
                old,
                response: signals.each_ref().map(|s| project(&rows, s)),
            }
        })
        .collect()
}
#[derive(Default, Clone)]
struct Sum {
    raw: f64,
    diff: f64,
    second: f64,
    kin: f64,
    positive: usize,
    negative: usize,
    mark: usize,
    pair: usize,
    extra: usize,
    wiped: usize,
    paying: usize,
}
impl Sum {
    fn observe(&mut self, p: Pair, q: Pair, control: Pair) {
        let net = energy(&q) - energy(&p);
        self.raw += energy(&q);
        self.diff += net;
        self.second += net * net;
        self.kin += 0.5 * (q[1] * q[1] - p[1] * p[1]);
        self.positive += usize::from(net > 1e-10);
        self.negative += usize::from(net < -1e-10);
        let mark = q[0].abs() >= 1.;
        let in_blank = control[0].abs() >= 1.;
        self.mark += usize::from(mark);
        self.pair += usize::from(energy(&q) >= 0.5);
        self.extra += usize::from(mark && !in_blank);
        self.wiped += usize::from(!mark && in_blank);
        self.paying += usize::from(mark && net < -1e-10);
    }
}
const CASES: [&str; 11] = [
    "blank",
    "control40",
    "like",
    "opposite",
    "left",
    "common",
    "difference",
    "both",
    "buried",
    "medium",
    "weak",
];
fn rig(w: &Cradle, label: &str, at: usize, n: usize, out: &mut String) {
    let rate = w.setting().rate;
    let [common, difference] = modes(w);
    let signals = [
        w.launch(Source::Like),
        w.launch(Source::Opposite),
        w.launch(Source::Left),
        common,
        difference,
        w.buried(Source::Like, 32 * rate),
    ];
    let frames = film(w, at, label == "tuned", &signals);
    let mut sums = vec![vec![Sum::default(); CASES.len()]; frames.len()];
    let mut late = [w.unit(2 * F), w.unit(2 * F + 1)];
    for r in &mut late {
        for _ in 0..32 * rate {
            w.back(r);
        }
    }
    let mut mixed = 0.;
    for seed in 0..n {
        let z = w.warm(seed as u64, 20.);
        let initial = [z.spring(F), z.speed(F)];
        let earlier = project(&late, &z);
        let a = signals.each_ref().map(|v| dot(v.values(), z.values()));
        let amp = a.map(|v| boost(v, 20., true));
        mixed += (amp[0] + a[0]) * (amp[4] + a[4]);
        let doubled = |x: Pair| x.map(|q| q * std::f64::consts::SQRT_2);
        for (f, stats) in frames.iter().zip(&mut sums) {
            let bare = project(&f.rows, &z);
            let older = project(&f.old, &z);
            let pulse = |j: usize| plus(bare, f.response[j], amp[j]);
            let like = pulse(0);
            for (sum, name) in stats.iter_mut().zip(CASES) {
                let q = match name {
                    "blank" => bare,
                    "control40" => doubled(bare),
                    "like" => like,
                    "opposite" => pulse(1),
                    "left" => pulse(2),
                    "common" => pulse(3),
                    "difference" => pulse(4),
                    "both" => plus(like, f.response[4], amp[4]),
                    "buried" => plus(older, f.response[5], 40f64.sqrt()),
                    "medium" | "weak" => plus(
                        bare,
                        f.response[0],
                        boost(a[0], if name == "medium" { 2. } else { 0.02 }, true),
                    ),
                    _ => unreachable!(),
                };
                let (p, control) = match name {
                    "control40" => (doubled(initial), doubled(bare)),
                    "both" => (initial, like),
                    "buried" => (earlier, older),
                    _ => (initial, bare),
                };
                sum.observe(p, q, control);
            }
        }
    }
    let d = n as f64;
    for (frame, list) in frames.iter().zip(sums) {
        let effect = |j: usize| 40. * energy(&frame.response[j]);
        for (v, name) in list.into_iter().zip(CASES) {
            let avg = v.diff / d;
            let se = ((v.second / d - avg * avg).max(0.) / (d - 1.)).sqrt();
            // Both boosts set a positive velocity component. The product
            // of their magnitudes conditions this row on the launch sample.
            let estimate = match name {
                "blank" | "control40" => 0.,
                "like" => effect(0),
                "opposite" => effect(1),
                "left" => effect(2),
                "common" => effect(3),
                "difference" => effect(4),
                "both" => {
                    effect(0) + effect(4) + mixed / d * dot(&frame.response[0], &frame.response[4])
                }
                "buried" => effect(5),
                "medium" => effect(0) / 10.,
                "weak" => effect(0) / 1000.,
                _ => unreachable!(),
            };
            if n > 1000 {
                assert!(
                    (avg - estimate).abs() < 7. * se + 1e-9,
                    "{label} {name} {estimate} {avg}"
                );
            }
            writeln!(out,"{label},{name},{rate},{},{},{n},{:.12},{avg:.12},{se:.12},{estimate:.12},{:.12},{},{},{},{},{},{},{}",
              frame.tick,frame.tick==at,v.raw/d,v.kin/d,v.positive,v.negative,v.pair,v.mark,v.extra,v.wiped,v.paying).unwrap();
        }
    }
}
pub(super) fn study(run: &Run, c: &Choice, rigs: &[(&str, Setting)]) {
    let mut table=String::from("rig,case,rate,tick,chosen,n,energy,net,se,expected,kinetic,positive,negative,half,spring,extra,lost,pays\n");
    for &(label, s) in rigs {
        if run.small && !matches!(label, "tuned" | "off") {
            continue;
        }
        let w = Cradle::new(s).unwrap();
        rig(
            &w,
            label,
            c.tick * s.rate / 32,
            if run.small { 64 } else { 32768 },
            &mut table,
        );
    }
    run.write("selectivity", &table);
}
