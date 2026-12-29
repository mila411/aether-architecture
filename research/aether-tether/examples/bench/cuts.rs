//! Copies of one unmodified bare road. The observer never sees this
//! choice of origin, the scale of an intervention or the other worlds.
use super::{at, edge, input::Road, lamp, MARK};
use aether_harp::Sum;
use aether_tether::{setups::setup, Material, Span, Spring, Tether};
use std::fmt::Write;

#[derive(Clone, Copy)]
struct Test {
    pass: &'static str,
    ends: bool,
    d: Material,
    q: usize,
    end: bool,
    shift: usize,
}
impl Test {
    fn new(pass: &'static str, ends: bool, d: Material) -> Self {
        Self {
            pass,
            ends,
            d,
            q: 4,
            end: false,
            shift: 0,
        }
    }
    fn id(self) -> String {
        let [l, r] = self.d.spans;
        let b = self.d.receiver;
        format!(
            "{},{},{},{},{},{},{},{},{},{},{}",
            self.pass,
            if self.ends { "ends" } else { "line" },
            l.length,
            r.length,
            r.impedance(),
            b.mass,
            b.stiffness,
            b.grip,
            self.q,
            edge(self.end),
            self.shift
        )
    }

    fn prepare(self, t: &Road) -> Result<Prepared, &'static str> {
        let rate = t.n * self.q;
        let [l, r] = self.d.spans.map(|s| s.cells(rate).unwrap());
        let mut a = Tether::new(t.start, self.d, rate, self.end).unwrap();
        let mut light = lamp();
        let (mut hit, mut stop, mut speed) = (0, 0, 0.);
        let mut reached = false;
        let mut target = 0;
        for j in 1..=48 * rate {
            let s = at(&mut a, t, 3, j, self.q, &mut light);
            if let Some((v, _)) = s.strike {
                assert!(hit == 0 && v > 0.);
                hit = j;
                speed = v;
            }
            if hit == 0 {
                continue;
            }
            if stop == 0 && a.striker() == 0. {
                stop = j
            }
            if s.far != 0. {
                reached = true
            }
            if a.reading() && (!self.ends || a.pointer().x.abs() >= MARK) {
                return Err("prior");
            }
            if stop == 0 {
                continue;
            }
            let ready = if self.ends { a.reading() } else { a.quiet() };
            let earliest = if self.ends {
                (stop + l + r).max(hit + 2 * l + 3 * rate / 16)
            } else {
                stop + l + r
            };
            if j >= earliest && ready && target == 0 {
                target = j + self.shift * self.q;
            }
            if j != target {
                continue;
            }
            if !ready || !reached {
                return Err("unavailable");
            }
            if a.recipient_energy() == 0. {
                return Err("spent");
            }
            if j > (t.next - 1) * self.q {
                return Err("late");
            }
            if a.line_totals()[0] == 0. {
                return Err("empty");
            }
            if self.ends && a.pointer().energy(1., 0.4) == 0. {
                return Err("absent");
            }
            return Ok(Prepared { tick: j, a, speed });
        }
        Err("horizon")
    }
}

struct Prepared {
    tick: usize,
    a: Tether,
    speed: f64,
}
struct Branch {
    body: Tether,
    first: usize,
    x: f64,
    positive: usize,
    negative: usize,
    high: f64,
    low: f64,
    peak: usize,
    removed: f64,
    impulse: f64,
    heat: Sum,
}
impl Branch {
    fn new(s: &Prepared, test: Test, scale: [f64; 2]) -> Self {
        let [p, r] = scale;
        let a = &s.a;
        let body = if test.ends {
            a.ends_only(p, r)
        } else {
            a.separate(p, r)
        }
        .unwrap();
        let impulse = |m: &Tether| {
            m.line_totals()[1] + m.pointer().v + test.d.receiver.mass * m.recipient().v
        };
        let removed = a.energy() - body.energy();
        let dp = impulse(a) - impulse(&body);
        let mut b = Self {
            body,
            removed,
            impulse: dp,
            first: 0,
            x: 0.,
            positive: 0,
            negative: 0,
            high: 0.,
            low: 0.,
            peak: 0,
            heat: Sum::default(),
        };
        b.sample(s.tick);
        b
    }
    fn sample(&mut self, j: usize) -> f64 {
        let x = self.body.pointer().x;
        if self.body.reading() {
            if self.first == 0 && x.abs() >= MARK {
                self.first = j;
                self.x = x
            }
            if self.positive == 0 && x >= MARK {
                self.positive = j
            }
            if self.negative == 0 && x <= -MARK {
                self.negative = j
            }
            if x > self.high {
                self.high = x;
                self.peak = j
            }
            self.low = self.low.min(x)
        }
        x
    }
    fn advance(&mut self, j: usize) -> f64 {
        self.heat.add(self.body.step().unwrap().heat());
        self.sample(j)
    }
}

