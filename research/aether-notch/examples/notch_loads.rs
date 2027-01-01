#![forbid(unsafe_code)]
//! Untouched block, including unsuccessful purchases and the thermal controls.
mod common;
use aether_notch::{
    carry::{candidates, release, selected, treatment, Trace},
    study::tick,
    Machine, World, END, TEMP,
};
use common::Run;
use std::fmt::Write;

fn one(table: &mut String, seed: u64, cold: bool, label: &str) {
    let d = treatment(selected(), label);
    let w = Machine::new(d).unwrap();
    let mut x = release(&w, seed, label, cold);
    let base = if cold {
        w.cold()
    } else {
        w.warm(seed, TEMP, true)
    };
    assert_eq!(x.ink, base.ink);
    assert_eq!(x.output, base.output);
    let dose = x.energy(d) - base.energy(d);
    assert!((dose - if label == "blank" { 0. } else { 20. }).abs() < 1e-10);
    let mut t = Trace::start(&w, &x);
    // Separate control visible at Z only. No test of F or the well.
    let span = |x: &World| {
        let r = d.reader.unwrap().ratio;
        let p = x.output_position(d);
        if r > 0. && p.abs() >= d.ridge * r {
            p.signum() as i8
        } else {
            0
        }
    };
    let mut side = span(&x);
    let mut reach = usize::from(side != 0);
    let mut blind = None;
    let mut paid = None;
    let mut first_loss = None;
    for i in 1..=END * d.rate {
        t.advance(&w, &mut x);
        let z = span(&x);
        if side != z || z == 0 {
            reach = 0;
        }
        if z != 0 {
            reach += 1;
        }
        side = z;
        if reach > 4 * d.rate && t.gain >= TEMP {
            blind.get_or_insert(i);
        }
        if t.gain >= TEMP {
            paid.get_or_insert(i);
        }
        if t.purchase.is_some() && !t.at_end {
            first_loss.get_or_insert(i);
        }
    }
    let a = &t.watch;
    if label == "free" {
        assert!(a.load.net().abs() < 1e-10 && blind.is_none());
    }
    if label == "apart" {
        assert!(a.pen.net().abs() < 1e-10);
    }
    if let Some(c) = t.purchase {
        assert!(tick(blind) >= 0 && blind.unwrap() <= c);
    }
    writeln!(table,"{seed},{cold},{label},{dose:.12},{:.12},{:.12},{:.12},{:.12},{},{},{:.12},{:.12},{:.12},{:.12},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.12},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e}",
        x.energy(d),t.start_z,t.start_load,a.initial_f,tick(a.first),tick(a.last),a.peak,a.swept,a.max_work(),a.work(&x),
        tick(a.first_ridge),a.first_side,a.crossings,tick(a.first_held),x.side(d),a.stored(),a.stable,tick(a.reader_hit),t.first_z,
        tick(paid),tick(blind),t.longest,tick(t.purchase),t.bought,tick(t.strict),tick(first_loss),t.at_end,
        t.peak_gain,t.gain,x.output_position(d),x.ink.q,a.load.sent,a.load.back,a.pen.net(),a.tip.net(),a.error).unwrap();
}
fn main() {
    let run = Run::start();
    assert_eq!(candidates().nth(120), Some(selected()));
    let mut s=String::from("seed,cold,case,dose,energy,z0,load0,tip0,first,last,peak,swept,max_work,work,ridge_tick,ridge_side,crossings,held,side,stored,stable,output_tick,output_side,gained,blind,longest,purchase,bought,strict,loss,end,peak_gain,gain,z,x,load_in,load_back,pen,tip,error\n");
    let n = if run.small { 3 } else { 512 };
    for seed in 8192..8192 + n {
        for label in [
            "blank", "like", "opposite", "heat", "plain", "free", "apart",
        ] {
            one(&mut s, seed, false, label);
        }
    }
    for label in ["blank", "like", "opposite", "plain", "free", "apart"] {
        one(&mut s, 0, true, label);
    }
    run.write("loads", &s);
}
