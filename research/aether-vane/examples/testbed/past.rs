use super::*;
use aether_accord::Accord;
use std::f64::consts::TAU;

// Only this historical preparation uses Accord's old calibrated hardware.
#[derive(Clone, Copy)]
struct Past {
    eye: Section,
    paths: [Section; 2],
    dose: f64,
    lost: f64,
    peak: f64,
}
fn past(dwell: usize, sign: i32) -> Past {
    let mut a = Accord::default();
    let (mut input, mut losses, mut error) = (0., 0., 0f64);
    for n in 1..=128 + dwell + 1024 {
        let [u, v] = if n == 129 {
            [H, phase(-H, -TAU * 1e-8)]
        } else if n <= 128 + dwell {
            [H, -H]
        } else {
            [DARK; 2]
        };
        let x = if sign > 0 { [u, v] } else { [-v, -u] };
        let supply = u.energy() + v.energy();
        let before = a.energy();
        let t = a.contact(x);
        input += supply;
        losses += t.exported();
        error = error.max((before + supply - t.exported() - a.energy()).abs());
    }
    Past {
        eye: a.mark,
        paths: a.pair.paths,
        dose: input,
        lost: losses + a.pair.flights.iter().map(Guide::energy).sum::<f64>(),
        peak: error,
    }
}

/// Equal doses. For a neutral junction the two fronts arrive together.
/// For exchanged junctions reverse their order. Illuminate only one
/// common mouth from here on.
fn earlier(g: f64, sign: i32, pump: usize) -> (Vane, Book) {
    let mut a = Vane::new(g);
    let mut cost = Book::default();
    let pair = match sign {
        0 => [[DARK, H, H], QUIET],
        1 => [[DARK, H, DARK], [DARK, DARK, H]],
        _ => [[DARK, DARK, H], [DARK, H, DARK]],
    };
    for x in pair {
        cost.step(&mut a, x);
    }
    for _ in 0..pump {
        cost.step(&mut a, [H, DARK, DARK]);
    }
    for _ in 0..1024 {
        cost.step(&mut a, QUIET);
    }
    (a, cost)
}

fn stop(s: &mut Section) -> f64 {
    let e = s.energy();
    s.p = 0.;
    s.held = DARK;
    e
}

#[derive(Clone, Copy)]
struct Trial {
    old: Past,
    g: f64,
    pump: usize,
    order: i32,
    compact: bool,
    drain: bool,
    probe: Ray,
}
impl Trial {
    fn measure(self, dwell: usize, sign: i32) {
        let Self {
            old,
            g,
            pump,
            order,
            compact,
            drain,
            probe,
        } = self;
        let mut t = Triangle::new(g, [2; 3]);
        let [b, c] = old.paths;
        let mut writer = Book::default();
        if compact {
            t.bodies[0].mouths = [old.eye, b, c];
        } else {
            let (lens, mut paid) = earlier(g, order, pump);
            t.bodies[0] = lens;
            paid.out += lens.mouths[0].energy();
            writer = paid;
            t.bodies[0].mouths[0] = old.eye;
            t.bodies[1].mouths[0] = b;
            t.bodies[2].mouths[0] = c;
        }
        let residue = t.energy();
        let mut dump = 0.;
        if drain {
            for mouth in t.bodies.iter_mut().flat_map(|b| &mut b.mouths) {
                dump += stop(mouth);
            }
        }
        let lean = gap(&t.bodies[0]);
        let mut book = Book::default();
        let (mut early, mut first, mut impulse, mut power, mut observed) = (0., DARK, 0., 0., 0.);
        for n in 0..=256 {
            let x = if n == 0 { [probe, DARK, DARK] } else { QUIET };
            let y = book.frame(&mut t, x);
            observed += y[0].energy();
            if n < 4 {
                early += y[0].energy();
            }
            if n == 4 {
                first = y[0];
                impulse = t.eye().p;
                power = y[0].energy();
            }
        }
        let [u, v, _, _] = first.components();
        let cost = old.dose + writer.dose + book.dose;
        let spent = old.lost + writer.out + writer.heat + book.out + book.heat + dump;
        let style = if compact { "common" } else { "bridge" };
        let error = book.peak.max(writer.peak).max(old.peak);
        println!("{style},{dwell},{sign},{g},{pump},{order},{},{},{},{},{},{lean},{residue},{dump},{early},{u},{v},{power},{impulse},{observed},{},{},{cost},{spent},{},{error}",
           u8::from(drain),probe.energy(),b.q,c.q,old.eye.q,t.eye().q,t.eye().q-old.eye.q,t.energy());
    }
}

const HEAD:&str="mount,dwell,past,gain,pump,order,drain,probe,b,c,eye,lean,residue,dump,before_echo,real4,imag4,energy4,p4,observed,final_eye,travel,dose,spent,stored,error";

pub fn legacy() {
    println!("{HEAD}");
    for sign in [1, -1] {
        let old = past(512, sign);
        for g in [1., 0., -1., 0.25] {
            for pump in [0, 64, 128, 256, 384, 512, 576, 640, 704, 768, 896, 1024] {
                for order in [-1, 0, 1] {
                    for drain in [false, true] {
                        let t = Trial {
                            old,
                            g,
                            pump,
                            order,
                            compact: false,
                            drain,
                            probe: H,
                        };
                        t.measure(512, sign);
                        if pump == 0 && order == 0 {
                            Trial { compact: true, ..t }.measure(512, sign);
                        }
                    }
                }
            }
        }
    }
}

pub fn drift() {
    println!("{HEAD}");
    for dwell in [128, 256, 512, 513, 528, 544, 576, 600, 672, 768, 1024] {
        for sign in [1, -1] {
            let old = past(dwell, sign);
            for order in [-1, 0, 1] {
                for probe in [DARK, H * 0.1, H, H * 2., H * 4.] {
                    Trial {
                        old,
                        g: 1.,
                        pump: 640,
                        order,
                        compact: false,
                        drain: true,
                        probe,
                    }
                    .measure(dwell, sign);
                }
            }
        }
    }
}
