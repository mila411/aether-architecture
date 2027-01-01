#![forbid(unsafe_code)]
//! The four receiver rows are propagated backwards once. Every sample
//! retains the same background in the exposed and unexposed copies.
mod common;
use aether_cradle::{
    energy,
    lab::{boost, dot, Source},
    Cradle, Setting, State,
};
use common::Run;
use std::{collections::BTreeMap, fmt::Write};

type Reading = [f64; 4];
fn add(x: Reading, d: Reading, a: f64) -> Reading {
    std::array::from_fn(|i| x[i] + d[i] * a)
}
fn times(x: Reading, a: f64) -> Reading {
    x.map(|v| v * a)
}
struct Film {
    at: usize,
    rows: [State; 4],
    like: Reading,
    opposite: Reading,
    left: Reading,
    remnant: Reading,
}
impl Film {
    fn record(rows: &[State; 4], x: &State) -> Reading {
        rows.each_ref().map(|v| dot(v.values(), x.values()))
    }
    fn from(w: &Cradle) -> Vec<Self> {
        let rate = w.setting().rate;
        let mut rows = std::array::from_fn(|i| w.unit(w.receivers().start + i));
        let mut path = Vec::new();
        let h = w.buried(Source::Like, 32 * rate);
        let mut t = 0;
        for at in [0, 8, 10, 16, 32, 64, 128] {
            while t < at * rate {
                for row in &mut rows {
                    w.back(row);
                }
                t += 1;
            }
            let f = |s: &State| Self::record(&rows, s);
            path.push(Self {
                at,
                rows: rows.clone(),
                like: f(&w.launch(Source::Like)),
                opposite: f(&w.launch(Source::Opposite)),
                left: f(&w.launch(Source::Left)),
                remnant: f(&h),
            });
        }
        path
    }
    fn overlap(&self, b: &Self) -> f64 {
        let mut sq = 0.;
        for i in &self.rows {
            for j in &b.rows {
                sq += dot(i.values(), j.values()).powi(2);
            }
        }
        sq
    }
}
#[derive(Default, Clone)]
struct Stat {
    sum: f64,
    squares: f64,
    gain: f64,
    gain2: f64,
    cost: f64,
    direct: f64,
    pos: usize,
    neg: usize,
    u_only: usize,
    v_only: usize,
    opposite: usize,
    raised: usize,
    lowered: usize,
    helps_but_pays: usize,
    wrong_owner: usize,
    returns: usize,
    hi: usize,
    free: usize,
    bins: [usize; 22],
}
const EPS: f64 = 1e-10;
fn port(start: Reading, end: Reading) -> f64 {
    energy(&end) - energy(&start)
}
impl Stat {
    fn observe(&mut self, p: Reading, q: Reading, control: f64, cost: f64) {
        let u = energy(&q[..2]) - energy(&p[..2]);
        let v = energy(&q[2..]) - energy(&p[2..]);
        let net = port(p, q);
        let kinetic = 0.5 * (q[1] * q[1] + q[3] * q[3] - p[1] * p[1] - p[3] * p[3]);
        let gap = net - control;
        self.sum += net;
        self.squares += net * net;
        self.gain += gap;
        self.gain2 += gap * gap;
        self.cost += cost;
        self.direct += kinetic;
        self.pos += usize::from(net > EPS);
        self.neg += usize::from(net < -EPS);
        self.hi += usize::from(net >= 0.1);
        self.u_only += usize::from(u > EPS && v < -EPS);
        self.v_only += usize::from(v > EPS && u < -EPS);
        self.opposite += usize::from(net.abs() > EPS && kinetic.abs() > EPS && net * kinetic < 0.);
        self.raised += usize::from(gap > EPS);
        self.lowered += usize::from(gap < -EPS);
        self.helps_but_pays += usize::from(gap > EPS && net < -EPS);
        self.wrong_owner += usize::from(gap < -EPS && net > EPS);
        self.returns += usize::from(net > EPS && control < -EPS);
        self.free += usize::from(net < -EPS && control > EPS);
        // Open outside bins, interior bins of width 0.05.
        let bin = ((net * 20.).floor() + 11.).clamp(0., 21.) as usize;
        self.bins[bin] += 1;
    }
    fn print(&self, out: &mut Tables, key: &str, n: usize, expected: f64, sd: f64) {
        let r = n as f64;
        let avg = self.sum / r;
        let eff = self.gain / r;
        let err = |s: f64, y: f64| ((s / r - y * y).max(0.) / (r - 1.)).sqrt();
        let (se, delta_se) = (err(self.squares, avg), err(self.gain2, eff));
        writeln!(out.means,"{key},{n},{:.12},{avg:.12},{expected:.12},{se:.12},{sd:.12},{eff:.12},{delta_se:.12},{:.12},{},{},{},{},{},{},{},{},{},{},{},{}",
           self.cost/r,self.direct/r,self.pos,self.neg,self.hi,self.u_only,self.v_only,self.opposite,self.raised,self.lowered,self.helps_but_pays,self.wrong_owner,self.returns,self.free).unwrap();
        for (index, count) in self.bins.iter().enumerate() {
            writeln!(out.bins, "{key},{index},{count}").unwrap();
        }
        if n > 10000 {
            assert!(
                (avg - expected).abs() < 7. * se + 1e-8,
                "{key} {avg} {expected} {se}"
            );
        }
    }
}
struct Tables {
    means: String,
    bins: String,
    examples: String,
}
#[derive(Clone, Copy)]
struct Case {
    label: &'static str,
    s: Source,
    dose: f64,
    fixed: bool,
    cold: bool,
    ratio: f64,
}
impl Case {
    fn new(label: &'static str, s: Source, dose: f64) -> Self {
        Self {
            label,
            s,
            dose,
            fixed: false,
            cold: false,
            ratio: 1.,
        }
    }
    fn response(&self, f: &Film) -> Reading {
        if self.label == "buried" {
            f.remnant
        } else {
            match self.s {
                Source::Like => f.like,
                Source::Opposite => f.opposite,
                Source::Left => f.left,
                Source::Right => unreachable!(),
            }
        }
    }
}

