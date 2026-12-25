#![forbid(unsafe_code)]
use aether_weft::evidence::{Lab, EYES};
fn curves() {
    println!("sites,eye,steps,words,overlap,mimic,total,accuracy,compatible");
    for n in 3..=6 {
        let lab = Lab::new(n).unwrap();
        for eye in EYES {
            for row in lab.curve(eye, 120 / n - 1).unwrap() {
                println!(
                    "{n},{eye:?},{},{},{},{},{},{:.12},{:.12}",
                    row.samples,
                    row.words,
                    row.overlap,
                    row.mimic,
                    row.total,
                    row.accuracy(),
                    row.mimic as f64 / row.total as f64
                )
            }
        }
    }
}
fn main() {
    let name = std::env::args().nth(1).unwrap();
    match name.as_str() {
        "curves" => curves(),
        _ => panic!("unknown record"),
    }
}
