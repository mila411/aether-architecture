//! Split a closed ring without sending a receipt across the cuts.
//! The audit runs an unsplit reference. Its outputs never drive a child.
use super::native::*;
use aether_spindrift::{bench::*, *};
use std::io::{self, Write};

const CASES_HERE: &[&str] = &[
    "pair",
    "newborn",
    "west",
    "east",
    "neither",
    "warm",
    "substitute",
    "thermal",
    "match",
    "late",
    "stagger",
    "seam",
    "skew",
    "loop",
    "lag",
];
fn start(name: &str) -> Sheet {
    match name {
        "loop" => {
            // Same one-dose return as tracks.csv, on the 32-site ring.
            let mut law = Law {
                hops: 8,
                ..Law::default()
            };
            law.foam.spread = 1. / 64.;
            let mut s = Sheet::new(32, law, 0);
            s.sites[0].loose = DOSE;
            s
        }
        "lag" => Comb::clear(12).sheet(&[true, true, false, true, true, false, false, false]),
        "seam" | "skew" => {
            let mut s = Sheet::new(SIZE, Law::default(), 0);
            s.stream[RESOLUTION * MID - 1].right = if name == "skew" { 2 } else { 1 };
            s.stream[RESOLUTION * MID].left = 1;
            s
        }
        "newborn" => prepare("pair"),
        _ => prepare(name),
    }
}
fn front(name: &str, i: usize, t: usize) -> (Beam, bool) {
    match name {
        "loop" => (
            if i == 0 && t == 0 {
                Beam::new(H * 3., false)
            } else {
                Beam::OFF
            },
            true,
        ),
        "seam" | "skew" => (Beam::OFF, true),
        "lag" if t == 0 => Comb::clear(12).pulse(i),
        "lag" => (Beam::OFF, true),
        "newborn" => input("pair", i, t),
        _ => input(name, i, t),
    }
}

struct Run {
    cuts: [usize; 4],
    actors: [Actor; 3],
    native: bool,
}

#[derive(Default)]
struct Traffic {
    // Internal inspection in the lab includes all inputs and replies
    // at the middle process. Never part of a physical message.
    record: Vec<u64>,
    inward: u64,
    spill: u64,
}
impl Run {
    fn ask(&mut self, j: usize, msg: &[u64], traffic: &mut Traffic) -> io::Result<Vec<u64>> {
        let answer = self.actors[j].ask(msg)?;
        if j == 1 {
            traffic.record.push(msg.len() as u64);
            traffic.record.extend(msg);
            traffic.record.push(answer.len() as u64);
            traffic.record.extend(&answer);
        }
        Ok(answer)
    }
    fn advance(
        &mut self,
        name: &str,
        t: usize,
        hops: usize,
        events: &[Event],
        impact: &[Impact],
        check: &Sheet,
    ) -> io::Result<Traffic> {
        let mut traffic = Traffic::default();
        let mut reply: Vec<Vec<u64>> = Vec::new();
        for j in 0..3 {
            let (a, b) = (self.cuts[j], self.cuts[j + 1]);
            let mut msg = vec![LIGHT];
            for i in a..b {
                let (beam, on) = front(name, i, t);
                msg.extend(beam.ray.components().map(f64::to_bits));
                msg.extend([u64::from(beam.back), u64::from(on)]);
            }
            let out = self.ask(j, &msg, &mut traffic)?;
            assert_eq!(out.len(), 9 + 11 * (b - a));
            for (answer, &e) in out[9..].chunks_exact(11).zip(&events[a..b]) {
                assert_eq!(answer, event(e));
            }
            reply.push(out)
        }
        for hop in 0..hops {
            let mut next = Vec::new();
            for j in 0..3 {
                let west = &reply[(j + 2) % 3];
                let east = &reply[(j + 1) % 3];
                let mut msg = vec![FLY, west[1], east[0]];
                if hop == 0 {
                    msg.extend(&west[6..9]);
                    msg.extend(&east[3..6]);
                }
                if j == 1 {
                    traffic.inward += west[1] + east[0];
                }
                let out = self.ask(j, &msg, &mut traffic)?;
                assert_eq!(out.len(), 3);
                next.push(out);
            }
            reply = next;
        }
        for j in 0..3 {
            let spill = reply[(j + 2) % 3][2];
            traffic.spill += spill;
            let (a, b) = (self.cuts[j], self.cuts[j + 1]);
            let out = self.ask(j, &[LAND, spill], &mut traffic)?;
            let (receipt, state) = out.split_at(8 * (b - a));
            for (answer, &y) in receipt.chunks_exact(8).zip(&impact[a..b]) {
                assert_eq!(answer, contact(y))
            }
            assert_eq!(state, physical(check, a, b));
        }
        Ok(traffic)
    }
}

