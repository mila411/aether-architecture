use super::*;
use encounters::Word;

#[derive(Clone, Copy)]
struct Setting {
    g: f64,
    lag: [usize; 2],
    amp: [f64; 2],
    rest: [usize; 2],
    mode: [Ray; 5],
}

const BASE: Setting = Setting {
    g: -1.,
    lag: [8; 2],
    amp: [8.; 2],
    rest: [1024; 2],
    mode: [H; 5],
};

impl Setting {
    fn exposure(self, i: usize, order: i32, b: &mut Vane, cost: &mut Book) -> f64 {
        let word = Word {
            lag: self.lag[i],
            order,
            rest: self.rest[i],
            pulse: H * self.amp[i],
        };
        let mut out = 0.;
        for n in 0..word.len() {
            let mut x = QUIET;
            if n == 0 {
                x[1] = self.mode[i * 2] * self.amp[i];
            }
            if n == word.lag {
                x[2] = self.mode[i * 2 + 1] * self.amp[i];
            }
            if order < 0 {
                x = mirror(x);
            }
            out += cost.step(b, x)[0].energy();
        }
        out
    }
    fn ready(self, first: i32, second: i32) -> Reading {
        let mut vane = Vane::new(self.g);
        let mut book = Book::default();
        self.exposure(0, first, &mut vane, &mut book);
        let old = vane.mouths[0].q;
        let residue = vane.energy();
        let common = self.exposure(1, second, &mut vane, &mut book);
        Reading {
            vane,
            book,
            old,
            residue,
            common,
        }
    }
}

#[derive(Clone, Copy)]
struct Reading {
    vane: Vane,
    book: Book,
    old: f64,
    residue: f64,
    common: f64,
}

fn pilot(mut link: impl FnMut(Front) -> Front, light: Ray, period: usize) -> (f64, f64) {
    let (mut home, mut other) = (0., 0.);
    for n in 0..period {
        let [a, b, c] = link(if n == 0 { [light, DARK, DARK] } else { QUIET });
        home += a.energy();
        other += b.energy() + c.energy();
    }
    (home, other)
}

impl Reading {
    fn query(&mut self, light: Ray, period: usize) -> (f64, f64) {
        pilot(|x| self.book.step(&mut self.vane, x), light, period)
    }
}

struct Sequence(u64);
impl Sequence {
    // Reproducible finite designs. Draws belong to the light bench only.
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn span(&mut self, lo: usize, count: usize) -> usize {
        lo + (self.unit() * count as f64) as usize
    }
    fn vary(&mut self, f: f64) -> f64 {
        1. + (2. * self.unit() - 1.) * f
    }
    fn carrier(&mut self) -> Ray {
        let (s, c) = (self.unit() * std::f64::consts::TAU).sin_cos();
        phase(H, self.unit() * std::f64::consts::TAU) * c
            + phase(V, self.unit() * std::f64::consts::TAU) * s
    }
    fn setting(&mut self, case: &str) -> Setting {
        let mut s = BASE;
        if case == "nominal" {
            return s;
        }
        s.mode = std::array::from_fn(|_| self.carrier());
        match case {
            "phase" => {}
            "timing" | "near" | "broad" => {
                let broad = case == "broad";
                for i in 0..2 {
                    s.lag[i] = if broad {
                        self.span(1, 24)
                    } else {
                        self.span(6, 7)
                    };
                    s.rest[i] = if broad {
                        self.span(0, 129)
                    } else {
                        self.span(256, 769)
                    };
                }
                if case != "timing" {
                    let r = if broad { 0.25 } else { 0.05 };
                    s.amp = [8. * self.vary(r), 8. * self.vary(r)];
                    s.g = -self.vary(r);
                }
            }
            "one_even" => {
                s.mode = [H; 5];
                s.lag[0] = 0;
            }
            "two_even" => {
                s.mode = [H; 5];
                s.lag[1] = 0;
            }
            _ => unreachable!(),
        }
        s
    }
}

pub fn range() {
    println!("case,sample,gain,a1,a2,lag1,lag2,rest1,rest2,relation,q1,residue,motion,during,dose2,before,home,sides,eye,dose,escaped,heat,stored,error,mirror_errors");
    for case in [
        "nominal", "phase", "timing", "near", "broad", "one_even", "two_even",
    ] {
        let mut seq = Sequence(805);
        let n = if matches!(case, "nominal" | "one_even" | "two_even") {
            1
        } else {
            128
        };
        for sample in 1..=n {
            let setting = seq.setting(case);
            let Setting {
                g,
                lag: [d, e],
                amp: [u, v],
                rest: [x, y],
                mode,
            } = setting;
            for second in [1, -1] {
                let mut r = setting.ready(1, second);
                let mut twin = setting.ready(-1, -second);
                let mut mismatch = usize::from(
                    r.vane.mouths != mirror(twin.vane.mouths)
                        || r.common != twin.common
                        || r.old != twin.old,
                );
                let before = r.vane.energy();
                let motion = r.vane.mouths[0].q - r.old;
                let (home, away) = r.query(mode[4], 257);
                let opposite = twin.query(mode[4], 257);
                mismatch += usize::from(
                    (home, away) != opposite || r.vane.mouths != mirror(twin.vane.mouths),
                );
                let cost = r.book;
                println!("{case},{sample},{g},{u},{v},{d},{e},{x},{y},{second},{},{},{motion},{},{},{before},{home},{away},{},{},{},{},{},{},{mismatch}",r.old,r.residue,r.common,2.*v*v,r.vane.mouths[0].q,cost.dose,cost.out,cost.heat,r.vane.energy(),cost.peak);
            }
        }
    }
}

pub fn wear() {
    println!("relation,amplitude,period,read,gap,eye,held,home,sides,travel,dose,escaped,heat,stored,error");
    for second in [1, -1] {
        let initial = BASE.ready(1, second);
        for amp in [0., 0.25, 1., 2., 4.] {
            for period in [1, 8, 64, 512] {
                let mut r = initial;
                for n in 1..=256 {
                    let before = gap(&r.vane);
                    let q = r.vane.mouths[0].q;
                    let held = r.vane.energy();
                    let (a, b) = r.query(H * amp, period);
                    let cost = r.book;
                    println!(
                        "{second},{amp},{period},{n},{before},{q},{held},{a},{b},{},{},{},{},{},{}",
                        r.vane.mouths[0].q - q,
                        cost.dose,
                        cost.out,
                        cost.heat,
                        r.vane.energy(),
                        cost.peak
                    );
                }
            }
        }
    }
}

/// The orbit experiments branch from a complete, continuously exposed body.
pub(super) fn written(order: i32) -> (Vane, Book) {
    let r = BASE.ready(1, order);
    (r.vane, r.book)
}