fn draw(s: Setting, name: &str, small: bool, out: &mut Tables) {
    let w = Cradle::new(s).unwrap();
    let film = Film::from(&w);
    let remnant = w.buried(Source::Like, 32 * s.rate);
    // Pull release rows and the retained part of the pulse back to
    // preparation, so a seed identifies the very same pre-write state
    // as the direct trajectory (also in the cut experiment).
    let mut retained = remnant.clone();
    let mut older = Vec::new();
    if name == "standard" {
        for _ in 0..32 * s.rate {
            w.back(&mut retained);
        }
        for f in &film {
            let mut r = f.rows.clone();
            for row in &mut r {
                for _ in 0..32 * s.rate {
                    w.back(row);
                }
            }
            older.push(r);
        }
    }
    let none = Case::new("blank", Source::Like, 0.);
    let like = Case::new("like", Source::Like, 20.);
    let cases = [
        none,
        like,
        Case::new("opposite", Source::Opposite, 20.),
        Case::new("left", Source::Left, 20.),
        Case {
            ratio: std::f64::consts::SQRT_2,
            ..Case::new("control40", Source::Like, 0.)
        },
        Case {
            cold: true,
            ..Case::new("rest", Source::Like, 0.)
        },
        Case {
            cold: true,
            ..Case::new("rest_like", Source::Like, 20.)
        },
        Case {
            label: "fixed",
            fixed: true,
            ..like
        },
        Case {
            label: "buried",
            fixed: true,
            ..like
        },
        Case::new("weak", Source::Like, 0.02),
        Case::new("small", Source::Like, 0.2),
        Case::new("medium", Source::Like, 2.),
        Case {
            fixed: true,
            ..Case::new("weak_fixed", Source::Like, 0.02)
        },
    ];
    let cases = &cases[..if name == "standard" { cases.len() } else { 4 }];
    let mut windows = (1..film.len()).map(|i| (0, i)).collect::<Vec<_>>();
    windows.extend([(4, 5), (4, 6)]);
    let n = if small { 64 } else { 65536 };
    let mut stats = vec![vec![Stat::default(); windows.len()]; cases.len()];
    let selection = w.receivers();
    let mut seed_examples = BTreeMap::new();
    for seed in 0..n {
        let z = w.warm(seed as u64, 20.);
        let initial = &z.values()[selection.clone()];
        let cold = (20. / (20. - energy(initial))).sqrt();
        let mut base = [[0.; 4]; 7];
        let mut seated = base;
        let mut late = base;
        for (j, rows) in older.iter().enumerate() {
            late[j] = Film::record(rows, &z);
        }
        for (j, f) in film.iter().enumerate() {
            base[j] = Film::record(&f.rows, &z);
            let part = f
                .rows
                .each_ref()
                .map(|v| dot(&v.values()[selection.clone()], initial));
            seated[j] = times(add(base[j], part, -1.), cold);
        }
        for (i, case) in cases.iter().enumerate() {
            let mut component = dot(w.launch(case.s).values(), z.values());
            let bare = if case.cold {
                component *= cold;
                &seated
            } else if case.label == "buried" {
                &late
            } else {
                &base
            };
            let amplitude = boost(component, case.dose, !case.fixed);
            let price = amplitude * (component + 0.5 * amplitude);
            let mut kept = price;
            if case.label == "buried" {
                kept = amplitude * dot(retained.values(), z.values())
                    + amplitude.powi(2) * remnant.energy();
            }
            let res = std::array::from_fn::<_, 7, _>(|j| {
                add(
                    times(bare[j], case.ratio),
                    case.response(&film[j]),
                    amplitude,
                )
            });
            for (j, &(a, b)) in windows.iter().enumerate() {
                let control = port(bare[a], bare[b]) * case.ratio.powi(2);
                stats[i][j].observe(res[a], res[b], control, kept);
                if name == "standard" && a == 0 && matches!(film[b].at, 10 | 64) && seed < 32 {
                    let now = port(res[a], res[b]);
                    let row=format!("{},{},{seed},{price:.12},{kept:.12},{:.12},{control:.12},{now:.12},{:.12},{:.12},{:.12}\n",
                       case.label,film[b].at,price-kept,now-control,energy(&res[b][..2])-energy(&res[a][..2]),
                       energy(&res[b][2..])-energy(&res[a][2..]));
                    seed_examples.insert((i, b, seed), row);
                }
            }
        }
    }
    out.examples.extend(seed_examples.into_values());
    let d = w.size() as f64;
    for (i, case) in cases.iter().enumerate() {
        for (j, &(a, b)) in windows.iter().enumerate() {
            let exposure = |f: &Film| 2. * case.dose * energy(&case.response(f));
            // The exact dose and fixed impulse have the same second
            // moment in this symmetric ensemble, including a cold subspace.
            let background = |f: &Film| {
                if case.cold {
                    20. * (4. - film[0].overlap(f)) / (d - 4.)
                } else {
                    0.
                }
            };
            let expected = exposure(&film[b]) - exposure(&film[a]) + background(&film[b])
                - background(&film[a]);
            let overlap = film[a].overlap(&film[b]);
            let sd = if case.dose == 0. && !case.cold {
                40. * case.ratio.powi(2) * ((4. - overlap).max(0.) / (d * (d + 2.))).sqrt()
            } else {
                -1.
            };
            let key = format!(
                "{name},{},{},{},{},{:.0}",
                case.label,
                case.dose,
                film[a].at,
                film[b].at,
                case.ratio.powi(2) * 20.
            );
            stats[i][j].print(out, &key, n, expected, sd);
        }
    }
}
fn main() {
    let run = Run::start();
    let mut out=Tables{means:String::from("material,case,dose,start,end,background,n,kept,mean,prediction,se,sd_blank,effect,se_effect,kinetic,positive,negative,above,u_only,v_only,opposed_kinetic,raised,lowered,helps_but_pays,hinders_but_gains,turns_out,turns_in\n"),
        bins:String::from("material,case,dose,start,end,background,bin,count\n"),
        examples:String::from("case,end,seed,price,kept,removed,control,net,effect,u_work,v_work\n")};
    let s = Setting::default();
    draw(s, "standard", run.small, &mut out);
    for (material, other) in [
        (
            "short_c",
            Setting {
                depths: [72, 72, 64],
                ..s
            },
        ),
        (
            "single",
            Setting {
                reach: [1., 0.],
                ..s
            },
        ),
        ("swapped", Setting { swapped: true, ..s }),
        ("refined", Setting { rate: 128, ..s }),
    ] {
        if !run.small || material == "short_c" {
            draw(other, material, run.small, &mut out);
        }
    }
    run.write("population", &out.means);
    run.write("distribution", &out.bins);
    run.write("copies", &out.examples);
}
