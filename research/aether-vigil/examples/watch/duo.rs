use aether_vigil::{
    circulation::{steps, Meter, PACES},
    duet::*,
    lab::{packet, Log},
    *,
};

#[derive(Clone, Copy)]
struct Score {
    pace: &'static str,
    gap: usize,
    a: f64,
    b: f64,
    swap: bool,
}
#[derive(Default)]
struct Receipt {
    contacts: usize,
    log: Log,
    arrived: f64,
    routed: f64,
    received: f64,
    arms: Vec<i8>,
    beams: Vec<Ray>,
}
struct Run {
    notes: [Receipt; 2],
    ledger: Meter,
    left: f64,
}

fn perform(s: Score, loss: [f64; 2], mut see: impl FnMut(usize, usize, Ray, Crossing, f64)) {
    let mut pair = Duet::new(loss);
    let mut contacts = [0; 2];
    let mut step = |side: usize| {
        contacts[side] += 1;
        let j = contacts[side];
        let drive = if side == 0 {
            packet(j, 1, s.gap, V, H) * s.a
        } else if j == 1 {
            H * s.b
        } else {
            DARK
        };
        let before = pair.energy();
        let c = pair.contact(side, drive * 4.);
        let after = pair.energy();
        assert!((before + 16. * drive.energy() - after - c.spent).abs() < 1e-8);
        see(side, j, drive, c, after);
    };
    for j in 1..=288 {
        if s.swap {
            step(1);
        }
        for _ in 0..steps(s.pace, j) {
            step(0);
        }
        if !s.swap {
            step(1);
        }
    }
}
fn test(s: Score, loss: [f64; 2]) -> Run {
    let mut r = Run {
        notes: [Receipt::default(), Receipt::default()],
        ledger: Meter::default(),
        left: 0.,
    };
    perform(s, loss, |i, t, x, c, left| {
        let w = &mut r.notes[i];
        w.contacts = t;
        w.log.see(t, c.reaction.body);
        w.arrived += c.arrived.energy();
        if x == DARK {
            w.received += c.reaction.received.energy();
        }
        w.arms.push(c.reaction.body.arm());
        w.beams.push(c.reaction.routed);
        w.routed += c.reaction.routed.energy();

        let m = &mut r.ledger;
        m.input += 16. * x.energy();
        m.spent += c.spent;
        m.check(left);
        r.left = left;
    });
    r
}
pub fn duet() {
    println!("pace,b_first,gap,a_scale,b_scale,a_contacts,first_a,first_b,verdict_b,episodes_b,a_sent,b_arrival,b_received,b_sent,a_arrival,old_alone,peer_alone,neither,b_no_return,a_no_return,first_echo,arm_changes,required,exceeds,input,spent,left,error");
    for pace in PACES {
        for swap in [false, true] {
            for gap in [1, 4, 8, 12, 16, 24, 36] {
                for a in [1., 2., 4., 8.] {
                    for b in [1., 2., 4., 8.] {
                        let s = Score {
                            pace,
                            gap,
                            a,
                            b,
                            swap,
                        };
                        let empty = Score { b: 0., ..s };
                        let live = test(s, [0., 0.]);
                        let old = test(s, [1., 0.]);
                        let peer = test(empty, [0., 0.]);
                        let none = test(empty, [1., 0.]);
                        let open = test(s, [0., 1.]);
                        let [x, y] = &live.notes;
                        let o = old.notes[1].routed;
                        let p = peer.notes[1].routed;
                        let n = none.notes[1].routed;
                        let change = x
                            .beams
                            .iter()
                            .zip(&open.notes[0].beams)
                            .position(|(a, b)| a != b)
                            .map_or(0, |v| v + 1);
                        let flips = x
                            .arms
                            .iter()
                            .zip(&open.notes[0].arms)
                            .filter(|(a, b)| a != b)
                            .count();
                        let needed = y.routed > 0. && o == 0. && p == 0. && n == 0.;
                        let l = live.ledger;
                        println!("{pace},{swap},{gap},{a},{b},{},{},{},{},{},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{o:.10e},{p:.10e},{n:.10e},{:.10e},{:.10e},{change},{flips},{needed},{},{:.10e},{:.10e},{:.10e},{:.5e}",x.contacts,x.log.first,y.log.first,y.log.label(),y.log.runs,x.routed,y.arrived,y.received,y.routed,x.arrived,open.notes[1].routed,open.notes[0].routed,y.routed>y.arrived,l.input,l.spent,live.left,l.error);
                    }
                }
            }
        }
    }
}
pub fn dialogue() {
    println!("score,variant,side,n,drive,arrived,mouth,load,arm,report,routed,stored");
    for (name, s) in [
        (
            "trigger",
            Score {
                pace: "fast",
                gap: 1,
                a: 2.,
                b: 8.,
                swap: true,
            },
        ),
        (
            "answer",
            Score {
                pace: "even",
                gap: 8,
                a: 8.,
                b: 8.,
                swap: false,
            },
        ),
        (
            "switch",
            Score {
                pace: "even",
                gap: 24,
                a: 4.,
                b: 8.,
                swap: false,
            },
        ),
        (
            "pause",
            Score {
                pace: "pause",
                gap: 8,
                a: 8.,
                b: 8.,
                swap: false,
            },
        ),
    ] {
        for (kind, score, loss) in [
            ("full", s, [0., 0.]),
            ("one_way", s, [0., 1.]),
            ("old", s, [1., 0.]),
            ("other", Score { b: 0., ..s }, [0., 0.]),
        ] {
            perform(score, loss, |i, t, x, c, left| {
                let z = c.reaction;
                println!("{name},{kind},{i},{t},{:.10e},{:.10e},{:.10e},{:.10e},{},{:.10e},{:.10e},{left:.10e}",16.*x.energy(),c.arrived.energy(),c.mouth.energy(),z.load.energy(),z.body.arm(),z.body.report.energy(),z.routed.energy());
            });
        }
    }
}
