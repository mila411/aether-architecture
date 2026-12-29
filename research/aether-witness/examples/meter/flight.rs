//! Does a brake engaged *by the throw* reach rest after the two
//! distinct reports? Check the same lamp through a second engagement.
use super::{loss::Windows, *};
use aether_witness::{Catch, Flyback, Pointer, Shape};
use std::fmt::Write;
pub const FLIGHT:&str="case,n,pressure,edge,substeps,end_burst,next,quiet,last_quiet,again,hand_again,dp,dq,first_lips,all_lips,contacts,error,transfer_error\n";
pub const WORDS:&str="case,n,past,pressure,edge,substeps,release,mark,word,heat,first_slip,R_stop,T_stop,R_seat,T_seat,sequence,energy_end,heat_end\n";
pub const GUIDE: &str = "k,past,guide,x,v,R,T,x_R,v_R,x_T,v_T,heat,axial\n";

#[derive(Default)]
struct Row {
    release: usize,
    hits: Vec<(usize, Catch, f64)>,
    slip: usize,
    stop: [usize; 2],
    seat: [usize; 2],
}

fn zero(m: &LampEnd<Flyback>) -> bool {
    let [a, b] = m.load.pads.hands.map(|h| h.motion);
    let y = m.load.motion();
    m.load.at_rest()
        && [
            y.x,
            y.v,
            a.x,
            a.v,
            b.x,
            b.v,
            m.wheels.reference,
            m.wheels.moving,
        ]
        .into_iter()
        .all(|v| v.to_bits() == 0)
}
fn check_one(
    t: &Tape,
    f: f64,
    end: bool,
    steps: usize,
    table: &mut String,
    words: &mut String,
    guide: &mut String,
) {
    let edge = if end { "end" } else { "start" };
    let w = Windows::of(t);
    let mut port = [LampEnd::new(t.start, Flyback::new(f, end).unwrap()); 4];
    let mut control = [LampEnd::new(t.start, Pointer::new(Shape::calibrated()).unwrap()); 4];
    let mut audit = [Audit::default(); 4];
    let mut rows: [Row; 4] = Default::default();
    let mut plane = Reading::default();
    let mut quiet = 0;
    let mut last = 0;
    let mut again = 0;
    let mut hand_again = 0;
    let mut dp = 0.;
    let mut dq = 0.;
    for (k, p) in t.planes.iter().enumerate().skip(1) {
        for i in 0..4 {
            let r = &mut rows[i];
            let m = &mut port[i];
            let a = &mut audit[i];
            let c = &mut control[i];
            a.absorb(m, p[i], t.n, k, &mut plane);
            if r.hits.is_empty() && p[i] > 0. {
                c.absorb(&plane, t.n).unwrap();
            }
            for _ in 0..steps {
                let dt = t.step() / steps as f64;
                let tr = a.move_for(m, dt);
                a.check(t, m);
                if tr.throw.is_some() && r.release == 0 {
                    r.release = k
                }
                if r.hits.is_empty() {
                    let ct = c.move_for(dt).unwrap();
                    assert_eq!(ct.throw, tr.throw);
                    if tr.impact.is_none() {
                        assert_eq!(c.load.motion, m.load.motion());
                    }
                    if r.release == 0 || (!end && r.release == k && tr.throw.is_some()) {
                        assert_eq!(c.wheels.reference, m.wheels.reference);
                        assert_eq!(c.wheels.moving, m.wheels.moving);
                        assert_eq!(c.load.motion, m.load.motion());
                    }
                    assert_eq!(
                        ct.impact.map(|u| (u.at, u.offset, u.heat)),
                        tr.impact.map(|u| (u.at, u.offset, u.heat))
                    );
                }
                if r.slip == 0 && !m.load.pads.quiet() {
                    r.slip = k
                }
                for j in 0..2 {
                    if tr.stopped[j].is_some() && r.stop[j] == 0 {
                        r.stop[j] = k
                    }
                    if tr.seated[j] && r.seat[j] == 0 {
                        r.seat[j] = k
                    }
                }
                if let Some(u) = tr.impact {
                    assert!(u.heat > 0.);
                    r.hits.push((k, u.at, u.heat))
                }
            }
            if t.primary()
                && !end
                && steps == 1
                && f == 1.
                && (1440..=2020).contains(&k)
                && matches!(i, 1 | 2)
            {
                let y = m.load.motion();
                let [u, v] = m.load.pads.hands.map(|a| a.motion);
                writeln!(guide,"{k},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
                    HISTORIES[i].name(),m.load.guide(),y.x,y.v,m.wheels.reference,m.wheels.moving,u.x,u.v,v.x,v.v,a.heat.get(),m.wheels.axial).unwrap()
            }
        }
        let (x, y) = (&port[1], &port[2]);
        let both = rows[1].hits.first().zip(rows[2].hits.first());
        let clear = k < w.next && k > w.end && both.is_some() && zero(x) && zero(y);
        if t.primary() && f == 1. && !end && steps == 1 {
            assert_eq!(clear, (1956..=1973).contains(&k));
            if clear {
                let (left, right) = both.unwrap();
                assert!(left.0 < k && right.0 < k);
                assert_eq!((left.1, right.1), (Catch::Lip, Catch::Roof));
            }
        }
        if quiet > 0 && k < w.next {
            assert!(clear, "rest must be continuous")
        }
        if clear {
            assert!(p[1] == 0. && p[2] == 0.);
            if quiet == 0 {
                quiet = k;
                dp = x.wheels.axial - y.wheels.axial;
                dq = audit[1].heat.get() - audit[2].heat.get()
            }
            last = k;
        }
        if quiet > 0
            && again == 0
            && (x.wheels.reference != y.wheels.reference || x.wheels.moving != y.wheels.moving)
        {
            again = k
        }
        if quiet > 0
            && hand_again == 0
            && (x.load.guide() != y.load.guide()
                || x.load.motion() != y.load.motion()
                || x.load.pads.hands != y.load.pads.hands)
        {
            hand_again = k
        }
    }
    let mut all = 0;
    let mut first = 0;
    let mut yes = 0;
    let mut error = 0_f64;
    let mut local = 0_f64;
    for (i, r) in rows.iter().enumerate() {
        let a = audit[i];
        error = error.max(a.error);
        local = local.max(a.torque_error);
        let (k, stop, heat) = r
            .hits
            .first()
            .map_or((0, "-", 0.), |(k, x, q)| (*k, x.word(), *q));
        if steps == 1 {
            assert_eq!(t.contact[i], (k, stop.to_owned()))
        }
        first += usize::from(stop == "LIP");
        all += r.hits.len();
        yes += r.hits.iter().filter(|z| z.1 == Catch::Lip).count();
        let seq = r
            .hits
            .iter()
            .map(|(tick, s, _)| format!("{tick}{}", if *s == Catch::Lip { 'L' } else { 'R' }))
            .collect::<Vec<_>>()
            .join(".");
        writeln!(
            words,
            "{},{},{f},{edge},{steps},{},{k},{stop},{heat:.16e},{},{},{},{},{},{},{:.16e},{:.16e}",
            t.key(),
            HISTORIES[i].name(),
            r.release,
            r.slip,
            r.stop[0],
            r.stop[1],
            r.seat[0],
            r.seat[1],
            if seq.is_empty() { "-" } else { &seq },
            port[i].energy(),
            a.heat.get()
        )
        .unwrap();
    }
    writeln!(table,"{},{f},{edge},{steps},{},{},{quiet},{last},{again},{hand_again},{dp:.16e},{dq:.16e},{first},{yes},{all},{error:.16e},{local:.16e}",
       t.key(),w.end,w.next).unwrap()
}
pub fn run(t: &Tape, table: &mut String, words: &mut String, guide: &mut String) {
    for f in [0., 0.01, 0.1, 1.] {
        for steps in [1, 2, 8] {
            for end in [false, true] {
                if (end || steps > 1) && !(t.case == "base" && matches!(t.n, 32 | 64 | 128 | 256)) {
                    continue;
                }
                check_one(t, f, end, steps, table, words, guide)
            }
        }
    }
}
