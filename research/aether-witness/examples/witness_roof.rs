#![forbid(unsafe_code)]
//! Use only the two specified histories at 64. The high temporary
//! roof lies beyond the free flight and cannot influence the release.
use aether_witness::{
    bench::{nominal, History, Road},
    Carriage, LampEnd, Shape,
};
fn main() {
    let n = 64;
    let [(e1, d1), (e2, d2)] = [History::Once, History::Late].map(|past| {
        let mut w = Road::new(nominal(n), past).unwrap();
        let mut m = LampEnd::new(
            w.lab.world().lamp(),
            Carriage::new(0.5, true, false).unwrap(),
        );
        for k in 1..=48 * n {
            if let Some(e) = m.step(&w.step().unwrap(), n).unwrap().throw {
                let d = m.load.rise();
                println!("{} release={k} energy={e:.16e} rise={d:.16e}", past.name());
                return (e, d);
            }
        }
        panic!("did not reach the lip")
    });
    let k = Shape::calibrated().stiffness;
    let parked = ((e1 + e2) / k).sqrt();
    let base = ((e1 + e2) / k - 0.25 * (d1 - d2).powi(2)).sqrt() - 0.5 * (d1 + d2);
    assert!(
        base > 0.01 && e1 < 0.5 * k * (base + d1).powi(2) && e2 > 0.5 * k * (base + d2).powi(2)
    );
    println!("parked={parked:.16e} base={base:.16e}");
}
