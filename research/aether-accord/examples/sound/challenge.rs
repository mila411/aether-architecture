use super::*;
use std::f64::consts::PI;

#[derive(Default)]
struct Response {
    first: f64,
    second: f64,
    minus: f64,
    vs_cold: f64,
    error: f64,
}

fn probe(c: &Circuit, x: Ray) -> Response {
    // These are distinct continuations, not copied light in one world.
    let mut lit = c.clone();
    let mut dark = c.clone();
    let mut cold = Circuit::new(c.wiring, c.flights[0].fields().len());
    let mut audit = Audit::default();
    let mut r = Response::default();
    for n in 0..192 {
        let beam = if n == 0 { [x; 2] } else { [DARK; 2] };
        let [a, b] = audit.run(&mut lit, beam).arms;
        let [z, w] = audit.run(&mut dark, [DARK; 2]).arms;
        let [fresh, _] = audit.run(&mut cold, beam).arms;
        let u = a + -z;
        let v = b + -w;
        r.first += u.energy();
        r.second += v.energy();
        r.minus += 0.5 * (v + -u).energy();
        r.vs_cold += 0.5 * (fresh + -u).energy();
    }
    r.error = audit.peak;
    r
}

pub(super) fn pulse(c: &Circuit) -> f64 {
    let r = probe(c, V * 0.25);
    r.minus / (r.first + r.second)
}

pub fn probes() {
    println!("wire,drive,after,shape,amplitude,q1,q2,gap,p_gap,k_gap,stored,du,dv,dminus,fraction,vs_cold,error");
    for w in [Wiring::Cross, Wiring::Cut, Wiring::Reverse] {
        for name in ["tone", "change", "phase", "loss", "dark"] {
            let (mut c, mut audit) = prepared(w, 2, [48, 16]);
            for k in 0..=BLOCKS {
                if k > 0 {
                    advance(&mut c, &mut audit, k - 1, |n| readout(name, n));
                }
                if ![0, 1, 2, 3, 4, 8, 16].contains(&k) {
                    continue;
                }
                let [a, b] = c.paths;
                for (shape, x) in [
                    ("H", H),
                    ("-H", -H),
                    ("iH", H.turn(1.)),
                    ("-iH", -H.turn(1.)),
                    ("V", V),
                    ("-V", -V),
                    ("iV", V.turn(1.)),
                    ("-iV", -V.turn(1.)),
                ] {
                    for amplitude in [1. / 128., 0.25] {
                        let r = probe(&c, x * amplitude);
                        println!(
                            "{},{name},{},{shape},{amplitude},{},{},{},{},{},{},{},{},{},{},{},{}",
                            w.name(),
                            k * WIDTH,
                            a.q,
                            b.q,
                            a.q - b.q,
                            a.p - b.p,
                            a.coupling() - b.coupling(),
                            c.energy(),
                            r.first,
                            r.second,
                            r.minus,
                            frac(r.minus, r.first + r.second),
                            r.vs_cold,
                            r.error.max(audit.peak)
                        );
                    }
                }
            }
        }
    }
}

pub fn aliases() {
    println!("turns,old_energy,q1,q2,k1,k2,rest_energy,tone_fraction,probe_fraction,first,second,vs_cold,error");
    for turns in [0., 0.25, 0.5, 1., 1.5, 2., 3., 4.] {
        let target = 2. * PI * turns;
        // A single paid front, followed by free motion in the dark.
        let e = target / (8. * DIRECT - target * DIRECT * DIRECT);
        let mut c = Circuit::new(Wiring::Cut, 2);
        let mut audit = Audit::default();
        audit.run(&mut c, [H * e.sqrt(), DARK]);
        for _ in 0..2048 {
            audit.run(&mut c, [DARK; 2]);
        }
        let [a, b] = c.paths;
        let rest = c.energy();
        let weak = H * (1. / 65536.);
        let r = probe(&c, weak);
        for _ in 0..512 {
            audit.run(&mut c, [weak; 2]);
        }
        let t = advance(&mut c, &mut audit, 0, |_| [weak; 2]);
        println!(
            "{turns},{e},{},{},{},{},{rest},{},{},{},{},{},{}",
            a.q,
            b.q,
            a.coupling(),
            b.coupling(),
            frac(t.minus, t.total()),
            frac(r.minus, r.first + r.second),
            r.first,
            r.second,
            r.vs_cold,
            r.error.max(audit.peak)
        );
    }
}

pub fn shocks() {
    println!("flight,mode,kind,epsilon,block,peak_gap,gap,energy,minus,fraction,moving,pump,error");
    for flight in [2, 8, 13, 34] {
        let (mut initial, mut audit) = prepared(Wiring::Cross, flight, [48, 48]);
        for _ in 0..512 {
            audit.run(&mut initial, [H; 2]);
        }
        for mode in ["closed", "cut", "replay"] {
            for kind in ["impulse", "bias"] {
                for eps in [-0.1, 0., 1e-8, 1e-6, 1e-4, 0.01, 0.1, 1.] {
                    let mut ordinary = initial.clone();
                    let mut c = initial.clone();
                    if mode == "cut" {
                        c.wiring = Wiring::Cut;
                    }
                    let mut pump = 0.;
                    let mut book = audit;
                    for k in 0..BLOCKS {
                        let mut b = Block::new(&c);
                        let mut peak = 0f64;
                        for i in 0..WIDTH {
                            let injected = if kind == "bias" || (k == 0 && i == 0) {
                                eps
                            } else {
                                0.
                            };
                            let x = [H * (1. + injected), H];
                            let r = if mode == "replay" {
                                let side = ordinary.contact([H; 2]).launched;
                                let old = c.energy();
                                let out = c.replace_taps(x, side);
                                book.book(old, power(x) + power(side), c.energy(), out.exported());
                                pump += power(side);
                                out
                            } else {
                                book.run(&mut c, x)
                            };
                            peak = peak.max((c.paths[0].q - c.paths[1].q).abs());
                            b.add(&c, r);
                        }
                        println!(
                            "{flight},{mode},{kind},{eps},{},{peak},{},{},{},{},{},{pump},{}",
                            k + 1,
                            c.paths[0].q - c.paths[1].q,
                            b.total(),
                            b.minus,
                            frac(b.minus, b.total()),
                            b.matched() as u8,
                            book.peak
                        );
                    }
                }
            }
        }
    }
}
