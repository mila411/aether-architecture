use super::flag;
use aether_knock::search::{candidates, Fork, Kind, Passage, EXPOSURES, GAINS};
use std::collections::BTreeMap;
use std::fmt::Display;
fn show<T: Display>(rows: impl Iterator<Item = T>) -> String {
    rows.map(|x| x.to_string()).collect::<Vec<_>>().join("|")
}
fn code(p: &Passage, g: u32) -> String {
    show(p.code(g).into_iter().flatten())
}
fn light(p: &Passage) -> String {
    show(p.tape.iter().flat_map(|s| [s.got.a, s.got.b]))
}

fn scan(examples: bool, negative: bool) {
    for site in 1..=3 {
        for e in EXPOSURES {
            let mut trials = candidates(site, e);
            if negative {
                for trial in &mut trials {
                    trial.invert();
                }
            }
            for f in &trials {
                if f.got.spinning && !f.stopped {
                    assert_eq!(f.got.incident.b, 0.);
                    assert_eq!(f.got.incident.a < 0., negative);
                }
            }
            for g in GAINS {
                let mut bins: BTreeMap<_, [Vec<&Fork>; 2]> = BTreeMap::new();
                let mut counts = [0; 2];
                for trial in &trials {
                    let id = match trial.classify(g) {
                        Kind::Active => 0,
                        Kind::Remnant => 1,
                        Kind::Other => continue,
                    };
                    counts[id] += 1;
                    bins.entry(trial.got.code(g)).or_default()[id].push(trial);
                }
                let mut pairs = 0;
                let mut mixed = 0;
                let mut both = 0;
                let mut same_cost = 0;
                let mut first = None;
                for (k, [active, residual]) in &bins {
                    if active.is_empty() || residual.is_empty() {
                        continue;
                    }
                    mixed += 1;
                    for &a in active {
                        for &b in residual {
                            pairs += 1;
                            let rev = a.reverse.code(g) == b.reverse.code(g);
                            if rev {
                                both += 1;
                            }
                            if a.history.amplitude == b.history.amplitude {
                                same_cost += 1;
                            }
                            if first.is_none() {
                                first = Some((a, b, k));
                            }
                        }
                    }
                }
                if !examples {
                    println!(
                        "{site},{e},{g},2821,{},{},{},{},{mixed},{pairs},{both},{same_cost}",
                        trials.len(),
                        counts[0],
                        counts[1],
                        bins.len()
                    );
                } else if let Some((a, b, _)) = first {
                    for (label, t) in [("active", a), ("remnant", b)] {
                        println!("{site},{e},{g},{label},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",t.history.amplitude,t.history.age,t.turn,flag(t.stopped),t.flying,t.got.start,t.got.impact,t.got.after,t.got.emitted,t.dark.emitted,light(&t.got),light(&t.dark),light(&t.reverse),code(&t.got,g),code(&t.dark,g),code(&t.reverse,g),t.got.emitted-t.dark.emitted);
                    }
                }
            }
        }
    }
}
pub fn grid() {
    println!("site,exposure,gain,total,turned,active,remnant,records,mixed,pairs,reverse_pairs,same_cost");
    scan(false, false);
}
pub fn examples() {
    println!("site,exposure,gain,label,a,age,turn,stopped,flying,start,impact,after,work,dark_work,read,dark,reverse,code,dark_code,reverse_code,extra");
    scan(true, true);
}
pub fn inverse() {
    println!("site,exposure,gain,total,turned,active,remnant,records,mixed,pairs,reverse_pairs,same_cost");
    scan(false, true);
}
