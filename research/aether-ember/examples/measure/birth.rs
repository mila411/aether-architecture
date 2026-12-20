//! Two still active lines and one decaying patch with local motion.
//! The patch is never switched off. At both inlets two optical fields
//! meet in a rotation, so no foreign kick enters the material.
use super::pairs::END;
use aether_ember::{
    duet::{Detection, Duet, Record},
    transport::{Guide, Network, Pace, UNIT},
    Emitter,
};
use aether_undertone::{
    apparatus::{reflect, specimen},
    Chain,
};
use std::f64::consts::FRAC_1_SQRT_2 as B;

#[derive(Clone, Copy)]
struct Seed {
    size: usize,
    first: f64,
    only_a: bool,
    flight: u64,
}
struct Trial {
    record: Record,
    first: [u64; 2],
    patch_tail: f64,
    delivered: f64,
}
fn run_pair(s: Seed, contact: bool) -> Trial {
    let mut d = Duet::default();
    for q in &mut d.sources {
        q.kick = 0.;
    }
    let [u, v] = d.sources.map(|spec| Emitter::new(spec).unwrap());
    let mut emitters = [u, v];
    let mut network = Network::new(d.paces, d.flight, false).unwrap();
    let mut law = specimen();
    law.sites = s.size;
    let mut velocity = vec![0.; s.size];
    velocity[0] = s.first;
    let mut patch =
        Chain::prepare(law, &velocity, &vec![0.; s.size - 1], &vec![0.; s.size]).unwrap();
    let mut clock = Pace::fixed(1009, 127).clock().unwrap();
    let mut rays = [Guide::default(), Guide::default()];
    let mut r = Record {
        source_energy: patch.stock().total() + emitters.iter().map(Emitter::stored).sum::<f64>(),
        ..Default::default()
    };
    let mut first = [0; 2];
    let mut patch_tail = 0.;
    let mut delivered = 0.;
    let t = if contact { d.transmission / B } else { 0. };
    assert!(t <= 1.);
    let fractions = if s.only_a { [1., 0.] } else { [B; 2] };
    loop {
        let next = network.next_end();
        while clock.end() <= next.min(END) {
            let at = clock.end();
            clock.advance();
            let out = reflect(&mut patch, 0.).unwrap();
            r.cooled += out.cooled;
            for (i, delay) in [3 * UNIT, s.flight].into_iter().enumerate() {
                rays[i]
                    .launch(
                        at + delay,
                        clock.end() + delay,
                        out.light.left * fractions[i],
                    )
                    .unwrap();
            }
        }
        if next > END {
            break;
        }
        network
            .contact::<&'static str>(|c| {
                let i = c.site;
                let y = rays[i].take(c.start, c.end)?;
                let x = c.receipt.light;
                delivered += y.light.powi(2);
                if c.end > END / 2 {
                    patch_tail += y.light.powi(2);
                }
                r.mismatch += c.receipt.escaped + y.escaped;
                r.escaped += ((x - y.light) * B).powi(2);
                let o = emitters[i].step((x + y.light) * B)?;
                r.escaped += o.free.powi(2) + (1. - t * t) * o.exchange.powi(2);
                r.cooled += o.cooled;
                if first[i] == 0 && o.free.powi(2) > 1e-7 {
                    first[i] = c.end;
                }
                r.free[i].push(Detection {
                    at: c.end,
                    field: o.free,
                });
                Ok(t * o.exchange)
            })
            .unwrap();
    }
    r.stored = patch.stock().total() + emitters.iter().map(Emitter::stored).sum::<f64>();
    r.flight = network.stored() + rays.iter().map(Guide::stored).sum::<f64>();
    assert!(r.error() < 1e-8);
    Trial {
        record: r,
        first,
        patch_tail,
        delivered,
    }
}
pub fn run() {
    println!("sites,speed,one_inlet,flight,contact,first_a,first_b,delivered,patch_tail,turns_a,turns_b,low,high,excursion,visible,bounded,free_visible,free_drift,credit,error");
    for size in [2, 12, 29] {
        for speed in [0.25, -0.25, 0.] {
            for (one, flights) in [
                (false, &[1, 3, 7, 12, 29, 43, 55, 90][..]),
                (true, &[29][..]),
            ] {
                for &flight in flights {
                    let s = Seed {
                        size,
                        first: speed,
                        only_a: one,
                        flight: flight * UNIT,
                    };
                    let a = run_pair(s, false);
                    let b = run_pair(s, true);
                    let free = a.record.phase(END / 2, END);
                    let fv = free.visible();
                    let drift = free.excursion();
                    for (contact, t) in [(false, a), (true, b)] {
                        let [i, j] = t.first;
                        let p = t.record.phase(END / 2, END);
                        let visible = t.record.phase(END / 2, 3 * END / 4).visible()
                            && t.record.phase(3 * END / 4, END).visible();
                        let bounded = visible && p.excursion() <= 0.125;
                        let credit = bounded && contact && fv && drift >= 2.;
                        println!("{size},{speed},{one},{flight},{contact},{i},{j},{:.12e},{:.12e},{},{},{:.12e},{:.12e},{:.12e},{visible},{bounded},{fv},{drift:.12e},{credit},{:.5e}",
                        t.delivered,t.patch_tail,p.cycles[0],p.cycles[1],p.min,p.max,p.excursion(),t.record.error());
                    }
                }
            }
        }
    }
}
