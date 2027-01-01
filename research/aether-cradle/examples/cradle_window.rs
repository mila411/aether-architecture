#![forbid(unsafe_code)]
//! Compare an appointed read with the first excursion over a warm spring.
//! A stopping time selects a report. The spring keeps moving.
mod common;
use aether_cradle::{
    energy,
    lab::{boost, dot, Source},
    Cradle, State, F,
};
use common::Run;
use std::fmt::Write;

const END: usize = 128 * 32;
const AGE: usize = 32 * 32;
type Pair = [f64; 2];
struct Date {
    rows: [State; 2],
    response: [Pair; 4],
}
fn dates(w: &Cradle, signals: &[State; 4]) -> Vec<Date> {
    let mut rows = [w.unit(2 * F), w.unit(2 * F + 1)];
    (0..=END + AGE)
        .map(|_| {
            let response = signals
                .each_ref()
                .map(|q| rows.each_ref().map(|r| dot(q.values(), r.values())));
            let now = Date {
                rows: rows.clone(),
                response,
            };
            for r in &mut rows {
                w.back(r);
            }
            now
        })
        .collect()
}
struct Trial<'a> {
    series: &'a [Date],
    position: &'a [f64],
    z: &'a State,
    age: usize,
    factor: f64,
    mode: usize,
    amplitude: f64,
}
impl Trial<'_> {
    fn extension(&self, i: usize) -> f64 {
        self.factor * self.position[i + self.age]
            + self.amplitude * self.series[i].response[self.mode][0]
    }
    fn at(&self, i: usize) -> f64 {
        let speed = self.factor * dot(self.z.values(), self.series[i + self.age].rows[1].values())
            + self.amplitude * self.series[i].response[self.mode][1];
        energy(&[self.extension(i), speed])
    }
    fn watch(&self) -> Report {
        let mut r = Report {
            first: END + 1,
            ..Report::default()
        };
        let e = self.at(0);
        let mut previous = false;
        for i in 0..=END {
            let x = self.extension(i);
            let active = x.abs() >= 1.;
            r.total += usize::from(active);
            if active && !previous {
                r.entries += 1;
                if r.first > END {
                    r.first = i;
                    r.positive = x > 0.;
                    r.net = self.at(i) - e;
                }
            }
            previous = active;
        }
        r.final_work = self.at(END) - e;
        r.last = previous;
        if r.first > END {
            r.net = r.final_work;
        }
        r
    }
}
#[derive(Default)]
struct Report {
    first: usize,
    positive: bool,
    entries: usize,
    total: usize,
    net: f64,
    final_work: f64,
    last: bool,
}
#[derive(Default)]
struct Summary {
    first: [usize; 17],
    hit: usize,
    again: usize,
    early: usize,
    last: usize,
    gone: usize,
    positive: usize,
    observed: usize,
    paid: usize,
    returned: usize,
    new: usize,
    missing: usize,
    on_hit: f64,
    stopped: f64,
    stopped2: f64,
    close: f64,
    close2: f64,
}
impl Summary {
    fn count(&mut self, r: &Report, b: &Report) {
        let hit = r.first <= END;
        self.stopped += r.net;
        self.stopped2 += r.net * r.net;
        self.close += r.final_work;
        self.close2 += r.final_work * r.final_work;
        self.last += usize::from(r.last);
        self.observed += r.total;
        self.missing += usize::from(!hit && b.first <= END);
        if hit {
            self.first[r.first.div_ceil(256)] += 1;
            self.hit += 1;
            self.early += usize::from(r.first == 0);
            self.on_hit += r.net;
            self.new += usize::from(b.first > END);
            self.paid += usize::from(r.net < -1e-10);
            self.returned += usize::from(r.net > r.final_work + 1e-10);
            self.gone += usize::from(!r.last);
            self.positive += usize::from(r.positive);
            self.again += usize::from(r.entries >= 2);
        }
    }
    fn record(&self, name: &str, n: usize, total: &mut String, when: &mut String) {
        let d = n as f64;
        let se = |a: f64, b: f64| ((b / d - (a / d).powi(2)).max(0.) / (d - 1.)).sqrt();
        writeln!(
            total,
            "{name},{n},{},{},{},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12}",
            self.early,
            self.hit,
            self.positive,
            self.again,
            self.last,
            self.gone,
            self.new,
            self.missing,
            self.paid,
            self.returned,
            self.observed,
            self.on_hit,
            self.stopped / d,
            se(self.stopped, self.stopped2),
            self.close / d,
            se(self.close, self.close2)
        )
        .unwrap();
        let mut hits = 0;
        for (i, k) in self.first.iter().enumerate() {
            hits += k;
            writeln!(when, "{name},{},{k},{hits}", i * 256).unwrap();
        }
        assert_eq!(hits, self.hit);
    }
}

fn main() {
    let run = Run::start();
    let w = Cradle::tuned();
    let signals = [
        w.launch(Source::Like),
        w.launch(Source::Opposite),
        w.launch(Source::Left),
        w.buried(Source::Like, AGE),
    ];
    let scan = dates(&w, &signals);
    let n = if run.small { 16 } else { 4096 };
    let names = [
        "blank",
        "control40",
        "like",
        "opposite",
        "left",
        "late",
        "buried",
        "medium",
        "weak",
    ];
    let mut stats = names.map(|_| Summary::default());
    for seed in 0..n {
        let z = w.warm(seed as u64, 20.);
        let pos = scan
            .iter()
            .map(|r| dot(z.values(), r.rows[0].values()))
            .collect::<Vec<_>>();
        let kick = |i: usize, d: f64| boost(dot(z.values(), signals[i].values()), d, true);
        let tests = [
            (0, 1., 0, 0.),
            (0, std::f64::consts::SQRT_2, 0, 0.),
            (0, 1., 0, kick(0, 20.)),
            (0, 1., 1, kick(1, 20.)),
            (0, 1., 2, kick(2, 20.)),
            (AGE, 1., 0, 0.),
            (AGE, 1., 3, 40f64.sqrt()),
            (0, 1., 0, kick(0, 2.)),
            (0, 1., 0, kick(0, 0.02)),
        ];
        let reports = tests.map(|(age, factor, mode, amplitude)| {
            Trial {
                series: &scan,
                position: &pos,
                z: &z,
                age,
                factor,
                mode,
                amplitude,
            }
            .watch()
        });
        for (i, r) in reports.iter().enumerate() {
            let b = match names[i] {
                "control40" => 1,
                "late" | "buried" => 5,
                _ => 0,
            };
            stats[i].count(r, &reports[b]);
        }
    }
    let mut total=String::from("case,n,initial,hit,positive,repeated,last,gone,extra,missing,paid,returned,ticks,hit_sum,stopped,se,close,se_close\n");
    let mut when = String::from("case,tick,first,cumulative\n");
    for (name, row) in names.iter().zip(stats) {
        row.record(name, n, &mut total, &mut when);
    }
    run.write("excursions", &total);
    run.write("waiting", &when);
}
