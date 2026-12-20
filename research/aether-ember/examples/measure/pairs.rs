use aether_ember::{
    duet::{Duet, Record},
    transport::UNIT,
};

pub const END: u64 = 32768 * UNIT;
const HEADER:&str="turns_a,turns_b,power_a,power_b,frequency_a,frequency_b,low,high,drift,excursion,early,late,visible,bounded,free_excursion,credit,stored,in_flight,escape,missed,bath,error";

fn summary(r: &Record, start: u64, end: u64, control: f64) -> String {
    let p = r.phase(start, end);
    let q = r.phase(start, (start + end) / 2);
    let s = r.phase((start + end) / 2, end);
    let visible = q.visible() && s.visible();
    let bounded = visible && p.excursion() <= 0.125;
    let credit = bounded && control >= 2.;
    format!("{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{visible},{bounded},{control:.12e},{credit},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",
        p.cycles[0],p.cycles[1],p.power[0],p.power[1],p.means[0],p.means[1],p.min,p.max,p.change,p.excursion(),q.excursion(),s.excursion(),r.stored,r.flight,r.escaped,r.mismatch,r.cooled,r.error())
}

pub fn grid() {
    println!("detune,delay,transmission,{HEADER}");
    for detune in [-40, -20, 0, 10, 20, 40, 80] {
        let mut law = Duet::default();
        law.sources[1].material.link =
            law.sources[0].material.link * (1. + f64::from(detune) / 1000.);
        let free = law.run(END, |_, _| 0.).unwrap();
        let drift = free.phase(END / 2, END).excursion();
        for delay in [1, 4, 8, 12, 16, 20, 24, 28, 32] {
            law.flight = UNIT * delay;
            for t in [0., 0.125, 0.25, 0.5, 0.75, 0.9] {
                law.transmission = t;
                let run = law.run(END, |_, x| x).unwrap();
                println!(
                    "{detune},{delay},{t},{}",
                    summary(&run, END / 2, END, drift)
                );
            }
        }
    }
}

use aether_ember::{
    transport::{Contact, Guide, Pace},
    Emitter,
};

fn trial(case: &str) -> (Duet, Record, f64) {
    let mut d = Duet::default();
    match case {
        "opposite" => d.sources[1].kick *= -1.,
        "weak_seed" => d.sources[0].kick *= 1e-3,
        "equal" => {
            d.sources[1] = d.sources[0];
            d.paces[1] = d.paces[0];
        }
        "offset" => d.paces[1].offset += 15 * UNIT,
        "reversed" => d.reverse_ties = true,
        "delay_four" => d.flight = 4 * UNIT,
        "too_much" => d.transmission = 0.9,
        "jitter" | "rough" => {
            for (i, p) in d.paces.iter_mut().enumerate() {
                p.jitter = if case == "rough" { 120 } else { 12 };
                p.seed = [7, 871][i];
            }
        }
        "swap" => {
            d.paces.swap(0, 1);
            d.sources.swap(0, 1);
        }
        _ => {}
    }
    let free = d
        .run(END, |_, _| 0.)
        .unwrap()
        .phase(END / 2, END)
        .excursion();
    let mut seeds = [37_u64, 93];
    let path = |c: Contact, x: f64| match case {
        "disconnected" => 0.,
        "one_way" if c.site == 1 => 0.,
        "cut" if c.end >= END / 4 => 0.,
        "restore" if (END / 4..END / 2).contains(&c.end) => 0.,
        "negative" => -x,
        "one_negative" if c.site == 1 => -x,
        "scramble" => {
            let r = &mut seeds[c.site];
            *r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
            if *r >> 63 == 0 {
                x
            } else {
                -x
            }
        }
        _ => x,
    };
    (d, d.run(END, path).unwrap(), free)
}

