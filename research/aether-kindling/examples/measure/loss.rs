//! Cost-matched receiver replays are separate from closed optical loops.
use super::*;
const END: usize = 4096;

fn spread(a: Field) -> Field {
    [(energy(&a) / N as f64).sqrt(); N]
}

#[derive(Default)]
struct Observation {
    taps: [Vec<f64>; 3],
    receipts: Vec<Field>,
    error: f64,
}
impl Observation {
    fn collect(mut w: World, n: usize, route: impl Fn(usize) -> [bool; 3], switch: usize) -> Self {
        let mut o = Self::default();
        for t in 0..n {
            if t == switch {
                w.guides.redirect(Route::Diffuse);
            }
            let c = w.expose(route(t));
            for (p, r) in o.taps.iter_mut().zip(c.output) {
                p.push(TAP * energy(&r.field));
            }
            o.receipts.push(c.input[2]);
        }
        o.error = w.error();
        assert!(o.error < 1e-9);
        o
    }
    fn read(&self, n: usize) -> [Episodes; 3] {
        std::array::from_fn(|i| episodes(&self.taps[i][..n], WIDTH, FLOOR))
    }
}

fn paired(name: &str, start: usize, end: usize, both: bool) {
    let o = Observation::collect(
        World::new(relay(), Route::Comb, FLIGHT, twins()),
        2048,
        |t| {
            let send = !(start..end).contains(&t);
            [send, send || !both, true]
        },
        usize::MAX,
    );
    let [a, b, c] = o.read(2048);
    let mut copy = Sheet::new(relay(), [AMBIENT; N]).unwrap();
    let mut flat = copy.clone();
    let (mut heat, mut first, mut paid, mut worker, mut uniform, mut change) =
        (0., 0, 0., 0f64, 0., 0f64);
    for (t, &input) in o.receipts.iter().enumerate() {
        heat += energy(&input);
        let x = copy.step(&input.map(|v| -v));
        let tap = TAP * energy(&x.field);
        assert_eq!(tap, o.taps[2][t]);
        let charge = x.charged.iter().sum::<f64>();
        if first == 0 && charge > 0. {
            first = t + 1;
        }
        paid += charge;
        worker = worker.max(copy.stored());
        let mixed = spread(input);
        change = change.max((energy(&input) - energy(&mixed)).abs());
        uniform += TAP * energy(&flat.step(&mixed).field);
    }
    assert_eq!(uniform, 0.);
    assert!(change < 1e-12);
    println!("{name},{start},{end},{},{},{first},{heat:.12e},{paid:.12e},{worker:.12e},{},{},{},{:.12e},{:.12e},{uniform:.12e},{change:.5e},{:.5e}",
        a.last,b.last,c.first,c.last,c.runs,c.peak,c.light,o.error);
}

pub fn breaks() {
    println!("case,from,until,last0,last1,first_charge,received,charged,work_max,first,last,runs,peak,tap,flat_tap,max_dose_difference,error");
    paired("intact", 0, 0, false);
    for start in (0..=448).step_by(4) {
        paired("one", start, 2048, false);
        paired("both", start, 2048, true);
    }
    for start in [160, 224, 256, 288, 320] {
        for duration in (0..=160).step_by(4) {
            paired("temporary", start, start + duration, false);
        }
    }
}

pub fn balance() {
    println!("condition,value,first0,last0,first1,last1,first2,last2,runs,peak,tap,error");
    for name in ["dose", "offset", "location", "initial_sign"] {
        let values: Vec<f64> = match name {
            "dose" => (0..=80).map(|i| 0.5 + i as f64 / 80.).collect(),
            "offset" => (0..=128).map(|i| i as f64).collect(),
            "location" => (0..N).map(|i| i as f64).collect(),
            _ => vec![-1., 1.],
        };
        for x in values {
            let mut pulse = twins();
            let mut delay = 0;
            match name {
                "dose" => pulse[1][1] = x.sqrt(),
                "offset" => delay = x as usize,
                "location" => pulse[1].rotate_right(x as usize),
                _ => pulse[1][1] = x,
            }
            if delay > 0 {
                pulse[1] = DARK;
            }
            let mut a = World::new(relay(), Route::Comb, FLIGHT, pulse);
            let mut bins = [[0.; 64]; 3];
            for t in 0..2048 {
                let mut input = a.guides.incident();
                if delay != 0 && t == delay {
                    // A separate, incoherent preparation on a second channel.
                    input[1][1] = (1. + input[1][1].powi(2)).sqrt();
                    a.initial += 1.;
                }
                let fields = std::array::from_fn(|j| a.sheets[j].step(&input[j]).field);
                for i in 0..3 {
                    bins[i][t / WIDTH] += TAP * energy(&fields[i]);
                }
                a.exports += TAP * sum(&fields);
                a.guides.advance(&fields);
            }
            let [p, q, r] = bins.map(|b| episodes(&b, 1, FLOOR));
            assert!(a.error() < 1e-9);
            println!(
                "{name},{x},{},{},{},{},{},{},{},{:.12e},{:.12e},{:.5e}",
                p.first,
                p.last,
                q.first,
                q.last,
                r.first,
                r.last,
                r.runs,
                r.peak,
                r.light,
                a.error()
            );
        }
    }
}

