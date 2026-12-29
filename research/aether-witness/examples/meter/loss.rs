//! Compare just the port available at the sensing contacts. Neither
//! recoil nor exhausted heat nor bench memory is part of that port.
use super::*;
use aether_witness::{Motion, Rub};
use std::fmt::Write;
pub const LOSS:&str="case,n,limit,order,substeps,changed,end_first,next,end_last,hand,distinct,peak,quiet,again,rest,dp_quiet,dq_quiet,dp_end,dq_end,gate,drain,slack,error,transfer_error\n";
pub const HANDS:&str="case,n,past,limit,order,substeps,starts,split,max_x,R,T,x_R,v_R,x_T,v_T,work_R,work_T,heat,axial,drain_R,seat_R,drain_T,seat_T,slack\n";
pub const TRACE: &str = "k,past,limit,R,T,x_R,v_R,x_T,v_T,heat,axial,slack_R,seat_R\n";

#[derive(Default, Clone, Copy)]
struct Events {
    peak: f64,
    stop: [usize; 2],
    seat: [usize; 2],
    slack: f64,
}
fn port(m: &LampEnd<Rub>) -> [f64; 6] {
    let [Motion { x: a, v: b }, Motion { x: c, v: d }] = m.load.hands.map(|h| h.motion);
    [m.wheels.reference, m.wheels.moving, a, b, c, d]
}
fn delta(s: [[f64; 6]; 2]) -> f64 {
    (2..6).map(|i| (s[0][i] - s[1][i]).abs()).fold(0., f64::max)
}
fn zero(s: [[f64; 6]; 2]) -> bool {
    s.into_iter().flatten().all(|x| x.to_bits() == 0)
}
#[derive(Default)]
pub struct Report {
    pub first: usize,
    pub count: usize,
    pub peak: f64,
    pub quiet: usize,
    pub again: usize,
    pub rest: usize,
    pub dp: f64,
    pub dq: f64,
    pub last_p: f64,
    pub last_q: f64,
    pub gate: usize,
    pub drain: usize,
    pub slack: f64,
    pub error: f64,
    pub local: f64,
}
/// Boundaries of the first different burst and its successor. Used only
/// to score an already advanced instrument.
#[derive(Clone, Copy)]
pub struct Windows {
    pub start: usize,
    pub end: usize,
    pub next: usize,
    pub last: usize,
}
impl Windows {
    pub fn of(t: &Tape) -> Self {
        let on = |p: &[f64; 4]| p[1] != 0. || p[2] != 0.;
        let differs = |p: &[f64; 4]| p[1] != p[2];
        let start = t.planes.iter().position(differs).unwrap_or(0);
        let last = t.planes.iter().rposition(on).unwrap_or(0);
        let end = if start == 0 {
            0
        } else {
            start + t.planes[start..].iter().take_while(|p| on(p)).count() - 1
        };
        let next = t
            .planes
            .iter()
            .enumerate()
            .skip(end + 1)
            .find(|(_, p)| differs(p))
            .map_or(0, |(k, _)| k);
        if next > 0 {
            assert!(
                t.planes[end + 1..next].iter().all(|p| !on(p)),
                "light before next difference"
            );
        }
        Self {
            start,
            end,
            next,
            last,
        }
    }
}
/// In the reversed split, motion precedes absorption. Subcycling changes
/// only the rubbing contact. The same optical planes still arrive intact.
fn run_pair(
    t: &Tape,
    w: Windows,
    f: f64,
    reverse: bool,
    sub: usize,
    hands: &mut String,
    trace: &mut String,
) -> Report {
    let mut pair = [LampEnd::new(t.start, Rub::new(f).unwrap()); 2];
    let mut out = [Events {
        slack: f64::INFINITY,
        ..Events::default()
    }; 2];
    let mut audit = [Audit::default(); 2];
    let mut plane = Reading::default();
    let order = if reverse { "last" } else { "first" };
    let save = t.primary() && !reverse && sub == 1 && (f == 1. || f == 0.01);
    let mut r = Report::default();
    let mut was_equal = false;
    let mut same_since = 0;
    for (k, p) in t.planes.iter().enumerate().skip(1) {
        for (i, m) in pair.iter_mut().enumerate() {
            let a = &mut audit[i];
            let b = &mut out[i];
            if !reverse {
                a.absorb(m, p[i + 1], t.n, k, &mut plane)
            }
            let mut stop = 0.;
            for _ in 0..sub {
                let dt = t.step() / sub as f64;
                let tr = a.move_for(m, dt);
                for j in 0..2 {
                    if let Some(slack) = tr.stopped[j] {
                        b.stop[j] = k;
                        b.slack = b.slack.min(slack);
                        if j == 0 {
                            stop = slack
                        }
                    }
                    if tr.seated[j] {
                        b.seat[j] = k
                    }
                }
                for h in m.load.hands {
                    b.peak = b.peak.max(h.motion.x)
                }
            }
            if reverse {
                a.absorb(m, p[i + 1], t.n, k, &mut plane)
            }
            a.check(t, m);
            if save && (1440..=2160).contains(&k) {
                let [u, v, x, y, z, d] = port(m);
                writeln!(trace,"{k},{},{f},{u:.16e},{v:.16e},{x:.16e},{y:.16e},{z:.16e},{d:.16e},{:.16e},{:.16e},{stop:.16e},{}",HISTORIES[i+1].name(),a.heat.get(),m.wheels.axial,u8::from(b.seat[0]==k)).unwrap()
            }
        }
        let state = pair.each_ref().map(port);
        let diff = delta(state);
        if diff != 0. {
            if r.first == 0 {
                r.first = k
            }
            r.count += 1;
            r.peak = r.peak.max(diff);
            if r.quiet > 0 && r.again == 0 {
                r.again = k
            }
        }
        if zero(state) {
            if !was_equal {
                same_since = k
            }
            if r.first > 0 && r.quiet == 0 && k >= w.end && k < w.next {
                r.quiet = k;
                r.dp = pair[0].wheels.axial - pair[1].wheels.axial;
                r.dq = audit[0].heat.get() - audit[1].heat.get();
            }
            was_equal = true;
        } else {
            was_equal = false
        }
    }
    if was_equal && r.first > 0 && same_since >= w.last {
        r.rest = same_since
    }
    r.last_p = pair[0].wheels.axial - pair[1].wheels.axial;
    r.last_q = audit[0].heat.get() - audit[1].heat.get();
    r.slack = f64::INFINITY;
    for i in 0..2 {
        let m = pair[i];
        let a = audit[i];
        let b = out[i];
        r.slack = r.slack.min(b.slack);
        r.error = r.error.max(a.error);
        r.local = r.local.max(a.torque_error);
        r.gate += a.changes;
        r.drain += b.stop.iter().filter(|&&s| s > 0).count();
        let [u, v, x, y, z, d] = port(&m);
        let slack = if b.slack.is_finite() { b.slack } else { 0. };
        writeln!(hands,"{},{},{f},{order},{sub},{},{},{:.16e},{u:.16e},{v:.16e},{x:.16e},{y:.16e},{z:.16e},{d:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{},{},{slack:.16e}",
           t.key(),HISTORIES[i+1].name(),a.changes,a.split,b.peak,a.work[0].get(),a.work[1].get(),a.heat.get(),m.wheels.axial,b.stop[0],b.seat[0],b.stop[1],b.seat[1]).unwrap();
    }
    if !r.slack.is_finite() {
        r.slack = 0.
    }
    r
}

pub fn run(t: &Tape, table: &mut String, hands: &mut String, trace: &mut String) {
    let w = Windows::of(t);
    for f in [0., 0.001, 0.01, 0.1, 1.] {
        for (reverse, sub) in [(false, 1), (true, 1), (false, 2), (false, 8)] {
            if (reverse || sub != 1) && !(t.case == "base" && matches!(t.n, 32 | 64 | 128 | 256)) {
                continue;
            }
            let r = run_pair(t, w, f, reverse, sub, hands, trace);
            let order = if reverse { "last" } else { "first" };
            writeln!(table,"{},{f},{order},{sub},{},{},{},{},{},{},{:.16e},{},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{:.16e},{:.16e},{:.16e}",
                t.key(),w.start,w.end,w.next,w.last,r.first,r.count,r.peak,r.quiet,r.again,r.rest,r.dp,r.dq,r.last_p,r.last_q,r.gate,r.drain,r.slack,r.error,r.local).unwrap()
        }
    }
}
