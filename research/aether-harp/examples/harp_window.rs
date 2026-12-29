#![forbid(unsafe_code)]
//! Independent reduction on the n=32 narrow road. Keep the two material
//! characteristics in the active rectangle and prove a posteriori that
//! the omitted part never reached the yield speed. No beam is replayed.
use aether_harp::{Harp, Instrument, Pair, Setup, Spring};
use std::{env, fmt::Write, fs, path::PathBuf};
const N: usize = 32;
const H: f64 = 1. / N as f64;
const Y: f64 = 0.125;
const LEFT: usize = 28;
const WIDTH: usize = 8;
const STARTS: [usize; 2] = [392, 648];
const LENGTH: usize = 7;
const GAP: usize = STARTS[1] - STARTS[0] - LENGTH;
type Field = [f64; WIDTH];
struct Road {
    drive: [[Field; LENGTH]; 2],
    outside: f64,
}
impl Road {
    fn new(out: &mut String) -> Self {
        let mut s = Setup {
            n: N,
            ..Setup::default()
        };
        s.load.gear = 0.;
        let mut w = Harp::new(s).unwrap();
        let mut r = Self {
            drive: [[[0.; WIDTH]; LENGTH]; 2],
            outside: 0.,
        };
        for t in 0..24 * N {
            if STARTS.contains(&t) {
                assert_eq!(w.inventory().light(), 0.)
            }
            let window = STARTS.iter().position(|&x| (x..x + LENGTH).contains(&t));
            for i in 0..2 * N {
                let u = w.local_speed(i);
                if let (Some(b), true) = (window, (LEFT..LEFT + WIDTH).contains(&i)) {
                    r.drive[b][t - STARTS[b]][i - LEFT] = u;
                    writeln!(out, "{t},{i},{u:.16e}").unwrap();
                } else {
                    r.outside = r.outside.max(u.abs());
                }
            }
            w.step().unwrap();
        }
        assert!(r.outside < Y);
        r
    }
    fn press(&self, b: usize, a: Instrument, x: &mut [Pair; WIDTH]) -> f64 {
        let mut plus = [0.; WIDTH];
        let mut minus = [0.; WIDTH];
        let mut bound = 0.;
        for row in self.drive[b] {
            let mut largest = 0_f64;
            for k in 0..WIDTH {
                let u = row[k] + plus[k] + minus[k];
                let j = a.meet(&mut x[k], u, H).unwrap().j;
                plus[k] -= j;
                minus[k] -= j;
                largest = largest.max(j.abs());
            }
            plus.rotate_right(1);
            plus[0] = 0.;
            minus.rotate_left(1);
            minus[WIDTH - 1] = 0.;
            bound += 2. * largest;
        }
        bound
    }
}
fn side(a: Instrument, x: Pair) -> char {
    match a.confined(x) {
        -1 => 'L',
        1 => 'R',
        _ => 'O',
    }
}
struct Summary {
    states: String,
    floor: f64,
    w: usize,
    guard: f64,
    margin: f64,
    peak: f64,
}
impl Summary {
    fn new() -> Self {
        Self {
            states: String::new(),
            floor: f64::INFINITY,
            w: 0,
            guard: 0.,
            margin: f64::INFINITY,
            peak: 0.,
        }
    }
    // Integer indices are quarter units of the earlier map.
    fn run(&mut self, road: &Road, f: usize, w: usize, sparse: &mut String) {
        let omega = f as f64 / 64.;
        let d = w as f64 / (8000. * omega);
        let a = Instrument {
            spring: Spring::Wells { d, omega },
            ..Instrument::default()
        };
        a.validate(H).unwrap();
        let b = a.barrier().unwrap();
        let mut x = [a.initial(); WIDTH];
        let mut guard = road.press(0, a, &mut x);
        let one = x[3];
        let e1 = a.density(one) / b;
        let s1 = side(a, one);
        // Exact coasting iterations for every active recipient, including
        // the first one's internal motion between pulses. The impulses cannot
        // wrap around to the active rectangle within this separation.
        for _ in 0..GAP {
            for z in &mut x {
                a.meet(z, 0., H).unwrap();
            }
        }
        let before = x[3];
        guard += road.press(1, a, &mut x);
        let two = x[3];
        let e2 = a.density(two) / b;
        let s2 = side(a, two);
        assert!(guard + road.outside < Y - 1e-9);
        assert!(e1.is_finite() && e2.is_finite() && e1 >= 0. && e2 >= 0.);
        self.guard = self.guard.max(guard);
        self.margin = self.margin.min((e1 - 1.).abs()).min((e2 - 1.).abs());
        self.peak = self.peak.max(e2);
        self.states.push(s1);
        self.states.push(s2);
        if s2 == 'R' && e2 < self.floor {
            self.floor = e2;
            self.w = w;
        }
        if f % 4 == 0 && w % 4 == 0 && f <= 224 {
            writeln!(
                sparse,
                "{},{},{e1:.16e},{s1},{:.16e},{:.16e},{e2:.16e},{s2},{guard:.16e}",
                f / 4,
                w / 4,
                before.q / d,
                before.p / (omega * d)
            )
            .unwrap();
        }
    }
    fn record(&self, f: usize, r: &Road, rows: &mut String) {
        let minimum = if self.w > 0 { self.floor } else { -1. };
        writeln!(
            rows,
            "{f},{},{minimum:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{}",
            self.w, self.peak, r.outside, self.guard, self.margin, self.states
        )
        .unwrap();
    }
}
fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (path, sample) = match args.as_slice() {
        [p] => (p, false),
        [p, flag] if flag == "--sample" => (p, true),
        _ => panic!("harp_window NEW_DIRECTORY [--sample]"),
    };
    let path = PathBuf::from(path);
    fs::create_dir(&path).unwrap();
    let mut seeds = String::from("tick,site,u\n");
    let road = Road::new(&mut seeds);
    let mut sparse=String::from("frequency_id,width_id,first_energy,first_side,before_q,before_p,second_energy,second_side,bound\n");
    let mut rows = String::from("f,w,minimum,peak,outside,bound,margin,states\n");
    for f in 16..=1024 {
        if sample && ![16, 56, 224, 768, 1024].contains(&f) {
            continue;
        }
        let mut s = Summary::new();
        for w in 16..=224 {
            s.run(&road, f, w, &mut sparse);
        }
        s.record(f, &road, &mut rows);
    }
    for (name, data) in [("window", rows), ("seed", seeds), ("overlap", sparse)] {
        fs::write(path.join(format!("{name}.csv")), data).unwrap();
    }
}
