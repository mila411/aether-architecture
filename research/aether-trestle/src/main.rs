#![forbid(unsafe_code)]
use aether_trestle::{
    bench::{fresh, History, Trial},
    materials::initial,
};
fn main() {
    let (s, _) = fresh(History::Bare).unwrap();
    let trial = Trial::closed(initial(), 4, s.speed);
    let (_, r) = trial.record(|_, _, _| {}).unwrap();
    println!("{r:#?}");
}