pub fn cutoffs() {
    println!("case,stop,received,earned,work_max,first,last,runs,tap,error");
    for (name, law) in [("initial", Law::default()), ("relay", relay())] {
        for stop in (0..=1024).step_by(8) {
            let mut a = World::new(law, Route::Forward, FLIGHT, flash());
            let mut b = [0.; 64];
            let (mut input, mut q, mut peak) = (0., 0., 0f64);
            for t in 0..2048 {
                let c = a.expose([t < stop, true, true]);
                b[t / WIDTH] += TAP * energy(&c.output[1].field);
                input += energy(&c.input[1]);
                q += c.output[1].charged.iter().sum::<f64>();
                peak = peak.max(a.sheets[1].stored());
            }
            let r = episodes(&b, 1, FLOOR);
            assert!(a.error() < 1e-9);
            println!(
                "{name},{stop},{input:.12e},{q:.12e},{peak:.12e},{},{},{},{:.12e},{:.5e}",
                r.first,
                r.last,
                r.runs,
                r.light,
                a.error()
            );
        }
    }
}

fn late([a, b, c]: [Episodes; 3]) -> bool {
    a.last < b.last && c.first > b.last && [a, b, c].iter().all(|p| p.runs == 1)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Readout {
    Unequal,
    Endings,
    Halfway,
}

pub fn unequal(view: Readout) {
    if view == Readout::Halfway {
        println!("exchange,gain,pressure,saturation,dose,last0,last1,first2,censored,permit0,permit1,permit2,peak,fork,early_enough,dark_first,flat_first,quenched_first,dark_permit,flat_permit,quenched_permit,dark_peak,flat_peak,quenched_peak,error");
    } else if view == Readout::Endings {
        println!("exchange,gain,pressure,saturation,dose,strict,last0,last1,first2,offset,fork,early_enough,motion,thermal,work,dark_light,dark_first,flat_first,discharged_first,discharged_light,error");
    } else {
        println!("exchange,gain,pressure,saturation,dose,early_late,first0,last0,first1,last1,first2,last2,runs0,runs1,runs2,late,censored,fork,available,tap,uncut_after,dark_after,flat_after,diffuse_loop_after,early_enough,error");
    }
    for exchange in [0.0625, 0.25, 0.5] {
        for gain in [0.12, 0.18, 0.25, 0.35] {
            for pressure in [3e-4, 1e-6, 1e-10] {
                for saturation in [0.002, 0.005, 0.02, 0.2] {
                    for dose in [0.1f64, 0.25, 0.5, 0.75, 0.9] {
                        let law = Law {
                            exchange,
                            gain,
                            pressure,
                            saturation,
                            ..Law::default()
                        };
                        let mut q = twins();
                        q[0][0] = dose.sqrt();
                        let w = World::new(law, Route::Comb, FLIGHT, q);
                        let original =
                            Observation::collect(w.clone(), END, |_| [true; 3], usize::MAX);
                        let pilot = late(original.read(2048));
                        let [a, b, c] = original.read(END);
                        let late = late([a, b, c]);
                        let censored = [a, b, c].iter().any(Episodes::censored);
                        if view == Readout::Halfway {
                            print!("{exchange},{gain},{pressure},{saturation},{dose},");
                            halfway(&original, law);
                            continue;
                        }
                        if view == Readout::Endings {
                            if a.last > 0 && b.last > 0 && c.first > a.last.max(b.last) {
                                assert!(!censored);
                                for offset in [-32, 0, 8] {
                                    print!("{exchange},{gain},{pressure},{saturation},{dose},{late},{},{},{},",a.last,b.last,c.first);
                                    ending(&original, law, offset);
                                }
                            }
                            continue;
                        }
                        print!("{exchange},{gain},{pressure},{saturation},{dose},{pilot},{},{},{},{},{},{},{},{},{},{late},{censored}",a.first,a.last,b.first,b.last,c.first,c.last,a.runs,b.runs,c.runs);
                        if a.last == 0
                            || a.last >= b.last
                            || c.first <= a.last
                            || a.runs != 1
                            || b.runs != 1
                            || c.runs != 1
                            || censored
                        {
                            println!(",,,{:.12e},,,,,,{:.5e}", c.light, original.error);
                            continue;
                        }
                        let fork = a.last * WIDTH + FLIGHT;
                        let mut warm = Sheet::new(law, [AMBIENT; N]).unwrap();
                        for input in &original.receipts[..fork] {
                            warm.step(input);
                        }
                        let mut dark = warm.clone();
                        let mut flat = warm.clone();
                        let mut t0 = original.taps[2].clone();
                        let mut t1 = t0.clone();
                        for i in fork..END {
                            t0[i] = TAP * energy(&dark.step(&DARK).field);
                            t1[i] = TAP * energy(&flat.step(&spread(original.receipts[i])).field);
                        }
                        let closed = Observation::collect(w, END, |_| [true; 3], a.last * WIDTH);
                        let earliest = (c.first - 1) * WIDTH >= fork;
                        println!(
                            ",{fork},{:.12e},{:.12e},{},{},{},{},{earliest},{:.5e}",
                            warm.available(),
                            c.light,
                            c.first,
                            episodes(&t0, WIDTH, FLOOR).first,
                            episodes(&t1, WIDTH, FLOOR).first,
                            closed.read(END)[2].first,
                            original.error
                        );
                    }
                }
            }
        }
    }
}

/// Price the same fresh key every WIDTH contacts. The original sink has
/// no return path. Replaying the common prefix also preserves every debit.
fn permits(taps: &[f64]) -> (String, f64) {
    let mut peak = 0f64;
    let mut out = String::from("m");
    let mut charge = 0.;
    for block in taps.chunks_exact(WIDTH) {
        for x in block {
            charge = 0.75 * charge + x;
        }
        peak = peak.max(charge);
        if charge >= FLOOR {
            charge -= FLOOR;
            out.push('1');
        } else {
            out.push('0');
        }
    }
    (out, peak)
}

fn halfway(original: &Observation, law: Law) {
    let [a, b, c] = original.read(END);
    let first_end = a.last.min(b.last);
    let censored = [a, b, c].iter().any(Episodes::censored);
    let [(m, _), (n, _), (o, peak)] = original.taps.each_ref().map(|v| permits(v));
    print!(
        "{},{},{},{censored},{m},{n},{o},{peak:.12e}",
        a.last, b.last, c.first
    );
    if first_end == 0 || c.first <= first_end {
        println!(",,,,,,,,,,,,{:.5e}", original.error);
        return;
    }
    let fork = first_end * WIDTH + FLIGHT;
    let early = (c.first - 1) * WIDTH >= fork;
    let mut sheet = Sheet::new(law, [AMBIENT; N]).unwrap();
    for x in &original.receipts[..fork] {
        sheet.step(x);
    }
    let mut error = original.error;
    let [dark, flat, quenched] = [0, 1, 2].map(|mode| {
        let mut copy = sheet.clone();
        if mode == 2 {
            copy.quench();
        }
        let mut taps = original.taps[2].clone();
        let mut supply = sheet.total();
        for (p, x) in taps[fork..].iter_mut().zip(&original.receipts[fork..]) {
            let incoming = if mode == 1 {
                supply += energy(x);
                spread(*x)
            } else {
                DARK
            };
            *p = TAP * energy(&copy.step(&incoming).field);
        }
        error = error.max((supply - copy.total() - taps[fork..].iter().sum::<f64>() / TAP).abs());
        let (mask, peak) = permits(&taps);
        (episodes(&taps, WIDTH, FLOOR).first, mask, peak)
    });
    assert!(error < 1e-9);
    println!(
        ",{fork},{early},{},{},{},{},{},{},{:.12e},{:.12e},{:.12e},{error:.5e}",
        dark.0, flat.0, quenched.0, dark.1, flat.1, quenched.1, dark.2, flat.2, quenched.2
    );
}

fn ending(original: &Observation, law: Law, offset: i32) {
    let [a, b, c] = original.read(END);
    let fork = (a.last.min(b.last) as i32 * WIDTH as i32 + offset) as usize;
    let mut dark = Sheet::new(law, [AMBIENT; N]).unwrap();
    for input in &original.receipts[..fork] {
        dark.step(input);
    }
    let (m, h, w) = (dark.motion(), dark.available_heat(), dark.stored());
    let start = dark.total();
    let mut heated = dark.clone();
    let mut flat = dark.clone();
    heated.quench();
    let mut none = original.taps[2].clone();
    let mut spread_power = none.clone();
    let mut paid_out = none.clone();
    for t in fork..END {
        none[t] = TAP * energy(&dark.step(&DARK).field);
        spread_power[t] = TAP * energy(&flat.step(&spread(original.receipts[t])).field);
        paid_out[t] = TAP * energy(&heated.step(&DARK).field);
    }
    let sent = none[fork..].iter().sum::<f64>() / TAP;
    let after = paid_out[fork..].iter().sum::<f64>() / TAP;
    let error = (start - dark.total() - sent)
        .abs()
        .max((start - heated.total() - after).abs());
    assert!(error < 1e-10 && sent <= m + h + w + 1e-10);
    let [x, y, z] = [none, spread_power, paid_out].map(|v| episodes(&v, WIDTH, FLOOR).first);
    let early = (c.first - 1) * WIDTH >= fork;
    println!("{offset},{fork},{early},{m:.12e},{h:.12e},{w:.12e},{sent:.12e},{x},{y},{z},{after:.12e},{error:.5e}");
}