pub fn run(native: bool) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out,"case,split,t,n,left,right,spawn,joined,inward,spill,paid,jobs,here,offer,hit,received,middle_same,loose,flying,momentum,motion,kinetic,heat,escape,energy,error")?;
    let mut cuts = Run {
        cuts: [0; 4],
        actors: [
            Actor::start(native)?,
            Actor::start(native)?,
            Actor::start(native)?,
        ],
        native,
    };
    for (split, a, b) in [("inside", 40, 56), ("edge", 48, 64), ("shared", 33, 49)] {
        let mut reference = Vec::new();
        let mut initial_middle = Vec::new();
        for &name in CASES_HERE {
            if name == "newborn" && split != "inside" {
                continue;
            }
            let mut s = start(name);
            let n = s.sites.len();
            let mut jobs = 0;
            let initial = s.state();
            let mut energy = initial.energy();
            let mut escape = 0.;
            let target = if n == 32 { 0 } else { MID };
            cuts.cuts = if n == 32 {
                match split {
                    "inside" => [0, 12, 20, 32],
                    "edge" => [0, 16, 24, 32],
                    _ => [0, 9, 17, 32],
                }
            } else {
                [0, a, b, n]
            };
            for j in 0..3 {
                let cmd = init(&s, cuts.cuts[j], cuts.cuts[j + 1]);
                if j == 1 {
                    if name == "pair" {
                        initial_middle = cmd.clone()
                    }
                    if matches!(name, "substitute" | "warm" | "newborn") {
                        assert_eq!(cmd, initial_middle)
                    }
                }
                assert!(cuts.actors[j].ask(&cmd)?.is_empty())
            }
            let mut same = true;
            for t in 0..=24 {
                let fresh = name == "newborn" && t == 2;
                if fresh {
                    // A pristine mid-strip, with no checkpoint or messages
                    // from its predecessor. Reject any nonempty replacement.
                    let virgin = Sheet::new(b - a, s.law(), 0);
                    assert_eq!(physical(&s, a, b), physical(&virgin, 0, b - a));
                    cuts.actors[1].finish()?;
                    cuts.actors[1] = Actor::start(cuts.native)?;
                    assert!(cuts.actors[1].ask(&init(&virgin, 0, b - a))?.is_empty());
                }
                let mut events = vec![Event::default(); n];
                let mut impacts = vec![Impact::default(); n];
                s.step(
                    |i| front(name, i, t),
                    |i, y| {
                        energy += front(name, i, t).0.ray.energy();
                        escape += y.reflected.energy() + y.light.power();
                        events[i] = y
                    },
                    |i, y| impacts[i] = y,
                );
                let r = cuts.advance(name, t, s.law().hops, &events, &impacts, &s)?;
                if name == "pair" {
                    reference.push(r.record)
                } else {
                    same &= r.record == reference[t]
                }
                if matches!(name, "warm" | "substitute" | "newborn") {
                    assert!(same)
                }
                let z = s.state();
                let paid = events.iter().filter(|e| e.paid()).count();
                jobs += paid;
                let landed: u64 = impacts.iter().map(|i| i.amount).sum();
                let error = (energy - escape - z.energy()).abs();
                assert!(error < 1e-10 * (1. + energy));
                assert_eq!(z.amount(), initial.amount());
                assert_eq!(z.momentum, initial.momentum);
                writeln!(out,"{name},{split},{t},{n},{},{},{},{},{},{},{paid},{jobs},{},{},{},{landed},{},{},{},{},{},{},{},{escape},{energy},{error}",
                    cuts.cuts[1],cuts.cuts[2],u8::from(fresh),u8::from(name=="newborn"&&t>=2),r.inward,r.spill,
                    u8::from(events[target].paid()),events[target].offer,impacts[target].amount,u8::from(same),z.loose,z.flying,z.momentum,z.motion,z.kinetic,z.heat)?;
            }
        }
    }
    for actor in &mut cuts.actors {
        actor.finish()?
    }
    out.flush()
}
