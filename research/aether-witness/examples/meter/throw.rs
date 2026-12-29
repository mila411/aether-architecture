//! Physical stops and the forbidden free-copy comparison.
use super::*;
use aether_witness::{Pointer, Shape};
use std::fmt::Write;
pub const THROWS:&str="case,n,past,device,start,release,energy,margin,hit,stop,offset,impact_heat,stored,total_heat,work_R,work_T,R,T,split,balance,transfer_error\n";
pub const PATHS: &str = "k,past,device,R,T,x,v,strain_and_motion,heat\n";
pub const VOTES:&str="case,n,qualified,ideal,solo,twin,off,unpaid,retimed,light,heavy,halves,energy_gap,lower_margin,upper_margin\n";

#[derive(Default)]
struct Record {
    start: usize,
    release: usize,
    energy: f64,
    hit: usize,
    stop: &'static str,
    offset: f64,
    impact: f64,
}
pub fn run(t: &Tape, table: &mut String, votes: &mut String, trace: &mut String) {
    let seen = t.first[0..3].iter().all(|&k| k > 0);
    let ideal =
        t.qualified && seen && (0..2).all(|i| t.ideal[i] >= t.first[i]) && t.ideal[2..] == [0, 0];
    write!(
        votes,
        "{},{},{}",
        t.key(),
        u8::from(t.qualified),
        u8::from(ideal)
    )
    .unwrap();
    let mut margins = [0.; 4];
    let mut complete = true;
    for name in [
        "solo", "twin", "off", "unpaid", "retimed", "light", "heavy", "halves",
    ] {
        let mut g = Shape::calibrated();
        match name {
            "twin" => g.copies = 2,
            "off" => {
                g.drive = 0.;
                g.reference = 0.;
            }
            "light" => g.mass = 0.5,
            "heavy" => g.mass = 2.,
            "halves" => {
                g.copies = 2;
                g.mass /= 2.;
                g.stiffness /= 2.;
                g.drive /= 2.;
                g.reference /= 2.;
            }
            _ => (),
        }
        let mut pass = t.qualified && seen;
        let mut plane = Reading::default();
        for (i, past) in HISTORIES.into_iter().enumerate() {
            let mut m = LampEnd::new(t.start, Pointer::new(g).unwrap());
            let mut a = Audit::default();
            let mut r = Record {
                stop: "-",
                ..Record::default()
            };
            let h = t.step();
            for (k, p) in t.planes.iter().enumerate().skip(1) {
                if name != "retimed" {
                    a.absorb(&mut m, p[i], t.n, k, &mut plane)
                }
                let before = m.wheels;
                let transfer = a.move_for(&mut m, h);
                if name == "retimed" {
                    a.absorb(&mut m, p[i], t.n, k, &mut plane)
                }
                if name == "unpaid" {
                    // An ablation only. Restore the shaft motion that would
                    // have paid this step. Record the resulting budget hole.
                    m.wheels = before;
                    a.error = a.error.max(
                        (m.energy() + a.heat.get() - t.start.energy() - a.absorbed.get()).abs(),
                    );
                } else {
                    a.check(t, &m)
                }
                if m.load.motion.x > 0. && r.start == 0 {
                    r.start = k
                }
                if let Some(e) = transfer.throw {
                    r.release = k;
                    r.energy = e
                }
                if let Some(u) = transfer.impact {
                    assert!(r.hit == 0 && u.heat > 0.);
                    r.hit = k;
                    r.offset = u.offset;
                    r.impact = u.heat;
                    r.stop = u.at.word()
                }
                if t.primary()
                    && matches!(name, "solo" | "twin")
                    && matches!(i, 1 | 2)
                    && (1435..=1810).contains(&k)
                {
                    writeln!(
                        trace,
                        "{k},{},{name},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
                        past.name(),
                        m.wheels.reference,
                        m.wheels.moving,
                        m.load.motion.x,
                        m.load.motion.v,
                        m.load.stored(),
                        a.heat.get()
                    )
                    .unwrap()
                }
            }
            if name == "solo" {
                assert_eq!((r.hit, r.stop.to_string()), t.contact[i]);
                margins[i] = r.energy - g.threshold();
                complete &= r.release > 0;
            }
            pass &= r.hit
                > (if i == 3 {
                    *t.first.iter().max().unwrap()
                } else {
                    t.first[i]
                })
                && r.stop == if i < 2 { "LIP" } else { "ROOF" };
            if r.release > 0 {
                assert_eq!(
                    r.stop,
                    if r.energy >= g.threshold() {
                        "ROOF"
                    } else {
                        "LIP"
                    }
                );
                assert!((r.energy - m.load.stored() - r.impact).abs() < 1e-13)
            }
            let margin = if r.release > 0 {
                format!("{:.16e}", r.energy - g.threshold())
            } else {
                String::new()
            };
            writeln!(table,"{},{},{name},{},{},{:.16e},{margin},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{:.16e},{:.16e}",
                t.key(),past.name(),r.start,r.release,r.energy,r.hit,r.stop,r.offset,r.impact,m.load.energy(),a.heat.get(),
                a.work[0].get(),a.work[1].get(),m.wheels.reference,m.wheels.moving,a.split,a.error,a.torque_error).unwrap();
        }
        write!(votes, ",{}", u8::from(pass)).unwrap();
    }
    if !complete {
        votes.push_str(",,,\n");
        return;
    }
    let lower = -margins[0].max(margins[1]);
    let upper = margins[2].min(margins[3]);
    writeln!(votes, ",{:.16e},{lower:.16e},{upper:.16e}", lower + upper).unwrap();
}
