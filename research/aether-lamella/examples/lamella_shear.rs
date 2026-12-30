#![forbid(unsafe_code)]
//! One control variable. All three stations keep the same mass, yield
//! force, incident preparation, readout and geometry throughout the sweep.
#[path = "book/files.rs"]
mod files;
#[path = "book/record.rs"]
mod record;
#[path = "book/screen.rs"]
mod screen;
use aether_lamella::{cases::trial, MESHES};
fn main() {
    let (dir, sample) = files::output();
    let mut b = record::Book::new(sample);
    for q in MESHES {
        for i in 8..=16 {
            let k = f64::from(i) / 64.;
            let t = trial(&format!("k={k}"), q).unwrap();
            b.run("single", "normal", t, i == 12 && q <= 16);
        }
        for i in 58..=64 {
            let t = trial(&format!("k={i}"), q).unwrap();
            b.run("single", "normal", t, i == 61 && q <= 16);
        }
        for a in ["k=0.1875", "k=61"] {
            let mut t = trial(a, q).unwrap();
            t.duration = 192;
            b.run("single", "normal", t, q == 2);
        }
    }
    for i in 1..=232 {
        let k = f64::from(i) / 4.;
        if k == 0.25 || k == 58. {
            continue;
        }
        let t = trial(&format!("k={k}"), 16).unwrap();
        b.run("single", "normal", t, i == 42);
    }
    b.save(&dir, ["shear", "transition", "energy"]);
}
