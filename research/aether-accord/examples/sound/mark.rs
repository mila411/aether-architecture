use super::*;
use aether_accord::register::Transfer;
use std::f64::consts::TAU;

fn light(angle: f64) -> Ray {
    if angle == 0. {
        H
    } else if angle == 0.5 || angle == -0.5 {
        -H
    } else if angle == 0.25 {
        H.turn(1.)
    } else if angle == -0.25 {
        H.turn(-1.)
    } else {
        phase(H, TAU * angle)
    }
}

fn alter(x: Light, kind: &str) -> Light {
    let [a, b] = x;
    let relative = |theta| [a, phase(b, TAU * theta)];
    match kind {
        "same" => x,
        "small" => relative(1. / 32.),
        "eighth" => relative(0.125),
        "quarter" => [a, b.turn(1.)],
        "back" => [a, b.turn(-1.)],
        "half" => [a, -b],
        "near" => relative(0.5 - 1e-8),
        "both" => [a.turn(1.), b.turn(1.)],
        "dim" => [a, b * 0.5],
        "crossed" => [a, Ray(ZERO, b.0)],
        _ => unreachable!(),
    }
}

fn take(a: &mut Accord, book: &mut Audit, x: Light) -> Transfer {
    let e = a.energy();
    let y = a.contact(x);
    book.book(e, power(x), a.energy(), y.exported());
    y
}

#[derive(Default)]
struct Period {
    a: f64,
    b: f64,
    held: f64,
    through: f64,
    minus: f64,
    first: f64,
    tail: f64,
    tail_a: f64,
    tail_b: f64,
    dq: f64,
    initial: f64,
    opened: usize,
}
impl Period {
    fn quiet(&self) -> bool {
        self.tail == 0. && self.tail_a.min(self.tail_b) >= 12.8
    }
}

fn hold(a: &mut Accord, book: &mut Audit, x: Light, length: usize) -> Period {
    let mut p = Period::default();
    let start = a.mark.q;
    for i in 1..=length {
        let r = take(a, book, x);
        let e = r.admitted.energy();
        let [u, v] = r.ports.arms.map(Ray::energy);
        p.a += u;
        p.b += v;
        p.through += r.escaped.energy();
        p.minus += r.ports.minus.energy();
        p.held += e;
        p.opened += (e > 0.) as usize;
        if i <= 32 {
            p.first += e;
            p.initial = a.mark.q - start;
        }
        if i + 128 > length {
            p.tail += e;
            p.tail_a += u;
            p.tail_b += v;
        }
    }
    p.dq = a.mark.q - start;
    p
}

fn initial(w: Wiring, flight: usize, floor: f64) -> (Accord, Audit) {
    let mut a = Accord::new(w, flight, floor);
    let mut book = Audit::default();
    for i in 1..=PAST {
        take(&mut a, &mut book, past(i, [48, 16]));
    }
    (a, book)
}

pub fn marking() {
    println!("kind,contact,epoch,drive1,drive2,q1,q2,gap,first,second,plus,minus,passed,emitted,mark,velocity,storage,exit,error");
    for kind in ["quarter", "half", "near"] {
        let mut a = Accord::default();
        let mut book = Audit::default();
        for i in 1..=PAST + 3 * 512 {
            let (stage, x) = if i <= PAST {
                ("past", past(i, [48, 16]))
            } else if i <= PAST + 512 {
                ("old", [H; 2])
            } else if i <= PAST + 1024 {
                ("new", alter([H; 2], kind))
            } else {
                ("return", [H; 2])
            };
            let r = take(&mut a, &mut book, x);
            let [u, v] = a.pair.paths;
            let [l, b] = r.ports.arms;
            println!(
                "{kind},{i},{stage},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                x[0].energy(),
                x[1].energy(),
                u.q,
                v.q,
                u.q - v.q,
                l.energy(),
                b.energy(),
                r.ports.plus.energy(),
                r.ports.minus.energy(),
                r.admitted.energy(),
                r.escaped.energy(),
                a.mark.q,
                a.mark.p,
                a.energy(),
                r.exported(),
                book.peak
            );
        }
    }
}

