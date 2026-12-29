#![forbid(unsafe_code)]
//! Can the first mark be correct on an actual early history and also
//! report one when the spring was never present, using the same scale?
#[path = "../../aether-reprise/examples/book/input.rs"]
mod input;
#[path = "bench/phase.rs"]
mod phase;
use aether_harp::{Reading, Sum};
use aether_tether::{setups::setup, Material, Span, Spring, Tether};
use input::{Road, HIST};
use std::{env, fmt::Write, fs, path::Path};

const MARK: f64 = 1e-5;

struct Source<'a> {
    t: &'a Road,
    q: usize,
    end: bool,
}
struct Run {
    a: Tether,
    max: f64,
    min: f64,
    first: usize,
    x: f64,
    hit: usize,
    cut: usize,
    positive: usize,
    negative: usize,
    loss: Sum,
    initial: f64,
}
impl Run {
    fn from(a: Tether) -> Self {
        let initial = a.energy();
        Self {
            a,
            max: 0.,
            min: 0.,
            first: 0,
            x: 0.,
            hit: 0,
            cut: 0,
            positive: 0,
            negative: 0,
            loss: Sum::default(),
            initial,
        }
    }
    fn tick(&mut self, j: usize) {
        let s = self.a.step().unwrap();
        if s.strike.is_some() {
            assert_eq!(self.hit, 0);
            self.hit = j;
        }
        self.loss.add(s.heat());
        if self.a.reading() {
            let x = self.a.pointer().x;
            self.max = self.max.max(x);
            self.min = self.min.min(x);
            if self.first == 0 && x.abs() >= MARK {
                self.first = j;
                self.x = x;
            }
            if self.positive == 0 && x >= MARK {
                self.positive = j
            }
            if self.negative == 0 && x <= -MARK {
                self.negative = j
            }
        }
    }
    fn error(&self) -> f64 {
        let diff = self.a.energy() + self.loss.get() - self.initial;
        assert!(diff.abs() < 1e-11);
        diff
    }
}
impl Source<'_> {
    fn rate(&self) -> usize {
        self.t.n * self.q
    }
    fn advance(&self, r: &mut Run, i: usize, j: usize, input: &mut Reading) {
        if (j - 1) % self.q == 0 {
            let x = self.t.planes[(j - 1) / self.q + 1][i];
            input.received[0] = x;
            r.a.absorb(input, self.t.n).unwrap();
            r.initial += x;
        }
        r.tick(j)
    }
    fn make(&self, d: Material, i: usize, until: usize, delay: usize) -> Run {
        let mut r = Run::from(Tether::new(self.t.start, d, self.rate(), self.end).unwrap());
        let mut input = beam();
        for j in 1..=until {
            self.advance(&mut r, i, j, &mut input);
            if delay > 0 && r.hit > 0 && j == r.hit + delay {
                r.cut = j;
                break;
            }
        }
        r.error();
        assert_eq!(r.hit.div_ceil(self.q), self.t.hit[i]);
        r
    }
}
fn beam() -> Reading {
    Reading {
        received: vec![0.],
        ..Reading::default()
    }
}
fn travel(d: Material, rate: usize) -> usize {
    d.spans.into_iter().map(|s| s.cells(rate).unwrap()).sum()
}
fn branches(r: &Tether) -> [Run; 4] {
    [(1., 1.), (1., 0.), (0., 1.), (0., 0.)].map(|(p, f)| Run::from(r.ends_only(p, f).unwrap()))
}
fn full_probe(out: &mut String, s: &Source<'_>) {
    for b in [0.3125, 0.5, 0.75] {
        for mass in [12., 24., 36., 48., 64.] {
            for stiffness in [0.5, 2., 4., 8., 16., 24.] {
                for grip in [0.51, 0.525] {
                    let d = Material {
                        spans: [Span::new(1., 8., 1.), Span::new(b, 8., 1.)],
                        receiver: Spring {
                            mass,
                            stiffness,
                            grip,
                        },
                        ..Material::default()
                    };
                    for offset in [0.25, 0.5, 0.75] {
                        let id = format!("{b},{mass},{stiffness},{grip},{offset}");
                        let delay = 2 * travel(d, s.rate()) + (offset * s.rate() as f64) as usize;
                        let mut r = s.make(d, 3, 48 * s.rate(), delay);
                        let c = r.cut;
                        if r.first != 0 || !r.a.reading() || r.a.recipient_energy() == 0. {
                            writeln!(out, "{id},{c},skip,{},{:e},0,0,0,0,0,0", r.first, r.x)
                                .unwrap();
                            continue;
                        }
                        let mut arms = branches(&r.a);
                        let mut light = beam();
                        for j in c + 1..=48 * s.rate() {
                            s.advance(&mut r, 3, j, &mut light);
                            for a in &mut arms {
                                a.tick(j)
                            }
                            assert_eq!(arms[0].a.pointer(), r.a.pointer());
                        }
                        for a in &arms {
                            a.error();
                        }
                        let [_, left, right, base] = arms;
                        let limit = left.max.max(right.max).max(base.max);
                        let strong = r.x >= MARK && limit < MARK;
                        let margin = (r.max / MARK - 1.).min(1. - limit / MARK);
                        writeln!(
                            out,
                            "{id},{c},ok,{},{:e},{:e},{:e},{:e},{:e},{margin:e},{}",
                            r.first, r.x, r.max, left.max, right.max, base.max, strong as u8
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}
fn experiment(out: &mut String, s: &Source<'_>, offset: usize) {
    let d = setup("cross").unwrap();
    let end = 48 * s.rate();
    let cells = travel(d, s.rate());
    let delay = 2 * cells + offset * s.q;
    let id = format!("{offset},{},{}", s.q, if s.end { "end" } else { "start" });
    for (i, name) in HIST.iter().enumerate() {
        let a = s.make(d, i, end, 0);
        assert!(s.t.side[i] * if i < 2 { -1 } else { 1 } > 0);
        writeln!(
            out,
            "{id},{name},{name},road,0,0,0,0,0,0,0,0,0,{},{:e},{},{},{:e},{:e},{:e},0,0,0,0,0",
            a.first,
            a.x,
            a.positive,
            a.negative,
            a.min,
            a.max,
            a.error()
        )
        .unwrap()
    }
    let bare = s.make(d, 3, end, delay);
    let cut = bare.cut;
    let late = s.make(d, 2, cut, 0);
    assert!(bare.first == 0 && late.first == 0 && cut <= (s.t.next - 1) * s.q);
    let mut swap = [bare.a.clone(), late.a.clone()];
    let [x, y] = &mut swap;
    x.swap_recipient(y).unwrap();
    assert_eq!(x.recipient(), late.a.recipient());
    assert_eq!(y.recipient(), bare.a.recipient());
    let pair_balance = swap[0].energy() + swap[1].energy() - bare.a.energy() - late.a.energy();
    assert!(pair_balance.abs() < 1e-15);
    for (i, r) in [&bare, &late].into_iter().enumerate() {
        let p = r.a.pointer();
        let orig = r.a.recipient();
        assert!(p.x.abs() < MARK && r.a.recipient_energy() > 0. && r.a.reading());
        for (k, a) in [&r.a, &swap[i]].into_iter().enumerate() {
            let name = HIST[3 - i];
            let source = HIST[3 - (i ^ k)];
            let z = a.recipient();
            let energy = r.a.recipient_energy() - a.recipient_energy();
            let impulse = d.receiver.mass * (orig.v - z.v);
            assert_eq!(a.line_totals(), r.a.line_totals());
            assert_eq!(a.local(), r.a.local());
            let mut b = branches(a);
            let mut ordinary = Run::from(r.a.clone());
            let mut light = beam();
            let mut changed = 0;
            let mut defect = 0f64;
            let mut max_delta = 0f64;
            for j in cut + 1..=end {
                s.advance(&mut ordinary, 3 - i, j, &mut light);
                for c in &mut b {
                    c.tick(j)
                }
                let ptr = |n: usize| b[n].a.pointer();
                if j <= cut + cells {
                    assert_eq!(ptr(0), ptr(1));
                    assert_eq!(ptr(2), ptr(3));
                    assert_eq!(ptr(0), ordinary.a.pointer())
                }
                if ptr(0) != ordinary.a.pointer() && changed == 0 {
                    changed = j
                }
                max_delta = max_delta.max((ptr(0).x - ordinary.a.pointer().x).abs());
                defect = defect.max((ptr(0).x - ptr(1).x - ptr(2).x + ptr(3).x).abs());
            }
            if k == 0 {
                assert_eq!(changed, 0)
            }
            for (c, part) in b.iter().zip(["both", "pointer", "recipient", "line"]) {
                let removed = a.energy() - c.initial;
                let taken = if matches!(part, "recipient" | "line") {
                    p.v
                } else {
                    0.
                } + if matches!(part, "pointer" | "line") {
                    d.receiver.mass * z.v
                } else {
                    0.
                };
                writeln!(out,"{id},{name},{source},{part},{cut},{:e},{:e},{:e},{:e},{:e},{energy:e},{impulse:e},{pair_balance:e},{},{:e},{},{},{:e},{:e},{:e},{changed},{max_delta:e},{defect:e},{removed:e},{taken:e}",
                    p.x,p.v,z.x,z.v,a.line_totals()[0],c.first,c.x,c.positive,c.negative,c.min,c.max,c.error()).unwrap()
            }
        }
    }
}
fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let small = args.first().is_some_and(|a| a == "--sample");
    let a = &args[usize::from(small)..];
    assert!(
        matches!(a.len(), 1 | 2),
        "tether_cross [--sample] NEW_DIR [BASE]"
    );
    let root = Path::new(&a[0]);
    let list = input::read(a.get(1).map_or(Path::new("docs/witness"), Path::new));
    let t = list.iter().find(|r| r.base()).unwrap();
    assert_eq!(t.key(), "base,64");
    let s = Source {
        t,
        q: 4,
        end: false,
    };
    let mut grid =
        "r,mass,k,g,offset,tick,status,first,x,high,pointer,recipient,line,margin,strong\n"
            .to_string();
    let mut result="offset,q,edge,past,source,copy,tick,ptr,v,y,u,path,exchange,impulse,balance,first,x,positive,negative,low,high,error,changed,max_delta,nonadd,removed,taken\n".to_string();
    if !small {
        full_probe(&mut grid, &s)
    }
    for q in [2, 4, 8, 16, 32] {
        for end in [false, true] {
            if !small || q == 4 && !end {
                for offset in [48, 56] {
                    experiment(&mut result, &Source { t, q, end }, offset)
                }
            }
        }
    }
    if !small {
        for offset in (2..=138).step_by(2) {
            if ![48, 56].contains(&offset) {
                experiment(&mut result, &s, offset)
            }
        }
    }
    let phases = phase::collect(&s, small);
    fs::create_dir(root).unwrap();
    fs::write(root.join("phase.csv"), phases).unwrap();
    fs::write(root.join("exchange.csv"), result).unwrap();
    fs::write(root.join("calibration.csv"), grid).unwrap()
}
