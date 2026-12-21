use aether_vigil::{
    circulation::{PACES, ROUTE},
    returning::*,
};

pub fn returns() {
    println!("{HEADER}");
    for pace in PACES {
        for gap in [1, 2, 4, 8, 12, 16, 24, 25, 36, 40, 48, 60] {
            let mut dead = vec![];
            for (label, base) in Trial::cases() {
                let t = Trial { pace, gap, ..base };
                let r = trial(t, &mut Local);
                if label == "dead" {
                    dead = r.local.clone();
                }
                print_row(label, t, &r, &dead);
            }
        }
    }
}

pub fn paths() {
    println!("{HEADER}");
    for pace in ["even", "irregular"] {
        for peer in [Peer::Dead, Peer::Other] {
            for (label, d, u, h) in [
                ("aligned", ROUTE, 0., 0.),
                ("short", 12, 0., 0.),
                ("long", 14, 0., 0.),
                ("fast", 6, 0., 0.),
                ("slow", 26, 0., 0.),
                ("quarter", ROUTE, 0., 1.),
                ("turn", ROUTE, 0., 0.25),
                ("slip", ROUTE, 0., 0.05),
                ("faint", ROUTE, 0.0625, 0.),
                ("half", ROUTE, 0.5, 0.),
                ("lost", ROUTE, 1., 0.),
            ] {
                for level in [0.25, 0.5, 1., 1.5, 2., 3., 4.] {
                    let t = Trial {
                        peer,
                        pace,
                        flight: d,
                        phase: h,
                        level,
                        loss: u,
                        ..Trial::default()
                    };
                    let r = trial(t, &mut Local);
                    let dead = trial(
                        Trial {
                            peer: Peer::Dead,
                            level,
                            pace,
                            ..Trial::default()
                        },
                        &mut Local,
                    )
                    .local;
                    let name = format!(
                        "{label}_{}",
                        if peer == Peer::Dead { "alone" } else { "with" }
                    );
                    print_row(&name, t, &r, &dead);
                }
            }
        }
    }
}

pub fn aperture() {
    println!("case,gap,t,b,alive,prompt,self_return,foreign,mouth,spare,reference,load,expected,act,plus,minus,stored,field_error");
    for gap in [4, 25] {
        for (label, base) in Trial::cases() {
            if gap == 25 && !matches!(label, "absent" | "eclipse") {
                continue;
            }
            let t = Trial { gap, ..base };
            let r = trial(t, &mut Local);
            for e in r.events {
                println!("{label},{gap},{},{},{},{:.11e},{:.11e},{:.11e},{:.11e},{:.11e},{:.11e},{:.11e},{:.11e},{},{:.11e},{:.11e},{:.11e},{:.5e}",e.j,e.b,e.alive,e.prompt.energy(),e.returning.energy(),e.foreign.energy(),e.mouth.energy(),e.spare.energy(),e.reference.energy(),e.load.energy(),(e.prompt+e.foreign).energy()/16.,e.act(),e.reported.0.power(),e.reported.1.power(),e.energy,e.error);
            }
        }
    }
}
/// Compare the complete transcripts in both directions. Each pair uses
/// the very same laboratory settings except for the physical substitution.
pub fn pairs() {
    println!("pace,gap,lag,left,right,contacts,b_contacts,bytes,common_contacts,identical,paid_b,received_b,reference_energy,returned_left,returned_right,blocked_left,blocked_right,hidden,extra,blackout,actions_left,actions_right");
    for pace in ["even", "stagger", "irregular"] {
        for gap in 1..=56 {
            let lag = if pace == "stagger" { DELAY + 5 } else { DELAY };
            let t = Trial {
                gap,
                lag,
                pace,
                ..Trial::default()
            };
            let dead = Trial {
                peer: Peer::Dead,
                ..t
            };
            for (a, b, x, y) in [
                ("dead", "replacement", dead, Trial { loss: 1., ..t }),
                (
                    "absent",
                    "eclipse",
                    Trial { loss: 1., ..dead },
                    Trial { flip: true, ..t },
                ),
            ] {
                let l = trial(x, &mut Local);
                let r = trial(y, &mut Local);
                let common = l
                    .local
                    .iter()
                    .zip(&r.local)
                    .take_while(|(x, y)| x == y)
                    .count()
                    / (32 * (A_WIDTH + 1));
                let carried: f64 = r.events.iter().map(|e| e.reference.energy()).sum();
                println!("{pace},{gap},{lag},{a},{b},{},{},{},{common},{},{:.12e},{:.12e},{carried:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{},{},{},{},{}",r.events.len(),r.events.last().unwrap().b,r.local.len(),l.local==r.local,r.initially_paid,r.from_b,l.returned,r.returned,l.removed,r.removed,r.missed,l.unsupported,r.blackouts,l.triggers,r.triggers);
            }
        }
    }
}