pub fn reversal() {
    println!("wire,flight,floor,amplitude,old,kind,pre_tail,pre_lit,pre_quiet,first,first_control,dq1,post_tail,post_lit,post_quiet,return,return_control,dq2,admitted,escaped,registered,input,exit,stored,error");
    for wire in [Wiring::Cross, Wiring::Equal] {
        for flight in [2, 8, 13, 34] {
            for floor in [0.0625, 0.25, 0.5] {
                for amp in [0.5, 1., 1.5] {
                    for old in [0., -0.25] {
                        let x = [H * amp, light(old) * amp];
                        let (mut base, mut audit) = initial(wire, flight, floor);
                        let pre = hold(&mut base, &mut audit, x, 512);
                        let stay = hold(&mut base.clone(), &mut audit.clone(), x, 32);
                        for kind in [
                            "same", "small", "eighth", "quarter", "back", "half", "near", "both",
                            "dim", "crossed",
                        ] {
                            let (mut a, mut book) = (base.clone(), audit);
                            let y = alter(x, kind);
                            let next = hold(&mut a, &mut book, y, 512);
                            let persist = hold(&mut a.clone(), &mut book.clone(), y, 32);
                            let back = hold(&mut a, &mut book, x, 512);
                            let first = next.initial - stay.initial;
                            let second = back.initial - persist.initial;
                            let recorded = pre.quiet()
                                && next.quiet()
                                && first > 0.
                                && second > 0.
                                && next.first - stay.first >= 1.
                                && back.first - persist.first >= 1.;
                            println!("{},{flight},{floor},{amp},{old},{kind},{},{},{},{},{},{first},{},{},{},{},{},{second},{},{},{},{},{},{},{}",
                                wire.name(),pre.tail,pre.tail_a.min(pre.tail_b),pre.quiet() as u8,
                                next.first,stay.first,next.tail,next.tail_a.min(next.tail_b),next.quiet() as u8,back.first,persist.first,
                                next.held+back.held,next.through+back.through,recorded as u8,book.input,book.exit,a.energy(),book.peak);
                        }
                    }
                }
            }
        }
    }
}

pub fn occupation() {
    println!("wire,flight,kind,dwell,passed,open,dq,gap,back,back_control,extra_light,extra_mark,after,retained,error");
    for wire in [Wiring::Cross, Wiring::Equal] {
        for flight in [2, 8, 13] {
            let (mut base, mut audit) = initial(wire, flight, 0.25);
            hold(&mut base, &mut audit, [H; 2], 512);
            for kind in ["quarter", "half", "near", "small", "dim", "both"] {
                for dwell in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024] {
                    let mut a = base.clone();
                    let mut book = audit;
                    let y = alter([H; 2], kind);
                    let p = hold(&mut a, &mut book, y, dwell);
                    let gap = a.pair.paths[0].q - a.pair.paths[1].q;
                    let hold_new = hold(&mut a.clone(), &mut book.clone(), y, 32);
                    let back = hold(&mut a, &mut book, [H; 2], 512);
                    println!(
                        "{},{flight},{kind},{dwell},{},{},{},{gap},{},{},{},{},{},{},{}",
                        wire.name(),
                        p.held,
                        p.opened,
                        p.dq,
                        back.first,
                        hold_new.first,
                        back.first - hold_new.first,
                        back.initial - hold_new.initial,
                        back.tail,
                        a.energy(),
                        book.peak
                    );
                }
            }
        }
    }
}

