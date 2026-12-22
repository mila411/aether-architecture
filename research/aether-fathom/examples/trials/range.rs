use super::*;
use aether_fathom::{bench::*, ruler::*};

fn lines(setup: Setup) -> [Scan; 5] {
    let sites: Vec<_> = (FIRST..=LAST).collect();
    LANES.map(|l| scan(setup, l, &sites, None))
}
pub fn far() {
    let setup = Setup::default();
    println!("lane,site,count,step,sign,rate,difference,bin,second,second_sign,second_bin,energy,heat,drift");
    for (lane, s) in LANES.iter().zip(lines(setup)) {
        let error = s.final_energy + s.heat - s.initial;
        for (i, events) in s.events.iter().enumerate() {
            let one = |j: usize| {
                events.get(j).map_or((-1, 0, 0., 0., 0), |c| {
                    let m = c.mark(setup.gain);
                    (
                        c.step as i64,
                        if m.positive { 1 } else { -1 },
                        c.sample.rate,
                        c.sample.difference,
                        m.angle,
                    )
                })
            };
            let (t, sign, p, b, k) = one(0);
            let (u, r, _, _, z) = one(1);
            println!(
                "{},{},{},{t},{sign},{p},{b},{k},{u},{r},{z},{},{},{error}",
                lane.id,
                FIRST + i,
                events.len(),
                s.initial,
                s.heat
            );
        }
    }
}

fn row(a: usize, d: usize, reading: Reading) {
    let actual = d as f64 / 10.;
    let Reading::Distances(v) = reading else {
        println!("{a},{d},-1,0,-1,-1,-1,-1,-");
        return;
    };
    let count = v.len();
    let ok = v.iter().any(|r| r.contains(actual));
    let (lo, hi, width, err) = if let [r] = v.as_slice() {
        (r.lo, r.hi, r.width(), ((r.lo + r.hi) * 0.5 - actual).abs())
    } else {
        (-1., -1., -1., -1.)
    };
    let intervals = v
        .iter()
        .map(|r| format!("{}:{}", r.lo, r.hi))
        .collect::<Vec<_>>()
        .join("|");
    println!(
        "{a},{d},{count},{},{lo},{hi},{width},{err},{}",
        flag(ok),
        if intervals.is_empty() {
            "-"
        } else {
            &intervals
        }
    );
}

fn pairs(mut run: impl FnMut(usize, usize)) {
    for a in (160..=200).step_by(5) {
        for d in 1..=120 {
            run(a, d)
        }
    }
}
pub fn blind() {
    let s = Setup::default();
    let all = lines(s);
    let rule = Ruler::default();
    println!("site_a,tenths,components,contains,lower,upper,width,error,intervals");
    pairs(|a, d| {
        let r = marks(&all, a - FIRST, a + d - FIRST, 0, s.gain);
        let reading = rule.read(&r);
        let swap = r.map(|[a, b]| [b, a]);
        assert_eq!(reading, rule.read(&swap));
        row(a, d, reading);
    })
}

#[derive(Default)]
struct Counts {
    n: usize,
    pending: usize,
    empty: usize,
    many: usize,
    many_ok: usize,
    full: usize,
    hit: usize,
    wrong: usize,
    width: f64,
    max_width: f64,
    err: f64,
    max_err: f64,
    first: Option<(usize, usize)>,
}
impl Counts {
    fn add(&mut self, a: usize, d: usize, reading: Reading) {
        self.n += 1;
        let x = d as f64 / 10.;
        match reading {
            Reading::Pending => self.pending += 1,
            Reading::Distances(v) if v.is_empty() => self.empty += 1,
            Reading::Distances(v) if v.len() > 1 => {
                self.many += 1;
                self.many_ok += usize::from(v.iter().any(|r| r.contains(x)));
            }
            Reading::Distances(v) => {
                let r = v[0];
                if r.width() >= 12. {
                    self.full += 1;
                    return;
                }
                let e = ((r.hi + r.lo) / 2. - x).abs();
                self.err += e;
                self.width += r.width();
                self.max_width = self.max_width.max(r.width());
                self.max_err = self.max_err.max(e);
                if r.contains(x) {
                    self.hit += 1;
                    return;
                }
                self.wrong += 1;
            }
        }
        self.first.get_or_insert((a, d));
    }
    fn header() {
        println!("case,n,pending,empty,many,many_ok,full,hit,wrong,mean_width,max_width,mean_error,max_error,first_a,first_d")
    }
    fn print(self, name: &str) {
        let denom = (self.hit + self.wrong).max(1) as f64;
        let (a, d) = self.first.unwrap_or_default();
        println!(
            "{name},{},{},{},{},{},{},{},{},{},{},{},{},{a},{d}",
            self.n,
            self.pending,
            self.empty,
            self.many,
            self.many_ok,
            self.full,
            self.hit,
            self.wrong,
            self.width / denom,
            self.max_width,
            self.err / denom,
            self.max_err
        )
    }
}
pub fn choices() {
    let s = Setup::default();
    let all = lines(s);
    let rule = Ruler::default();
    Counts::header();
    for (name, reader) in [
        ("declared", rule),
        ("one", Ruler { lanes: 1, ..rule }),
        ("three", Ruler { lanes: 3, ..rule }),
        (
            "unsigned",
            Ruler {
                use_face: false,
                ..rule
            },
        ),
        (
            "face",
            Ruler {
                use_angle: false,
                ..rule
            },
        ),
        (
            "strict",
            Ruler {
                tolerance: 0.1,
                ..rule
            },
        ),
        (
            "broad",
            Ruler {
                tolerance: 0.3,
                ..rule
            },
        ),
        (
            "loose",
            Ruler {
                tolerance: 0.5,
                ..rule
            },
        ),
        ("long", Ruler { limit: 48., ..rule }),
        ("second", rule),
        ("opposite", rule),
        ("reversed", rule),
    ] {
        let mut c = Counts::default();
        pairs(|a, d| {
            let mut r = marks(
                &all,
                a - FIRST,
                a + d - FIRST,
                usize::from(name == "second"),
                s.gain,
            );
            for pair in &mut r {
                if let Some(b) = &mut pair[1] {
                    match name {
                        "opposite" => b.positive = !b.positive,
                        "reversed" => b.angle = -b.angle,
                        _ => {}
                    }
                }
            }
            c.add(a, d, reader.read(&r))
        });
        c.print(name)
    }
}