pub struct Tables {
    pub search: String,
    pub cuts: String,
    pub branches: String,
    pub mix: String,
}
const CASE: &str = "pass,split,l,r,z,mass,k,g,q,edge,shift";
const OUT: &str = "status,tick,first,x,full,one,two,background,strong";
const NAMES: [&str; 8] = [
    "intact", "one", "two", "base", "flip2", "flip1", "scale1", "scale2",
];
impl Tables {
    fn new() -> Self {
        Self{
            search:format!("{CASE},{OUT}\n"),
            cuts:format!("{CASE},{OUT},speed,path,e_one,e_two,ptr,v,y,u,at_one,at_two,at_base,nonadd,peak_nonadd,road_delta,road_first,ordinary_x\n"),
            branches:format!("{CASE},copy,f1,f2,removed,impulse,first,x,positive,negative,peak,high,low,heat,error\n"),
            mix:"split,tick,intact,one,two,base,flip2,flip1,scale1,scale2,ordinary\n".into(),
        }
    }
    fn run(&mut self, t: &Road, test: Test, grid: bool) {
        let id = test.id();
        let s = match test.prepare(t) {
            Ok(s) => s,
            Err(tag) => {
                if grid {
                    writeln!(self.search, "{id},{tag},0,0,0,0,0,0,0,0").unwrap()
                } else {
                    writeln!(self.cuts, "{id},{tag},0,0,0,0,0,0,0,0{}", ",0".repeat(16)).unwrap()
                }
                return;
            }
        };
        let cut = s.tick;
        let a = &s.a;
        let path = a.line_totals()[0];
        let p = a.pointer();
        let y = a.recipient();
        let one = if test.ends { p.energy(1., 0.4) } else { path };
        let two = a.recipient_energy();
        let scales = [
            [1., 1.],
            [1., 0.],
            [0., 1.],
            [0., 0.],
            [1., -1.],
            [-1., 1.],
            [((one + two) / one).sqrt(), 0.],
            [0., ((one + two) / two).sqrt()],
        ];
        let mut worlds = scales
            .iter()
            .take(if grid { 4 } else { 8 })
            .map(|&f| Branch::new(&s, test, f))
            .collect::<Vec<_>>();
        let mut ordinary = a.clone();
        let mut light = lamp();
        let mut original = (0, 0.);
        let mut diff = 0f64;
        let mut extra = 0f64;
        let mut at_mark = [0.; 4];
        let mut values = [0.; 8];
        let horizon = 48 * t.n * test.q;
        for j in cut..=horizon {
            for (b, x) in worlds.iter_mut().zip(&mut values) {
                *x = if j == cut {
                    b.body.pointer().x
                } else {
                    b.advance(j)
                };
            }
            let [both, x, z, base, ..] = values;
            let defect = both - x - z + base;
            extra = extra.max(defect.abs());
            if j == worlds[0].first {
                at_mark = [x, z, base, defect]
            }
            if j != cut {
                at(&mut ordinary, t, 3, j, test.q, &mut light);
            }
            let xo = ordinary.pointer().x;
            if original.0 == 0 && ordinary.reading() && xo.abs() >= MARK {
                original = (j, xo)
            }
            diff = diff.max((xo - both).abs());
            if test.pass == "selected" && (j % 4 == 0 || j == cut || j == worlds[0].first) {
                let [_, _, _, _, f, g, h, i] = values;
                writeln!(
                    self.mix,
                    "{},{j},{both:e},{x:e},{z:e},{base:e},{f:e},{g:e},{h:e},{i:e},{xo:e}",
                    if test.ends { "ends" } else { "line" }
                )
                .unwrap();
            }
        }
        let f = &worlds[0];
        let strong = f.x >= MARK
            && worlds[1..4].iter().all(|s| s.positive == 0)
            && original == (f.first, f.x)
            && diff == 0.;
        let row = format!(
            "{id},ok,{cut},{},{:e},{:e},{:e},{:e},{:e},{}",
            f.first, f.x, f.high, worlds[1].high, worlds[2].high, worlds[3].high, strong as u8
        );
        if grid {
            writeln!(self.search, "{row}").unwrap()
        } else {
            let [x, z, b, de] = at_mark;
            writeln!(self.cuts,"{row},{:e},{path:e},{one:e},{two:e},{:e},{:e},{:e},{:e},{x:e},{z:e},{b:e},{de:e},{extra:e},{diff:e},{},{:e}",
                s.speed,p.x,p.v,y.x,y.v,original.0,original.1).unwrap()
        }
        let initial = s.a.energy();
        for (i, b) in worlds.iter().enumerate() {
            let [p, r] = scales[i];
            let ee = (1. - p * p) * one + (1. - r * r) * two;
            let dp = (1. - p)
                * if test.ends {
                    a.pointer().v
                } else {
                    a.line_totals()[1]
                }
                + (1. - r) * test.d.receiver.mass * a.recipient().v;
            let err = b.body.energy() + b.removed + b.heat.get() - initial;
            assert!(
                (ee - b.removed).abs() < 1e-15
                    && (dp - b.impulse).abs() < 1e-13
                    && err.abs() < 1e-13
            );
            if !grid {
                writeln!(
                    self.branches,
                    "{id},{},{p:e},{r:e},{:e},{:e},{},{:e},{},{},{},{:e},{:e},{:e},{err:e}",
                    NAMES[i],
                    b.removed,
                    b.impulse,
                    b.first,
                    b.x,
                    b.positive,
                    b.negative,
                    b.peak,
                    b.high,
                    b.low,
                    b.heat.get()
                )
                .unwrap()
            }
        }
    }
}

