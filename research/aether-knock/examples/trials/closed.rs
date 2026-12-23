use super::n;
use aether_knock::{
    closed::observe,
    medium::{Law, Rotor},
};
use std::f64::consts::FRAC_PI_2;

fn header() {
    println!("mode,length,x,exposure,sub,energy,previous_end,source_on,source_turn,source_end,paid,onset,first_return,site,ties,entry,turn,end,orientation,others,ended,removed,heard,code,flight,remaining,dump,error,fork_error");
}
fn row(mode: &str, k: usize, x: f64, l: Law) {
    let sign = if mode == "reverse" { -1. } else { 1. };
    let m = if mode == "blank" {
        Rotor::default()
    } else {
        Rotor {
            q: FRAC_PI_2 * sign,
            p: -x * sign,
        }
    };
    let s = observe(k, l, m, mode == "cut", 128, |_, _, _, _| {});
    let w = s.witness;
    println!("{mode},{k},{x},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",l.exposure,l.subdivisions,s.start,n(s.first_end),n(s.origin.entry),n(s.origin.complete),n(s.origin.finish),n(s.first_paid),n(s.first_above),n(s.first_return),n(s.other),s.ties,n(w.entry),n(w.complete),n(w.finish),w.direction,s.other_count,s.other_ended,s.removed,n(s.other_heard),n(s.coded),s.flight,s.end,s.dump,s.error,s.residual);
}
pub fn closed() {
    header();
    for k in [24, 25] {
        for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
            let l = Law {
                exposure,
                ..Law::default()
            };
            row("blank", k, 0., l);
            for i in 0..=16 {
                for mode in ["free", "cut", "reverse"] {
                    row(mode, k, f64::from(i) * 0.5, l);
                }
            }
        }
    }
}
