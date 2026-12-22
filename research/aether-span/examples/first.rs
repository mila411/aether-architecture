#![forbid(unsafe_code)]
use aether_span::{bench::*, readout::*};
fn main() {
    let s = Setup::default();
    for (u, v, g) in [
        (3., 3., 4.),
        (3.2, 2.9, 4.),
        (3.1, 3., 2.),
        (3., 3., 0.),
        (0., 3., 4.),
        (3., 0., 0.),
    ] {
        let w = Setup {
            rule: Pulse { rate: u, ..s.rule },
            eye: Pulse {
                rate: v,
                bias: g,
                ..s.eye
            },
            ..s
        };
        let x = survey(w);
        println!(
            "{u} {v} {g} births {} {} gaps {} drive {:.4} paid {:.5} drift {:.6} ",
            x.rule_births, x.eye_births, x.blanks, x.start, x.paid, x.drift
        );
        for e in x.visits {
            let shape = |s: Shape| format!("{:.3} {:.3}", s.distance, s.width);
            let label = |r: Reading| match r {
                Reading::Present(q) => shape(q),
                Reading::Absent => "dark".into(),
                _ => "?".into(),
            };
            println!(
                "t={:4} {:4}  {} {:3} | {:12} {:12} old {:12} {} miss {:.6}",
                e.t,
                e.j,
                e.blanks,
                e.longest,
                e.physical.map_or("-".into(), shape),
                label(e.read()),
                label(
                    e.contact
                        .input
                        .trace
                        .map_or(Reading::Unresolved, Mark::read)
                ),
                e.contact.input.reply(),
                e.contact.echo.scatter
            )
        }
    }
}
