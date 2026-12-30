#![forbid(unsafe_code)]
use aether_lamella::{
    bench::{Pair, Trial},
    Launch, MARK,
};
fn summary(p: &Pair) {
    for (tag, r) in [("movable", &p.free), ("locked", &p.locked)] {
        let a = &r.observed;
        println!("{tag}, first wave difference {}, first payment {}, first plastic output {}, next input yield {}",a.wave,a.paid,a.receipt,a.first_yield);
        for (k, z) in a.log[..2].iter().enumerate() {
            println!(
                "  hand {k} entered {}, lost {}, returned {}, ends {:+.7} marks",
                z.hand.first,
                z.hand.loss,
                z.hand.again,
                r.end[k].y[0] / MARK
            );
        }
        println!(
            "  net work {:.8e}, permanent offset {:+.7} marks, energy error {:.2e}",
            r.ledger.paid / MARK.powi(2),
            r.receiver.permanent() / MARK,
            r.ledger.energy_error
        )
    }
    println!(
        "different reaction reaches the surface at {}, prevented {}",
        p.reaction,
        p.prevented()
    );
}
fn main() {
    let p = Trial::default()
        .compare(Launch::prepare().unwrap(), |_, _| {})
        .unwrap();
    summary(&p)
}
