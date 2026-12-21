use aether_accord::{bench::*, service::*};
use aether_vigil::returning::Local;

pub fn failures() {
    println!("{HEADER}");
    for mode in Mode::ALL {
        for scale in [1., 2., 4., 8., 12., 16.] {
            for gap in [1, 4, 16, 25] {
                for flight in [12, 13, 14] {
                    for history in [0., 4., 8.] {
                        if history > 0. && (flight != 13 || mode == Mode::Straight) {
                            continue;
                        }
                        let cases = Peer::ALL.map(|peer| Trial {
                            mode,
                            peer,
                            gap,
                            scale,
                            flight,
                            history,
                        });
                        let records = cases.map(|t| run(t, &mut Local));
                        for (&t, r) in cases.iter().zip(&records) {
                            print(t, r, &records[0], &records[2]);
                        }
                    }
                }
            }
        }
    }
}

pub fn returns() {
    println!("mode,peer,scale,contact,b_contacts,alive,inside,outside,prompt,foreign,echo,reference,mouth,sent,load,effect,direct");
    for mode in Mode::ALL {
        for peer in [Peer::Dead, Peer::Live, Peer::Exit, Peer::Resume] {
            for scale in [1., 8., 16.] {
                let t = Trial::new(mode, peer, scale);
                for e in run(t, &mut Local).events {
                    println!(
                        "{},{},{scale},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        mode.name(),
                        peer.name(),
                        e.j,
                        e.k,
                        e.alive as u8,
                        e.inside,
                        e.outside,
                        e.prompt.energy(),
                        e.foreign.energy(),
                        e.returned.energy(),
                        e.reference.energy(),
                        e.mouth.energy(),
                        e.sent.energy(),
                        e.load.energy(),
                        e.effect() as u8,
                        e.direct() as u8
                    );
                }
            }
        }
    }
}
