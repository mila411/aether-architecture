#![forbid(unsafe_code)]
//! A bench with a supply of fresh cold receivers. No rearming occurs
//! in the one-shot apparatus. Only retire a moving body once out of reach.
mod common;
use aether_murmur::{
    lab::Blank,
    output::{Hardware, Machine},
    Chamber, Material, A,
};
use common::Run;
use std::fmt::Write;

fn main() {
    let run = Run::start();
    let mut swaps=String::from("source,rate,period,until,policy,age,action,price,escaped,k_minus,k_plus,heat,visible,contact,error\n");
    let mut costs = String::from(
        "source,rate,period,policy,start,paid,residual,replaced,denied,idle,heat,visible,error\n",
    );
    for rate in [32, 64, 128] {
        let w = Chamber::new(Material::default(), rate, false).unwrap();
        let mut z = w.pair(1, 1);
        w.run(&mut z, 32 * rate);
        w.rest(&mut z);
        for (source, x) in [
            ("like", w.pair(1, 1)),
            ("unlike", w.pair(1, -1)),
            ("alone", w.pair(1, 0)),
            ("twice", w.single(A, 20.)),
            ("bath", w.sample(Blank::Bath, 12748, z.energy())),
            ("whole", w.sample(Blank::Whole, 6699, z.energy())),
            ("cut", z.clone()),
        ] {
            for period in [32, 64, 128, 256, 512, 0] {
                if run.small && (period != 128 || rate != 32 || source != "like") {
                    continue;
                }
                if rate != 32
                    && (!matches!(period, 128 | 0) || !matches!(source, "like" | "alone" | "cut"))
                {
                    continue;
                }
                let start = x.energy();
                let mut m = Machine::new(&w, x.clone(), Hardware::default()).unwrap();
                let mut escaped = 0.;
                let mut error = 0_f64;
                let mut replaced = 0;
                let mut idle = 0;
                let mut denied = 0;
                let interval = if period == 0 { 128 } else { period };
                let policy = if period == 0 { "leave" } else { "replace" };
                let goal = 2048;
                for age in (interval..=goal).step_by(interval) {
                    for _ in 0..rate * interval {
                        m.step();
                    }
                    let [a, b] = m.travel();
                    let h = w.heat(m.state());
                    let v = m.state().energy() - h;
                    let c = m.contact();
                    let safe = m
                        .clear()
                        .iter()
                        .zip(m.bodies())
                        .all(|(&clear, b)| clear || b.speed == 0.);
                    let decision = if age == goal || period == 0 {
                        "leave"
                    } else if a + b == 0. {
                        idle += 1;
                        "idle"
                    } else if !safe {
                        denied += 1;
                        "near"
                    } else if w.read(m.state()).tip.abs() > Hardware::default().gap {
                        denied += 1;
                        "occupied"
                    } else {
                        "replace"
                    };
                    let price = if decision == "replace" {
                        replaced += 1;
                        assert_eq!(c, 0.);
                        m = Machine::new(&w, m.state().clone(), Hardware::default()).unwrap();
                        a + b
                    } else {
                        0.
                    };
                    escaped += price;
                    error = error.max((m.energy() + escaped - start).abs());
                    writeln!(swaps,"{source},{rate},{period},{goal},{policy},{age},{decision},{price:.12},{escaped:.12},{a:.12},{b:.12},{h:.12},{v:.12},{c:.12},{error:.6e}").unwrap();
                }
                assert!(error < 1e-8);
                let paid = escaped + m.travel().iter().sum::<f64>();
                let left = m.energy() - m.travel().iter().sum::<f64>();
                let heat = w.heat(m.state());
                let visible = m.state().energy() - heat;
                writeln!(costs,"{source},{rate},{period},{policy},{start:.12},{paid:.12},{left:.12},{replaced},{denied},{idle},{heat:.12},{visible:.12},{error:.6e}").unwrap();
            }
        }
    }
    run.write("reset", swaps);
    run.write("cost", costs);
}
