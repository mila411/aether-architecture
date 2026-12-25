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
mod dark;
use aether_weft::{Ring, A};
fn name(s: &Ring) -> String {
    s.sites()
        .iter()
        .map(|p| if p.mobile() == A { 'a' } else { 'b' })
        .collect()
}
fn list<T: ToString>(v: impl IntoIterator<Item = T>) -> String {
    v.into_iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}
fn cells(s: &Ring) -> String {
    list(s.sites().iter().map(|p| p.mobile()))
}

mod circuit;
mod gaps;
mod inference;
mod pairs;
mod peers;
mod serving;
fn main() {
    let name = std::env::args().nth(1).unwrap();
    match name.as_str() {
        "curves" => curves(),
        "bridge" => dark::bridge(),
        "division" => dark::division(),
        "scales" => dark::scales(),
        "tracks" => dark::tracks(),
        "circuit" => circuit::circuit(),
        "audition" => circuit::audition(),
        "sizes" => circuit::sizes(),
        "locations" => circuit::locations(),
        "orders" => circuit::reordering(),
        "costs" => circuit::costs(),
        "signs" => circuit::signs(),
        "forever" => inference::forever(),
        "graph" => inference::graph(),
        "incoming" => inference::incoming(),
        "twins" => inference::twins(),
        "perturb" => inference::perturb(),
        "echoes" => inference::echoes(),
        "echo_counts" => inference::echo_counts(),
        "sevens" => serving::sevens(),
        "masks" => serving::masks(),
        "panels" => serving::panels(),
        "walks" => serving::walks(),
        "waited" => serving::waited(),
        "wires" => peers::wires(false),
        "wires-native" => peers::wires(true),
        "judges" => peers::judges(false),
        "judges-native" => peers::judges(true),
        "standby" => peers::standby(false),
        "standby-native" => peers::standby(true),
        "gaps" => gaps::records(),
        "rises" => peers::rises(false),
        "rises-native" => peers::rises(true),
        "lamps" => pairs::lamps(),
        "dial" => pairs::dial(),
        _ => panic!("unknown record"),
    }
}