fn pilots(t: &Road, b: &mut Tables) {
    type Grid<'a> = (
        &'a str,
        &'a [f64],
        &'a [f64],
        &'a [f64],
        &'a [f64],
        &'a [f64],
    );
    let grid: [Grid<'static>; 3] = [
        (
            "pilot",
            &[1.375, 1.75, 2.375],
            &[0.25, 0.625, 1.25],
            &[6.5, 7., 8., 9.],
            &[1., 4.],
            &[8., 32., 128.],
        ),
        (
            "refine",
            &[1.375, 1.5],
            &[0.625, 0.75, 0.875],
            &[8., 8.5],
            &[4., 6., 8., 12., 16.],
            &[12., 24., 32., 48., 64., 96.],
        ),
        (
            "hands",
            &[1.3125],
            &[0.875, 1.125, 1.375, 1.5],
            &[6.25, 6.5, 6.75, 7., 7.25, 7.5],
            &[8., 16., 32., 48.],
            &[4., 12., 24., 48.],
        ),
    ];
    for (pass, left, right, z, m, k) in grid {
        for &l in left {
            for &r in right {
                for &z in z {
                    for &mass in m {
                        for &stiffness in k {
                            let d = Material {
                                spans: [Span::new(l, 8., 1.), Span::new(r, z, 1.)],
                                receiver: Spring {
                                    mass,
                                    stiffness,
                                    grip: 0.5,
                                },
                                ..Material::default()
                            };
                            b.run(t, Test::new(pass, pass == "hands", d), true)
                        }
                    }
                }
            }
        }
    }
}
pub fn study(t: &Road, small: bool) -> Tables {
    let mut b = Tables::new();
    if !small {
        pilots(t, &mut b)
    }
    for (name, ends) in [("phantom", false), ("duet", true)] {
        let d = setup(name).unwrap();
        let choice = Test::new("selected", ends, d);
        b.run(t, choice, false);
        if small {
            continue;
        }
        for q in [2, 4, 8, 16, 32] {
            for end in [false, true] {
                if q != 4 || end {
                    b.run(
                        t,
                        Test {
                            pass: "clock",
                            q,
                            end,
                            ..choice
                        },
                        false,
                    )
                }
            }
        }
        for shift in 1..=128 {
            b.run(
                t,
                Test {
                    pass: "delay",
                    shift,
                    ..choice
                },
                false,
            )
        }
        for g in 16..=24 {
            if g != 20 {
                let mut m = d;
                m.receiver.grip = g as f64 / 40.;
                b.run(t, Test::new("grip", ends, m), false);
            }
        }
        for sign in [-1., 1.] {
            for i in 0..5 {
                let mut m = d;
                let change = 1. + sign / 20.;
                match i {
                    0 | 1 => m.spans[i].length += sign / 16.,
                    2 => {
                        m.spans[1] =
                            Span::new(d.spans[1].length, d.spans[1].impedance() * change, 1.)
                    }
                    3 => m.receiver.mass *= change,
                    _ => m.receiver.stiffness *= change,
                }
                b.run(t, Test::new("material", ends, m), false)
            }
        }
    }
    b
}