pub fn antipodes() {
    println!("history,lead,mode,turns,start_gap,start_exact,first_tenth,peak_gap,final_gap,final_fraction,tail_passed,passed,additional_mark,error");
    for history in ["same", "different"] {
        let (ready, audit) = prepared(
            Wiring::Cross,
            2,
            [48, if history == "same" { 48 } else { 16 }],
        );
        for lead in [128, 256, 512, 1024] {
            let mut start = Accord::default();
            start.pair = ready.clone();
            let mut base = audit;
            hold(&mut start, &mut base, [H; 2], lead);
            let exact = start.pair.paths[0] == start.pair.paths[1]
                && start.pair.flights[0] == start.pair.flights[1];
            let delta = |a: &Accord| a.pair.paths[0].q - a.pair.paths[1].q;
            for mode in ["one", "sustained", "equal"] {
                for t in [
                    0., 1e-16, 1e-14, 1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 1e-2, -1e-8, -1e-4,
                ] {
                    let mut a = start.clone();
                    let mut book = base;
                    if mode == "equal" {
                        a.pair.wiring = Wiring::Equal;
                    }
                    let (mut first, mut peak) = (None, 0f64);
                    let (mut total, mut admitted, mut dark, mut tail) = (0., 0., 0., 0.);
                    for j in 1..=1024 {
                        let second = if t == 0. || (mode == "one" && j > 1) {
                            -H
                        } else {
                            phase(-H, -TAU * t)
                        };
                        let y = take(&mut a, &mut book, [H, second]);
                        peak = peak.max(delta(&a).abs());
                        if peak > 0.1 {
                            first.get_or_insert(j);
                        }
                        admitted += y.admitted.energy();
                        if j > 896 {
                            total += power(y.ports.arms);
                            dark += y.ports.minus.energy();
                            tail += y.admitted.energy();
                        }
                    }
                    println!(
                        "{history},{lead},{mode},{t},{},{},{},{peak},{},{},{tail},{admitted},{},{}",
                        delta(&start),
                        exact as u8,
                        first.map(|x| x.to_string()).unwrap_or_default(),
                        delta(&a),
                        frac(dark, total),
                        a.mark.q - start.mark.q,
                        book.peak
                    );
                }
            }
        }
    }
}

/// Turn one of two opposed inputs once. The worlds are related by an
/// exchange of arms and an overall sign. Keep both old paths and the writer.
pub fn orientation() {
    println!("wire,turns,dwell,peak_gap,first_rest,second_rest,mark1,mark2,energy,k_gap,unequal_difference,unequal_sum,unequal_exit,changes,bright1,bright2,probe1,probe2,dq1,dq2,error");
    for wire in [Wiring::Cross, Wiring::Equal] {
        for t in [0., 1e-12, 1e-8, 1e-4, 0.01] {
            for dwell in [128, 256, 512, 513, 528, 544, 576, 600, 672, 768, 1024] {
                let mut a = Accord::new(wire, 2, 0.25);
                let mut b = a.clone();
                let mut book = Audit::default();
                let (mut mismatch, mut sum, mut exit, mut changes) = (0, 0, 0, 0);
                let mut peak = 0f64;
                let gap = |c: &Accord| c.pair.paths[0].q - c.pair.paths[1].q;
                for n in 1..=128 + dwell + 1024 {
                    let x = if n == 129 {
                        [H, phase(-H, -TAU * t)]
                    } else if n <= 128 + dwell {
                        [H, -H]
                    } else {
                        [DARK; 2]
                    };
                    let u = take(&mut a, &mut book, x);
                    let v = take(&mut b, &mut book, [-x[1], -x[0]]);
                    mismatch += (u.ports.minus != v.ports.minus) as usize;
                    sum += (u.ports.plus != v.ports.plus) as usize;
                    exit += (u.escaped != v.escaped) as usize;
                    changes += (a.mark != b.mark) as usize;
                    peak = peak.max(gap(&a).abs());
                }
                let (left, right) = (gap(&a), gap(&b));
                let (ma, mb) = (a.mark.q, b.mark.q);
                let energy = a.energy() + b.energy();
                let k = a.pair.paths[0].coupling() - a.pair.paths[1].coupling();
                let read = |device: &mut Accord, ray: Light, audit: &mut Audit| {
                    let ports = take(device, audit, ray).ports;
                    power(ports.arms)
                };
                let both1 = read(&mut a.clone(), [H; 2], &mut book);
                let both2 = read(&mut b.clone(), [H; 2], &mut book);
                let u = read(&mut a, [H, DARK], &mut book);
                let v = read(&mut b, [H, DARK], &mut book);
                for _ in 0..256 {
                    take(&mut a, &mut book, [DARK; 2]);
                    take(&mut b, &mut book, [DARK; 2]);
                }
                println!("{},{t},{dwell},{peak},{left},{right},{ma},{mb},{energy},{k},{mismatch},{sum},{exit},{changes},{both1},{both2},{u},{v},{},{},{}",
                    wire.name(),gap(&a)-left,gap(&b)-right,book.peak);
            }
        }
    }
}
