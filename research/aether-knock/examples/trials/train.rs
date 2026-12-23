use super::{flag, n};
use aether_knock::{
    medium::Law,
    train::{run, Cut, Train},
};
fn header() {
    print!("x,exposure,overlap,h,sub,bonds,cut,complete,slow,ordered,pending,dumped,error");
    for j in 0..3 {
        for k in [
            "site",
            "paid",
            "cost",
            "out",
            "born",
            "turned",
            "lost",
            "direction",
            "peak",
            "ever",
            "first",
            "immediate",
            "input",
            "output",
            "bound",
            "flying",
            "removed",
            "flight_at_payment",
        ] {
            print!(",{k}{j}");
        }
    }
    println!();
}
fn row(x: f64, law: Law, bonds: usize, cut: Cut, t: Train) {
    print!(
        "{x},{},{},{},{},{bonds},{cut:?},{},{},{},{},{},{}",
        law.exposure,
        law.overlap,
        law.flight,
        law.subdivisions,
        flag(t.complete()),
        flag(t.slow()),
        flag(t.in_order()),
        t.pending,
        t.lost,
        t.error
    );
    for s in t.stages {
        let w = s.watch;
        print!(
            ",{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            n(s.site),
            n(w.paid),
            w.first_deposit,
            w.first_out,
            n(w.born),
            n(w.turned),
            n(w.lost),
            s.direction,
            s.peak,
            s.ever,
            n(s.first_light),
            s.immediate,
            s.offered,
            s.sent,
            s.bound,
            s.flying,
            s.removed,
            s.at_payment
        );
    }
    println!();
}
pub fn handoff() {
    header();
    for a in 3..=12 {
        for j in 0..=32 {
            for h in [0.5, 1., 1.5] {
                let x = f64::from(a) * 0.5;
                let l = Law {
                    exposure: f64::from(j) / 32.,
                    overlap: 1. / (x * x),
                    flight: h,
                    ..Law::default()
                };
                let t = run(l, x, [12; 3], 96, Cut::None, |_| {});
                row(x, l, 12, Cut::None, t);
            }
        }
    }
}
