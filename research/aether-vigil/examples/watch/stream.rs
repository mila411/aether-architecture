use aether_vigil::{lab::*, *};

fn snapshot(m: Motion, o: Output) -> [u64; 24] {
    let z = [m.near, m.far, o.reflection, o.tap, o.report, o.dump];
    std::array::from_fn(|j| z[j / 4].components()[j % 4].to_bits())
}

pub fn prefixes() {
    println!("case,gap,wait,third,same_contacts,paid_before,episodes_before,first,stop,continued,different_after,error");
    for (name, x, y) in both() {
        for gap in 1..=96 {
            let at = 1 + gap;
            let mut base = Vec::new();
            let (r, b, ..) = run(
                Witness::default(),
                |t| packet(t, 1, gap, x, y),
                END,
                |_, _, o, m, _| base.push((snapshot(m, o), o)),
            );
            for wait in [1, 4, 8, 16, 32, 64, 128] {
                let third = at + wait;
                let mut pre = Log::default();
                let mut changed = 0;
                let (next, b2, ..) = run(
                    Witness::default(),
                    |t| {
                        if t == third {
                            x
                        } else {
                            packet(t, 1, gap, x, y)
                        }
                    },
                    END,
                    |t, _, o, m, _| {
                        let (s, old) = base[t - 1];
                        if t < third {
                            assert_eq!(snapshot(m, o), s);
                            pre.see(t, o);
                        } else {
                            changed += i32::from(old.report != o.report);
                        }
                    },
                );
                println!(
                    "{name},{gap},{wait},{third},{},{},{},{},{},{},{changed},{:.5e}",
                    third - 1,
                    pre.positive + pre.negative,
                    pre.runs,
                    pre.first,
                    r.label(),
                    next.label(),
                    b.error.max(b2.error)
                );
            }
        }
    }
}

#[derive(Default)]
struct Counts {
    right: usize,
    wrong: usize,
    stale: usize,
    fold: [usize; 4],
    empty: usize,
}
impl Counts {
    fn score(&mut self, log: Log, target: i8) {
        let (a, b) = (log.positive, log.negative);
        if target == 0 {
            self.stale += a + b;
            self.empty += usize::from(a + b == 0);
        } else {
            let (hit, miss) = if target > 0 { (a, b) } else { (b, a) };
            self.right += hit;
            self.wrong += miss;
            self.fold[usize::from(hit > 0) + 2 * usize::from(miss > 0)] += 1;
        }
    }
}
pub fn words() {
    println!("spacing,word,changes,hits,misses,both,silent,quiet_repeats,correct_contacts,wrong_contacts,stale,episodes,paid,energy,left,error");
    for gap in [1, 4, 8, 16, 24, 36, 60, 0] {
        for bits in 0..256 {
            let word = format!("{bits:08b}").replace('0', "H").replace('1', "V");
            let pulses: Vec<_> = word
                .bytes()
                .map(|c| if c == b'H' { H } else { V })
                .collect();
            let mut arrival = [1; 8];
            for i in 1..8 {
                arrival[i] = arrival[i - 1]
                    + if gap > 0 {
                        gap
                    } else {
                        [3, 19, 7, 55, 1, 11, 8][i - 1]
                    };
            }
            let mut log = Log::default();
            let mut counts = Counts::default();
            let mut target = 0;
            let mut changes = 0;
            let (r, b, end) = run(
                Witness::default(),
                |t| {
                    arrival
                        .iter()
                        .position(|&i| i == t)
                        .map_or(DARK, |i| pulses[i])
                },
                arrival[7] + 240,
                |t, _, o, _, _| {
                    if let Some(i) = arrival.iter().position(|&u| u == t) {
                        if i > 0 {
                            if i >= 2 {
                                counts.score(log, target);
                            }
                            log = Log::default();
                            target = if pulses[i] == pulses[i - 1] {
                                0
                            } else if pulses[i] == V {
                                1
                            } else {
                                -1
                            };
                            changes += usize::from(target != 0);
                        }
                    }
                    log.see(t, o);
                },
            );
            counts.score(log, target);
            let [quiet, hit, miss, both] = counts.fold;
            assert_eq!(quiet + hit + miss + both, changes);
            let paid = r.positive + r.negative;
            assert_eq!(counts.right + counts.wrong + counts.stale, paid);
            assert!(end.energy() < FLOOR);
            println!("{gap},{word},{changes},{hit},{miss},{both},{quiet},{},{},{},{},{},{paid},{:.10e},{:.10e},{:.5e}",counts.empty,counts.right,counts.wrong,counts.stale,r.runs,b.report,end.energy(),b.error);
        }
    }
}

/// Never use the prelude as a free setting of initial motion. Retain its
/// effects and charge its power. Compare responses after the next encounter.
pub fn background() {
    println!("prelude,level,delay,gap,case,before,between,after,positive,negative,energy,old,minimum,error");
    for kind in ["still", "pair", "single", "drift", "steady"] {
        for level in [0.0625, 0.25, 1.] {
            if kind == "still" && level != 1. {
                continue;
            }
            for delay in [1, 4, 8, 16, 32, 64, 128] {
                for gap in [1, 4, 8, 16, 24, 36, 48, 64] {
                    for (name, x, y) in both() {
                        let a = 5 + delay;
                        let b = a + gap;
                        let mut before = 0;
                        let mut between = 0;
                        let mut after = Log::default();
                        let mut old = 0.;
                        let mut min = f64::MAX;
                        let (_, book, ..) = run(
                            Witness::default(),
                            |t| {
                                let bias = match kind {
                                    "pair" => packet(t, 1, 4, V, H),
                                    "single" => packet(t, 1, 4, DARK, V),
                                    "drift" => (H + V * 0.25).turn(((t % 17) as f64 - 8.) / 7.),
                                    "steady" => H + V * 0.25,
                                    _ => DARK,
                                };
                                packet(t, a, gap, x, y) + bias * level
                            },
                            END,
                            |t, i, o, m, _| {
                                min = min.min(i.energy());
                                if t == a - 1 {
                                    old = m.energy();
                                }
                                if t < a {
                                    before += i32::from(o.arm() != 0);
                                } else if t < b {
                                    between += i32::from(o.arm() != 0);
                                } else {
                                    after.see(t, o);
                                }
                            },
                        );
                        println!("{kind},{level},{delay},{gap},{name},{before},{between},{},{},{},{:.10e},{old:.10e},{min:.8e},{:.5e}",after.label(),after.positive,after.negative,book.report,book.error);
                    }
                }
            }
        }
    }
}
