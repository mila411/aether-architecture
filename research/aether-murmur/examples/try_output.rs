#![forbid(unsafe_code)]
use aether_murmur::{
    output::{Hardware, Machine},
    Chamber, Material,
};
fn main() {
    for (rate, swap) in [(32, false), (64, false), (64, true)] {
        let w = Chamber::new(Material::default(), rate, swap).unwrap();
        for (cut, c, gap) in [
            (0, 1, 1.5),
            (0, -1, 1.5),
            (0, 0, 1.5),
            (0, 0, 1.),
            (32, 1, 1.5),
        ] {
            let mut x = w.pair(1, c);
            if cut > 0 {
                w.run(&mut x, cut * rate);
                w.rest(&mut x);
            }
            let e = x.energy();
            let mut m = Machine::new(
                &w,
                x,
                Hardware {
                    gap,
                    ..Hardware::default()
                },
            )
            .unwrap();
            let mut first = [None; 2];
            let mut max = 0_f64;
            for n in 1..=256 * rate {
                let contact = m.step();
                for i in 0..2 {
                    if contact[i] > 0. {
                        first[i].get_or_insert(n as f64 / rate as f64);
                    }
                }
                max = max.max((m.energy() - e).abs());
            }
            println!(
                "{rate} {swap} C{c} after {cut} gap {gap}  {first:?}  {:?}  {:?}  {max:.3e}",
                m.travel(),
                m.clear()
            );
        }
    }
}
