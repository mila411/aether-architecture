#![forbid(unsafe_code)]
//! The only two roads used to choose the roof. No file input.
use aether_witness::{
    bench::{nominal, History, Road},
    LampEnd, Pointer, Shape,
};
fn main() {
    let g = Shape::open();
    let n = 64;
    let throws = [History::Once, History::Late].map(|past| {
        let mut road = Road::new(nominal(n), past).unwrap();
        let mut end = LampEnd::new(road.lab.world().lamp(), Pointer::new(g).unwrap());
        for k in 1..=48 * n {
            let t = end.step(&road.step().unwrap(), n).unwrap();
            if let Some(e) = t.throw {
                assert!(road.change.is_some());
                println!(
                    "{} change={} release={k} energy={e:.16e}",
                    past.name(),
                    road.change.unwrap()
                );
                return e;
            }
        }
        panic!("the pointer never reached the lip")
    });
    assert!(throws[0] < throws[1]);
    let roof = ((throws[0] + throws[1]) / g.stiffness).sqrt();
    assert!(roof > g.lip);
    println!("roof={roof:.16e}");
}
