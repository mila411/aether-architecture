use super::*;
use aether_kindling::seams::*;

pub fn thermal() {
    println!("case,initial_heat,incident,initial_available,first_charge,peak_work,peak_at,debits,refunds,radiated,final_motion,final_work,final_heat,entropy_gain,bound,peak_bond,peak_share,max_error,min_entropy_step,max_bound_increase");
    let initial = [AMBIENT; N];
    let mut patch = initial;
    patch[0] += 1.;
    let base = Law::default();
    let shot = flash()[0];
    let equal = [AMBIENT + 1. / N as f64; N];
    for (name, law, t, input) in [
        ("still", base, initial, DARK),
        ("uniform", base, equal, DARK),
        ("patch", base, patch, DARK),
        ("absorbed", base, initial, shot),
        ("negative", base, initial, shot.map(|x| -x)),
        (
            "no_engine",
            Law {
                recovery: 0.,
                ..base
            },
            initial,
            shot,
        ),
        (
            "no_exchange",
            Law {
                exchange: 0.,
                ..base
            },
            initial,
            shot,
        ),
        (
            "no_pressure",
            Law {
                pressure: 0.,
                ..base
            },
            initial,
            shot,
        ),
        ("no_gain", Law { gain: 0., ..base }, initial, shot),
        ("no_spring", Law { link: 0., ..base }, initial, shot),
        ("no_leak", Law { leak: 0., ..base }, initial, shot),
        (
            "reverse",
            Law {
                reversed: true,
                ..base
            },
            initial,
            shot,
        ),
        (
            "reversible_pair",
            Law {
                recovery: 1.,
                ..base
            },
            initial,
            shot,
        ),
        ("relay", relay(), initial, shot),
        ("bars", base, prepare(0b101010101010, 1.), DARK),
        ("half", base, prepare(0b000000111111, 1.), DARK),
    ] {
        let mut s = Sheet::new(law, t).unwrap();
        let supply = energy(&input);
        let (start, h0, s0, initial_u) = (
            s.total() + supply,
            s.heat(),
            s.entropy(),
            s.available() + supply,
        );
        let (mut first, mut peak, mut at, mut spent, mut back, mut light) = (0., 0., 0, 0., 0., 0.);
        let mut each = DARK;
        let (mut err, mut worst, mut uphill) = (0f64, 0f64, 0f64);
        let (mut prior, mut bound) = (s0, initial_u);
        for n in 1..=4096 {
            let r = s.step(if n == 1 { &input } else { &DARK });
            if n == 1 {
                first = r.charged.iter().sum::<f64>();
            }
            if s.stored() > peak {
                peak = s.stored();
                at = n;
            }
            spent += r.spent.iter().sum::<f64>();
            back += r.returned;
            light += energy(&r.field);
            for (out, x) in each.iter_mut().zip(r.field) {
                *out += x * x;
            }
            err = err.max((s.total() + light - start).abs());
            let h = s.entropy();
            worst = worst.min(h - prior);
            prior = h;
            let u = s.available() + light;
            uphill = uphill.max(u - bound);
            bound = u;
        }
        assert!(err < 1e-10 && worst >= -1e-10 && uphill < 1e-10);
        let peak_bond = each.into_iter().fold(0., f64::max);
        let peak_share = if light > 0. { peak_bond / light } else { 0. };
        println!("{name},{h0:.12e},{supply:.12e},{initial_u:.12e},{first:.12e},{peak:.12e},{at},{spent:.12e},{back:.12e},{light:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{peak_bond:.12e},{peak_share:.12e},{err:.5e},{worst:.5e},{uphill:.5e}",s.motion(),s.stored(),s.heat(),prior-s0,s.available());
    }
}

fn masks() -> impl Iterator<Item = u16> {
    (0u16..1 << N).filter(|m| m.count_ones() as usize == HOT)
}
fn read_once(law: Law, mask: u16, dose: f64) -> f64 {
    let mut s = Sheet::new(law, prepare(mask, dose)).unwrap();
    TAP * energy(&s.step(&DARK).field)
}
pub fn seams() {
    let law = Law::default();
    println!(
        "mask,runs,availability,first_charge,tap,estimate,reverse,stiffer,low,high,early,total"
    );
    for mask in masks() {
        let mut s = Sheet::new(law, prepare(mask, 1.)).unwrap();
        let a = s.available();
        let first = s.step(&DARK);
        let q = first.charged.iter().sum::<f64>();
        let p = TAP * energy(&first.field);
        let rev = read_once(
            Law {
                reversed: true,
                ..law
            },
            mask,
            1.,
        );
        let stiff = read_once(Law { link: 0.25, ..law }, mask, 1.);
        let (low, high) = (read_once(law, mask, 0.75), read_once(law, mask, 1.25));
        let mut early = p;
        let mut total = p;
        for i in 2..=2048 {
            let tap = TAP * energy(&s.step(&DARK).field);
            if i <= 32 {
                early += tap;
            }
            total += tap;
        }
        println!("{mask:012b},{},{a:.12e},{q:.12e},{p:.12e},{},{rev:.12e},{stiff:.12e},{low:.12e},{high:.12e},{early:.12e},{total:.12e}",truth(mask),read(p,law,0.));
    }
}

