//! Watch a single birth in a dark loop.
use aether_knock::medium::{Law, Light, Line};
fn main() {
    println!("exposure,slot,site,q,p,energy,turns,inside,deposit,return_a,return_b,flight,collected,residual");
    for exposure in [0., 1. / 128., 1. / 32., 1. / 8., 0.5, 1.] {
        let law = Law {
            exposure,
            ..Law::default()
        };
        let mut line = Line::new(24, law);
        let mut collected = 0.;
        let mut turns = 0.;
        for slot in 0..108 {
            let offer = if slot == 0 {
                Light::new(2., 2.)
            } else {
                Light::DARK
            };
            let mut centre = Default::default();
            let light = line.observe(offer, false, |i, c| {
                if i == 12 {
                    centre = c
                }
            });
            collected += light.energy();
            let m = centre.after;
            let e = law.energy(m);
            if e > law.stiffness {
                turns += centre.turns();
            }
            println!(
                "{exposure},{slot},12,{},{},{e},{turns},{},{},{},{},{},{collected},{}",
                m.q,
                m.p,
                line.bound(),
                centre.deposit(),
                light.a,
                light.b,
                line.flying(),
                line.energy() + collected - 4.
            );
        }
    }
}
