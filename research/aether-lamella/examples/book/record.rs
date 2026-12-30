//! These tables use the screen row as the common summary. Everything
//! else is keyed by the same run id. An energy cost is a signed net flux.
use super::{files, screen};
use aether_lamella::{
    bench::{Sample, Trial},
    Launch, MARK,
};
use std::{fmt::Write, path::Path};

#[derive(Default)]
struct Sign {
    last: i8,
    changes: usize,
    last_write: usize,
    last_change: usize,
    peak: f64,
    peak_tick: usize,
    paid: f64,
    cost_at_write: f64,
}
impl Sign {
    fn see(&mut self, a: Sample) {
        let v = a.r.permanent();
        self.paid += a.p.echo.work;
        if a.p.echo.slip != 0. {
            if self.last_write == 0 {
                self.cost_at_write = self.paid
            }
            self.last_write = a.tick;
            let sign = if v > 0. {
                1
            } else if v < 0. {
                -1
            } else {
                0
            };
            if sign != 0 {
                if self.last != 0 && self.last != sign {
                    self.changes += 1;
                    self.last_change = a.tick
                }
                self.last = sign;
            }
        }
        if v.abs() > self.peak.abs() {
            self.peak = v;
            self.peak_tick = a.tick
        }
    }
}
pub struct Book {
    l: Launch,
    id: usize,
    small: bool,
    screen: String,
    details: String,
    ledger: String,
}
impl Book {
    pub fn new(small: bool) -> Self {
        Self{
            l:Launch::prepare().unwrap(),id:0, small,
            screen:screen::header(),
            details:"id,case,mode,past,duration,length1,length2,reverse,out,changed,apart,d_band,d_peak,f_peak,live0_start,live1_start,live0_end,live1_end,live0_distance,live1_distance,first_set,signed_peak,peak_tick,last_write,flips,last_flip,cost_at_write,work_before,live0_sign,live1_sign,fixed0_sign,fixed1_sign\n".into(),
            ledger:"id,load,initial,final,road,skin,viscous,port,inertia,projection,pad,damper,integration,arms,receiver,sent,paid,p0,p1,line_error,load_error,local_error,impulse_error,speed,remaining,dx0,dx1,ds,held,retained\n".into()
        }
    }
    pub fn run(&mut self, case: &str, mode: &str, t: Trial, example: bool) {
        self.id += 1;
        if self.small && !example {
            return;
        }
        let id = self.id;
        let mut r = Sign::default();
        let p = t.compare(self.l, |a, _| r.see(a)).unwrap();
        screen::row(&mut self.screen, id, t, &p);
        let v = &p.free.observed;
        let [a, b, _] = v.log;
        let [x, y, _] = p.locked.observed.log;
        let l = t.setup.bridge.length;
        write!(
            self.details,
            "{id},{case},{mode},{},{},{},{},{},{},{},{},{},{:e},{:e}",
            t.past.name(),
            t.duration,
            l[1],
            l[2],
            u8::from(t.setup.reverse),
            v.out,
            p.changed,
            v.hand,
            v.detector_mismatches,
            v.peak_core / MARK,
            t.setup.surface.shear * v.peak_before / MARK
        )
        .unwrap();
        write!(
            self.details,
            ",{},{},{},{},{:e},{:e},{:e},{:e},{},{},{},{},{:e},{:e}",
            a.first_slip,
            b.first_slip,
            a.last_slip,
            b.last_slip,
            a.slip_distance / MARK,
            b.slip_distance / MARK,
            v.first_set / MARK,
            r.peak / MARK,
            r.peak_tick,
            r.last_write,
            r.changes,
            r.last_change,
            r.cost_at_write,
            v.work_before
        )
        .unwrap();
        writeln!(
            self.details,
            ",{},{},{},{}",
            a.hand.sign, b.hand.sign, x.hand.sign, y.hand.sign
        )
        .unwrap();
        for (label, s) in [("live", &p.free), ("fixed", &p.locked)] {
            let m = s.ledger;
            let g = s.bound;
            write!(self.ledger, "{id},{label}").unwrap();
            for n in [
                m.start.energy,
                m.end.energy,
                m.road_heat,
                m.skin_heat,
                m.viscous,
                m.port,
                m.numerical,
                m.plastic_loss,
                m.receiver_heat,
                m.receiver_viscous,
                m.receiver_loss,
                m.end.arms,
                m.end.receiver,
                m.sent,
                m.paid,
                m.start.momentum,
                m.end.momentum,
                m.line_error,
                m.load_error,
                s.observed.peak_balance,
                s.observed.peak_impulse,
                g.speed,
                g.remaining,
                g.hand_travel[0] / MARK,
                g.hand_travel[1] / MARK,
                g.set_travel / MARK,
            ] {
                write!(self.ledger, ",{n:e}").unwrap()
            }
            writeln!(
                self.ledger,
                ",{},{}",
                u8::from(s.both_fixed()),
                u8::from(s.retained())
            )
            .unwrap();
        }
    }
    pub fn save(self, dir: &Path, names: [&str; 3]) {
        files::save(dir, names[0], self.screen);
        files::save(dir, names[1], self.details);
        files::save(dir, names[2], self.ledger);
    }
}