pub fn repeat(recalibrate: bool) {
    if recalibrate {
        println!(
            "path,delay,samples,correct,abstain,original,floor_correct,worst_temperature_error"
        );
    } else {
        println!("path,delay,samples,correct,abstain,largest_read,average_tap,worst_error");
    }
    let law = Law::default();
    let mut cases = Vec::new();
    for mask in masks() {
        // First and second inputs are optical. The total excess is two.
        let a = pulse(mask);
        let mut s = Sheet::new(law, [AMBIENT; N]).unwrap();
        let mut meter = Meter::default();
        meter.observe(1., TAP * energy(&s.step(&a).field));
        cases.push((mask, a, s, meter));
    }
    let mut previous = 1;
    for delay in [1, 16, 64, 128, 256, 512, 1024, 2048, 4096] {
        for (_, _, s, meter) in &mut cases {
            for _ in previous..delay {
                meter.observe(0., TAP * energy(&s.step(&DARK).field));
            }
        }
        for (name, shift) in [("same", 0), ("shift", 3), ("complement", N)] {
            let (mut hits, mut no, mut max, mut all, mut err) = (0, 0, 0, 0., 0f64);
            let (mut recovered, mut none, mut above, mut error) = (0, 0, 0, 0f64);
            for (mask, a, s, meter) in &cases {
                let mut second = *a;
                if shift == N {
                    second = second.map(|x| {
                        if x == 0. {
                            (1. / HOT as f64).sqrt()
                        } else {
                            0.
                        }
                    });
                } else {
                    second.rotate_right(shift);
                }
                let mut m = s.clone();
                let tap = TAP * energy(&m.step(&second).field);
                let answer = read(tap, law, 0.);
                let correct = truth(*mask);
                let estimate = meter.predict(law, tap, 0.);
                recovered += usize::from(estimate == correct);
                none += usize::from(estimate == 0);
                above += usize::from(meter.predict(law, tap, 1e-10) == correct);
                error = error.max((meter.temperature() - s.heat() / N as f64).abs());
                hits += usize::from(answer == correct);
                no += usize::from(answer == 0);
                err = err.max((tap / unit(law) - correct as f64).abs());
                all += tap;
                max = max.max(answer);
            }
            if recalibrate {
                println!(
                    "{name},{delay},{},{recovered},{none},{hits},{above},{error:.12e}",
                    cases.len()
                );
            } else {
                println!(
                    "{name},{delay},{},{hits},{no},{max},{:.12e},{err:.12e}",
                    cases.len(),
                    all / cases.len() as f64
                );
            }
        }
        previous = delay;
    }
}

pub fn reuse() {
    println!("line,round,mask,runs,inferred,actual,tap,answer,cold,limited,integral");
    let law = Law::default();
    let masks: Vec<_> = masks().collect();
    for j in 0..24 {
        let mut s = Sheet::new(law, [AMBIENT; N]).unwrap();
        let mut meter = Meter::default();
        let mut integral = 0.;
        for k in 0..8 {
            let mask = masks[(j * 37 + k * 101) % masks.len()];
            let actual = s.heat() / N as f64;
            let observed = meter.temperature();
            let tap = TAP * energy(&s.step(&pulse(mask)).field);
            println!("{j},{},{mask:012b},{},{observed:.12e},{actual:.12e},{tap:.12e},{},{},{},{integral:.12e}",k+1,truth(mask),meter.predict(law,tap,0.), read(tap,law,0.),meter.predict(law,tap,1e-10));
            meter.observe(1., tap);
            integral += tap;
            for _ in 1..4096 {
                let next = TAP * energy(&s.step(&DARK).field);
                meter.observe(0., next);
                integral += next;
            }
        }
    }
}
