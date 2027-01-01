#![forbid(unsafe_code)]
//! A stationary control followed by a separate comparison conditioned on
//! an initially confined middle. Count the motions in all three wells.
mod common;
use aether_notch::{
    study::{tick, write, Watch},
    Design, Machine, END, TEMP,
};
use common::Run;
use std::fmt::Write;

fn equilibrium(run: &Run) {
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let n = if run.small { 4 } else { 2048 };
    let mut table=String::from("seed,energy,initial,q,p,e0,first,peak,swept,max_work,end_f,work,first_ridge,crossings,outside,held,side,locked,tail,stable,q_end,p_end,ink,pen_in,pen_back,error\n");
    let mut dates=String::from("time,n,left,middle,right,ready,stored,up,down,entered,returned,mark,hit,tip,tip_se,work,work_se,record,record_se,ink,p2,f2,new_false\n");
    #[derive(Default)]
    struct Counts {
        loc: [usize; 3],
        ready: usize,
        stored: usize,
        up: usize,
        down: usize,
        entered: usize,
        returned: usize,
        mark: usize,
        hit: usize,
        tip: f64,
        tip2: f64,
        work: f64,
        work2: f64,
        record: f64,
        record2: f64,
        ink: f64,
        p2: f64,
        f2: f64,
        false_record: usize,
    }
    let mut summary: [Counts; 17] = std::array::from_fn(|_| Counts::default());
    for seed in 0..n {
        let z = w.warm(seed, TEMP, false);
        let mut x = z.clone();
        let side = x.side(d);
        let mut r = Watch::start(&w, &x);
        for t in 0..=END * d.rate {
            if t > 0 {
                r.advance(&w, &mut x);
            }
            if t % (8 * d.rate) != 0 {
                continue;
            }
            let c = &mut summary[t / (8 * d.rate)];
            let i = x.side(d);
            let ready = i == 0 && x.confined(d);
            c.loc[(i + 1) as usize] += 1;
            c.ready += usize::from(ready);
            c.stored += usize::from(r.stored());
            c.up += usize::from(i > side);
            c.down += usize::from(i < side);
            c.entered += usize::from(i != 0 && side == 0);
            c.returned += usize::from(i == 0 && side != 0);
            c.mark += usize::from(x.f().abs() >= 1.);
            c.hit += usize::from(r.first.is_some());
            let tip = r.tip.net();
            let work = r.work(&x);
            let record = r.pen.net();
            c.tip += tip;
            c.tip2 += tip * tip;
            c.work += work;
            c.work2 += work * work;
            c.record += record;
            c.record2 += record * record;
            c.ink += x.record_energy(d);
            c.p2 += x.ink.p * x.ink.p;
            c.f2 += x.f() * x.f();
            c.false_record +=
                usize::from(side == 0 && z.confined(d) && r.clean_gap() && r.stored());
        }
        writeln!(table,"{seed},{:.12},{side},{:.12},{:.12},{:.12},{},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e}",
        z.energy(d),z.ink.q,z.ink.p,z.record_energy(d),tick(r.first),r.peak,r.swept,r.max_work(),x.f(),r.work(&x),tick(r.first_ridge),r.crossings,tick(r.first_outer),tick(r.first_held),x.side(d),r.stored(),r.hold,r.stable,x.ink.q,x.ink.p,x.record_energy(d),r.pen.sent,r.pen.back,r.error).unwrap();
    }
    let a = n as f64;
    let se = |v: f64, sq: f64| ((sq / a - (v / a).powi(2)).max(0.) / (a - 1.)).sqrt();
    for (j, c) in summary.into_iter().enumerate() {
        let [l, m, h] = c.loc;
        writeln!(dates,"{},{n},{l},{m},{h},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{}",
        j*8,c.ready,c.stored,c.up,c.down,c.entered,c.returned,c.mark,c.hit,
        c.tip/a,se(c.tip,c.tip2),c.work/a,se(c.work,c.work2),c.record/a,se(c.record,c.record2),
        c.ink/a,c.p2/a,c.f2/a,c.false_record).unwrap();
    }
    run.write("bath", &table);
    run.write("balance", &dates);
}

fn controlled(run: &Run) {
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let bare = Machine::new(d.detached()).unwrap();
    let linear = Machine::new(d.middle()).unwrap();
    let old = d.line().unwrap();
    let mut trials=String::from("case,seed,energy,price,start_f,start_ink,peak,swept,first,last,visits,work,max_work,ridge_tick,crossings,held,side,stored,tail,stable,end_f,ink,pen_in,pen_back,tip,error\n");
    let n = if run.small { 4 } else { 512 };
    for seed in 0..n {
        let start = w.warm(seed, TEMP, true);
        for label in ["bare", "plain", "blank", "like", "opposite", "heat"] {
            let machine = match label {
                "bare" => &bare,
                "plain" => &linear,
                _ => &w,
            };
            let d = machine.design();
            let mut x = match label {
                "bare" | "plain" => start.clone(),
                "heat" => {
                    let mut a = start.clone();
                    // Pay 20 in the existing direction on the whole old
                    // line. Keep the two recorder coordinates identical.
                    a.line = old.warm(seed, start.line.energy() + 20.);
                    a
                }
                _ => write(machine, &start, label),
            };
            let energy = x.energy(d);
            let price = energy - start.energy(d);
            let r = Watch::finish(machine, &mut x);
            writeln!(trials,"{label},{seed},{energy:.12},{price:.12},{:.12},{:.12},{:.12},{:.12},{},{},{},{:.12},{:.12},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e}",
                r.initial_f,start.record_energy(d),r.peak,r.swept,tick(r.first),tick(r.last),r.visits,r.work(&x),r.max_work(),
                tick(r.first_ridge),r.crossings,tick(r.first_held),x.side(d),r.stored(),r.hold,r.stable,x.f(),x.record_energy(d),
                r.pen.sent,r.pen.back,r.tip.net(),r.error).unwrap();
            if label == "bare" {
                assert!(r.crossings == 0 && r.pen.net().abs() < 1e-12);
            }
        }
    }
    run.write("paired", &trials);
}
fn main() {
    let run = Run::start();
    equilibrium(&run);
    controlled(&run);
}
