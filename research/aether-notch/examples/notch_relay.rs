#![forbid(unsafe_code)]
//! Secondary analysis after looking at the reserved cases. Compare
//! the same mass *at the same time* with only the centre available.
mod common;
use aether_notch::{
    carry::{release, selected, Trace},
    study::tick,
    Design, Machine, World, END, TEMP,
};
use common::Run;
use std::fmt::Write;

#[derive(Default)]
struct Ledger {
    first: f64,
    after: f64,
    extra: f64,
    motion: f64,
    before: f64,
    quiet: f64,
}
fn kinetic(x: &World) -> f64 {
    0.5 * x.output.p.powi(2)
}
fn measure(s: &mut String, film: &mut String, seed: u64, source: &str, d: Design, show: bool) {
    let w = Machine::new(d).unwrap();
    let plain = Machine::new(d.middle()).unwrap();
    let mut x = release(&w, seed, source, false);
    let mut y = x.clone();
    let mut a = Trace::start(&w, &x);
    let mut z = Ledger::default();
    for i in 0..=d.rate * END {
        if i > 0 {
            a.advance(&w, &mut x);
            plain.step(&mut y);
        }
        let b = &a.watch;
        if b.first_ridge.is_none() {
            assert_eq!(x, y);
        }
        if b.first_ridge == Some(i) {
            z.first = x.output.energy();
            z.before = kinetic(&x);
        }
        if a.purchase == Some(i) {
            assert!(b.first_ridge.is_some());
            z.after = x.output.energy() - z.first;
            z.extra = x.output.energy() - y.output.energy();
            z.motion = kinetic(&x) - z.before;
            z.quiet = i.saturating_sub(b.last_swept.unwrap_or(0)) as f64 / d.rate as f64;
        }
        if show
            && (i % 8 == 0
                || [
                    b.first,
                    b.first_ridge,
                    b.reader_hit,
                    a.purchase,
                    b.first_held,
                ]
                .contains(&Some(i))
                || i == 3104)
        {
            writeln!(film,"{seed},{source},{i},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{},{},{:.12},{:.12},{:.12},{:.12}",
                x.f(),x.ink.q,x.ink.p,x.output_position(d),x.output.q,x.output.p,a.gain,kinetic(&x),x.record_energy(d),
                x.side(d),b.stored(),b.crossings,a.at_end,y.f(),y.output_position(d),y.output.energy()-a.start_load,kinetic(&y)).unwrap();
        }
    }
    let b = &a.watch;
    let last_cross = b.crossings;
    let last_lit = b.last_swept;
    let later = matches!((last_lit,b.first_ridge),(Some(t),Some(r)) if t<r);
    let clear = a.strict.is_some() && later && z.after >= TEMP && z.extra >= TEMP;
    writeln!(s,"{seed},{source},{},{},{},{},{},{},{},{},{last_cross},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{later},{clear},{:.6e}",
        d.rate,d.probe_first,d.inside,tick(b.first),tick(b.last),tick(last_lit),tick(b.first_ridge),tick(b.reader_hit),
        tick(a.purchase),tick(a.strict),b.swept,a.bought,z.first,z.after,z.extra,z.motion,z.quiet,a.gain,b.error).unwrap();
}
fn main() {
    let run = Run::start();
    let mut s=String::from("seed,source,rate,probe,inside,first,last,last_swept,ridge_tick,out,crossings,buy,strict,swept,bought,load_at_ridge,after,extra,kinetic,quiet,net,later,clear,error\n");
    let mut film=String::from("seed,source,tick,f,x,p,z,s,v,gain,kinetic,ink,side,held,crossings,agreement,plain_f,plain_z,plain_gain,plain_kinetic\n");
    for seed in 8192..8704 {
        if run.small && !matches!(seed, 8230 | 8487 | 8635) {
            continue;
        }
        for source in ["like", "blank"] {
            let show = matches!(
                (seed, source),
                (8230, "like") | (8487, "blank") | (8635, "like")
            );
            for rate in [32, 16, 64, 128, 256] {
                for order in 0..4 {
                    let main = order == 0 && rate == 32;
                    if !main && (run.small || !show) {
                        continue;
                    }
                    measure(
                        &mut s,
                        &mut film,
                        seed,
                        source,
                        Design {
                            rate,
                            probe_first: order % 2 == 1,
                            inside: order >= 2,
                            ..selected()
                        },
                        show && main,
                    );
                }
            }
        }
    }
    run.write("after", &s);
    run.write("relay", &film);
}
