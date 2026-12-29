//! Change the amount of material listening, keeping the frequency
//! and unloaded acceleration fixed. Locate local crossings of the roof.
use super::*;
use aether_witness::{Pointer, Shape};
use std::fmt::Write;

pub const BOUNDS: &str =
    "n,past,scale_low,margin_low,scale_high,margin_high,bracket_lo,bracket_hi\n";
pub const SHARE: &str = "scale,live,once,late,bare\n";
fn margin(t: &Tape, i: usize, scale: f64) -> f64 {
    let g = Shape::calibrated();
    let shape = Shape {
        mass: g.mass * scale,
        stiffness: g.stiffness * scale,
        reference: g.reference * scale,
        drive: g.drive * scale,
        ..g
    };
    let mut m = LampEnd::new(t.start, Pointer::new(shape).unwrap());
    let mut plane = Reading::default();
    for p in &t.planes[1..] {
        plane.received.clear();
        if p[i] > 0. {
            plane.received.push(p[i])
        }
        if let Some(e) = m.step(&plane, t.n).unwrap().throw {
            return e / scale - g.threshold();
        }
    }
    panic!("missing throw")
}
pub fn run(t: &Tape, edges: &mut String, share: &mut String) {
    if t.case != "base" {
        return;
    }
    for (i, past) in HISTORIES.iter().enumerate() {
        let (mut a, mut b) = (0.5, 2.);
        let (f, g) = (margin(t, i, a), margin(t, i, b));
        assert!(f > 0. && g < 0.);
        for _ in 0..42 {
            let u = (a + b) * 0.5;
            if margin(t, i, u) > 0. {
                a = u
            } else {
                b = u
            }
        }
        writeln!(
            edges,
            "{},{},0.5,{f:.16e},2,{g:.16e},{a:.16e},{b:.16e}",
            t.n,
            past.name()
        )
        .unwrap()
    }
    if t.primary() {
        for j in -64..=64 {
            let scale = 1. + f64::from(j) / 2048.;
            write!(share, "{scale:.16e}").unwrap();
            for i in 0..4 {
                write!(share, ",{:.16e}", margin(t, i, scale)).unwrap()
            }
            share.push('\n')
        }
    }
}
