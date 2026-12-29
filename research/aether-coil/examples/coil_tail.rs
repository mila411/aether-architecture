#![forbid(unsafe_code)]
//! The decimal work integral stops resolving new deposits before every
//! characteristic has stopped changing. Compare with a real continuation.
use aether_coil::{
    lab::{narrow, Bench},
    tail::{certify, Certificate},
    *,
};
use std::{fmt::Write, fs, path::Path};
fn save(out: &Path, name: &str, v: String) {
    println!("{} {}", name, v.lines().count() - 1);
    fs::write(out.join(format!("{name}.csv")), v).unwrap();
}
fn snapshot(a: &Bench) -> Vec<[f64; 4]> {
    let [front, back] = a.world().skins();
    let ((x, y), (r, l)) = (front.waves(), back.waves());
    (0..x.len()).map(|i| [x[i], y[i], r[i], l[i]]).collect()
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (dir, fine) = match args.as_slice() {
        [d] => (d, false),
        [d, flag] if flag == "--fine" => (d, true),
        _ => panic!("usage: coil_tail NEW_DIRECTORY [--fine]"),
    };
    let out = Path::new(dir);
    fs::create_dir(out).unwrap();
    let mut inputs = String::from("n,drag,time,i,front_r,front_l,back_r,back_l\n");
    let mut proofs=String::from("n,drag,time,light,positive,ticks,conflicts,ambiguous,upper,lower,excess,infinite,quiet,future\n");
    let mut cycles=String::from("n,drag,last,closed,over_1e_6,over_1e_12,over_1e_16,final_bill,work,round,repeat,ended,error,nominal_in_cycle,unmoved_in_cycle\n");
    let mut series = String::from("n,drag,number,tick,work,sites,core,x\n");
    for (n, gamma, times) in [
        (64, 96, &[24][..]),
        (16, 4, &[64, 512][..]),
        (32, 4, &[64, 512][..]),
        (64, 4, &[512, 1024, 2048][..]),
        (128, 4, &[2048][..]),
    ] {
        if !fine && n > 16 {
            continue;
        }
        let mut a = Bench::new(Setup {
            n,
            drag: gamma as f64,
            opening: Some(narrow()),
            ..Setup::default()
        })
        .unwrap();
        let mut state = Vec::new();
        for &t in times {
            let v = a.through(t * n).unwrap();
            assert_eq!(v.light(), 0.);
            state = snapshot(&a);
            for (i, cell) in state.iter().enumerate() {
                write!(inputs, "{n},{gamma},{t},{i}").unwrap();
                for x in cell {
                    write!(inputs, ",{:016x}", x.to_bits()).unwrap()
                }
                inputs.push('\n');
            }
            let z = certify(n, &state);
            let infinite = gamma == 4 && z.infinite();
            let quiet = z.quiet();
            assert!(!(quiet && infinite));
            let budget = if infinite { z.future_work } else { -1. };
            let unit = Certificate::units;
            writeln!(
                proofs,
                "{n},{gamma},{t},0,{},{},{},{},{:.16e},{:.16e},{:.16e},{},{},{budget:.16e}",
                z.lit,
                z.ticks,
                z.conflicts,
                z.ambiguous,
                unit(z.spare_upper),
                unit(z.spare_lower),
                if z.lit == 0 { 0. } else { unit(z.min_excess) },
                infinite as u8,
                quiet as u8
            )
            .unwrap();
        }
        let mut repeat = false;
        let mut round = 0;
        while a.tick < (if fine { 8192 } else { 1024 }) * n {
            let now = a.tick;
            a.through(now + 16 * n).unwrap();
            let later = snapshot(&a);
            if later
                .iter()
                .zip(&state)
                .all(|(x, y)| x.map(f64::to_bits) == y.map(f64::to_bits))
            {
                repeat = true;
                round = a.marks.whole.iter().filter(|m| m.start >= now).count();
                break;
            }
            state = later;
        }
        let (mut report, mut immobile) = (Sum::default(), Sum::default());
        if repeat {
            // Replay a single cycle on a clone at the repeated state.
            let mut copy = a.world().clone();
            for _ in 0..16 * n {
                let r = copy.step().unwrap();
                for &(_, w) in &r.band {
                    report.add(w)
                }
                immobile.add(r.rounded_away.get());
            }
        }
        let marks = &a.marks.whole[..a.count()];
        let count = |q| marks.iter().filter(|p| p.work.get() >= q).count();
        let final_bill = marks.last().unwrap().work.get();
        writeln!(
            cycles,
            "{n},{gamma},{},{},{},{},{},{final_bill:.16e},{:.16e},{round},{},{},{:.6e},{:.16e},{:.16e}",
            a.tick / n,
            marks.len(),
            count(1e-6),
            count(1e-12),
            count(1e-16),
            a.balance.work.get(),
            repeat as u8,
            a.ended() as u8,
            a.balance.de,
            report.get(),
            immobile.get()
        )
        .unwrap();
        for (i, k) in marks.iter().enumerate() {
            writeln!(
                series,
                "{n},{gamma},{},{},{:.16e},{},{:.16e},{:.16e}",
                i + 1,
                k.start,
                k.work.get(),
                k.sites,
                k.core.get(),
                k.centre()
            )
            .unwrap();
        }
    }
    save(out, "tail_inputs", inputs);
    save(out, "certificates", proofs);
    save(out, "cycles", cycles);
    save(out, "decay", series);
}
