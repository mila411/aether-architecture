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

fn sample() -> Law {
    Law {
        overlap: 0.16,
        exposure: 0.125,
        ..Law::default()
    }
}
pub fn sever() {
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
                let baseline = run(l, x, [12; 3], 96, Cut::None, |_| {});
                if !baseline.slow() || baseline.stages[0].at_payment != 0. {
                    continue;
                }
                for cut in [
                    Cut::StopFirst,
                    Cut::KeepFirst,
                    Cut::Quench,
                    Cut::EraseFirst,
                    Cut::Intercept,
                    Cut::Discharge,
                    Cut::ReverseFirst,
                ] {
                    row(x, l, 12, cut, run(l, x, [12; 3], 96, cut, |_| {}));
                }
            }
        }
    }
}
pub fn train_path() {
    println!("cut,stage,t,a,b,to_a,to_b,q,p,e,ray_a,ray_b,out_a,out_b,next_q,next_p,after,deposit,sites,turns,bound,flying");
    let l = sample();
    for cut in [
        Cut::None,
        Cut::StopFirst,
        Cut::KeepFirst,
        Cut::Quench,
        Cut::EraseFirst,
        Cut::Intercept,
        Cut::Discharge,
        Cut::ReverseFirst,
    ] {
        run(l, 2.5, [12; 3], 96, cut, |f| {
            let c = f.centre;
            println!(
                "{cut:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                f.stage,
                f.slot,
                f.received.a,
                f.received.b,
                f.exit.a,
                f.exit.b,
                c.before.q,
                c.before.p,
                l.energy(c.before),
                c.rays.a,
                c.rays.b,
                c.out.a,
                c.out.b,
                c.after.q,
                c.after.p,
                l.energy(c.after),
                c.deposit(),
                f.paid_sites,
                f.turns,
                f.bound,
                f.flying
            );
        });
    }
}
pub fn balance() {
    header();
    for x in [2.25, 2.475, 2.5, 2.525, 2.75, -2.5] {
        for j in [1, 2, 4, 8, 16, 32] {
            for k in [11, 12, 13, 16, 24] {
                let l = Law {
                    subdivisions: j,
                    ..sample()
                };
                row(
                    x,
                    l,
                    k,
                    Cut::None,
                    run(l, x, [k; 3], 160, Cut::None, |_| {}),
                );
            }
        }
    }
}
