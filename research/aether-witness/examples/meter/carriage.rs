//! Move the roof, or freeze its height with the same moving load.
use super::*;
use aether_witness::Carriage;
use std::fmt::Write;

pub const SLIDES:&str="case,n,past,device,split,pin,y,roof,release,energy,margin,impact,stop,landing_heat,slide_energy,pointer_energy,drag_and_clamp,heat,work_R,work_T,R,T,error,transfer_error\n";
pub const SCORE: &str = "case,n,qualified,free,solo,parked,slide,reverse\n";
pub const PATH: &str = "k,R,T,y,u,roof,x,v,heat,pinned\n";
pub fn run(t: &Tape, rows: &mut String, votes: &mut String, path: &mut String) {
    let see = t.qualified && t.first[..3].iter().all(|&k| k != 0);
    let ideal = see && (0..2).all(|i| t.ideal[i] >= t.first[i]) && t.ideal[2..] == [0, 0];
    let threshold = |i: usize| {
        if i == 3 {
            *t.first.iter().max().unwrap()
        } else {
            t.first[i]
        }
    };
    let expected = |i: usize| if i < 2 { "LIP" } else { "ROOF" };
    let solo = see
        && t.contact
            .iter()
            .enumerate()
            .all(|(i, (k, word))| *k > threshold(i) && word == expected(i));
    write!(
        votes,
        "{},{},{},{}",
        t.key(),
        u8::from(t.qualified),
        u8::from(ideal),
        u8::from(solo)
    )
    .unwrap();
    let mut plane = Reading::default();
    let mut flights = [None; 4];
    for device in ["parked", "slide", "reverse"] {
        let mut pass = see;
        for (i, past) in HISTORIES.into_iter().enumerate() {
            let mut m = LampEnd::new(
                t.start,
                Carriage::calibrated(device != "parked", device == "reverse"),
            );
            let mut a = Audit::default();
            let (mut pin, mut release, mut hit) = (0, 0, 0);
            let (mut stop, mut e, mut paid) = ("-", 0., 0.);
            for (k, p) in t.planes.iter().enumerate().skip(1) {
                a.absorb(&mut m, p[i], t.n, k, &mut plane);
                let tr = a.move_for(&mut m, t.step());
                a.check(t, &m);
                assert!(pin == 0 || m.load.pinned(), "carriage unclamped during run");
                if m.load.pinned() && pin == 0 {
                    pin = k
                }
                if let Some(energy) = tr.throw {
                    e = energy;
                    release = k;
                    if device == "parked" {
                        flights[i] = Some(energy)
                    }
                    if device == "slide" {
                        assert_eq!(flights[i], Some(energy))
                    }
                }
                if let Some(u) = tr.impact {
                    assert!(hit == 0 && u.heat > 0.);
                    hit = k;
                    stop = u.at.word();
                    paid = u.heat;
                }
                if device == "slide"
                    && t.primary()
                    && i == 1
                    && ((k % 8 == 0 && k <= 1840) || (1457..=1545).contains(&k))
                {
                    let mvt = m.load.pointer.motion;
                    writeln!(
                        path,
                        "{k},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{}",
                        m.wheels.reference,
                        m.wheels.moving,
                        m.load.slide.x,
                        m.load.slide.v,
                        m.load.pointer.shape().roof,
                        mvt.x,
                        mvt.v,
                        a.heat.get(),
                        u8::from(m.load.pinned())
                    )
                    .unwrap()
                }
            }
            let y = m.load.slide.x;
            let p = m.load.pointer;
            let g = p.shape();
            let margin = e - g.threshold();
            if release > 0 {
                assert_eq!(stop, if margin >= 0. { "ROOF" } else { "LIP" });
                assert!((e - p.energy() - paid).abs() < 1e-13)
            }
            pass &= hit > threshold(i) && stop == expected(i);
            let margin = if release > 0 {
                format!("{margin:.16e}")
            } else {
                String::new()
            };
            writeln!(rows,"{},{},{device},{},{pin},{y:.16e},{:.16e},{release},{e:.16e},{margin},{hit},{stop},{paid:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
                t.key(),past.name(),a.split,g.roof,m.load.held(),p.energy(),a.heat.get()-paid,a.heat.get(),a.work[0].get(),a.work[1].get(),m.wheels.reference,m.wheels.moving,a.error,a.torque_error).unwrap()
        }
        write!(votes, ",{}", u8::from(pass)).unwrap();
    }
    votes.push('\n')
}