pub fn controls() {
    println!("case,{HEADER}");
    for name in [
        "base",
        "disconnected",
        "opposite",
        "offset",
        "weak_seed",
        "reversed",
        "swap",
        "jitter",
        "rough",
        "negative",
        "one_negative",
        "one_way",
        "scramble",
        "cut",
        "restore",
        "equal",
        "delay_four",
        "too_much",
    ] {
        let (_, r, free) = trial(name);
        println!("{name},{}", summary(&r, END / 2, END, free));
    }
}

pub fn history(ports: bool) {
    if ports {
        println!("case,site,at,field");
    } else {
        println!("case,end,low,high,change,frequency_a,frequency_b");
    }
    for name in ["base", "disconnected", "cut", "restore"] {
        let (_, r, _) = trial(name);
        if ports {
            for i in 0..2 {
                for x in &r.free[i] {
                    let k = x.at / UNIT;
                    if (8176..8304).contains(&k)
                        || (16000..16128).contains(&k)
                        || (END / UNIT - 128..END / UNIT).contains(&k)
                    {
                        println!("{name},{i},{},{:.14e}", x.at, x.field);
                    }
                }
            }
        } else {
            for n in 1..=128 {
                let end = n * 256 * UNIT;
                let p = r.phase(end - 256 * UNIT, end);
                println!(
                    "{name},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                    end / UNIT,
                    p.min,
                    p.max,
                    p.change,
                    p.means[0],
                    p.means[1]
                );
            }
        }
    }
}

// An alternate scheduler never chooses the next minimum timestamp.
// Advance one side in a burst until it needs light that the other
// side could still send. No extra zero samples are inserted.
fn bursts(d: Duet, until: u64, order: usize) -> ([Vec<f64>; 2], usize) {
    let mut clocks = d.paces.map(|p| p.clock().unwrap());
    let mut guides = [Guide::default(), Guide::default()];
    let mut emitters = d.sources.map(|s| Emitter::new(s).unwrap());
    let mut out = [vec![], vec![]];
    let mut max = 0;
    while clocks.iter().any(|c| c.end() <= until) {
        let mut progressed = false;
        for i in [order, 1 - order] {
            let mut taken = 0;
            while clocks[i].end() <= until && clocks[i].end() <= clocks[1 - i].end() + d.flight {
                let c = &mut clocks[i];
                let x = guides[i].take(c.start(), c.end()).unwrap().light;
                let y = emitters[i].step(x).unwrap();
                out[i].push(y.free);
                c.advance();
                guides[1 - i]
                    .launch(
                        c.start() + d.flight,
                        c.end() + d.flight,
                        y.exchange * d.transmission,
                    )
                    .unwrap();
                taken += 1;
                progressed = true;
            }
            max = max.max(taken);
        }
        assert!(progressed);
    }
    (out, max)
}
pub fn schedules() {
    println!("case,scale,first,burst,events_a,events_b,changed,max_error");
    for name in ["base", "jitter", "rough", "opposite", "offset"] {
        let (base, r, _) = trial(name);
        for scale in [1, 4] {
            let mut d = base;
            d.flight *= scale;
            for p in &mut d.paces {
                *p = Pace {
                    width: p.width * scale,
                    offset: p.offset * scale,
                    ..*p
                };
            }
            if scale != 1 && d.paces[0].jitter > 0 {
                continue;
            }
            for first in 0..=1 {
                let (fields, burst) = bursts(d, END * scale, first);
                let mut max = 0_f64;
                let mut changed = 0;
                for (v, observed) in fields.iter().zip(&r.free) {
                    assert_eq!(v.len(), observed.len());
                    for (&x, y) in v.iter().zip(observed) {
                        changed += usize::from(x.to_bits() != y.field.to_bits());
                        max = max.max((x - y.field).abs());
                    }
                }
                println!(
                    "{name},{scale},{first},{burst},{},{},{changed},{max:.5e}",
                    fields[0].len(),
                    fields[1].len()
                );
            }
        }
    }
}
