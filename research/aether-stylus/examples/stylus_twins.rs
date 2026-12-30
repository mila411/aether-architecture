#![forbid(unsafe_code)]
//! Loaded, coasting and mirror trials. Each intervention starts on
//! its own mechanical copy. Nothing here schedules the ordinary touch.
#[path = "book/files.rs"]
mod files;
use aether_stylus::{
    bench::{isolated, Watch, MARK, MESHES},
    twins::{compare, deficit, fixture, trial, DURATION, MODES, NAMES},
    Instrument, State,
};
use std::fmt::Write;

fn summary(out: &mut String, w: Watch) {
    let x = w.x;
    let d = w.d;
    let g = w.g;
    for z in [
        w.first, w.open, w.next, w.contacts, w.held, x.entries, x.first, x.loss, x.again,
        d.entries, d.first, d.loss, d.again, g.entries, g.first, g.loss, g.again,
    ] {
        write!(out, ",{z}").unwrap()
    }
    for z in [
        w.end.y[0],
        w.end.y[1],
        w.end.y[2],
        w.end.gap(),
        x.low,
        x.high,
        w.low_before,
        d.low,
        d.high,
        g.low,
        g.high,
        w.e0,
        w.p0,
        w.dry[0],
        w.dry[1],
        w.dry[2],
        w.numerical,
        w.tip,
        w.heel,
        w.to_reader,
        w.to_core,
        w.peak_store,
        w.residual[0],
        w.residual[1],
        w.local,
        w.force,
    ] {
        write!(out, ",{z:e}").unwrap()
    }
    out.push('\n')
}

struct Tables {
    fixtures: String,
    twins: String,
    phases: String,
    readings: String,
    work: String,
    change: String,
}
impl Tables {
    fn new() -> Self {
        Self{
        fixtures:"name,mode,tap,m,k,f,K,play,bias,drive,initial_stop,initial_reader\n".into(),
        twins:"name,mode,q,side,cut,touch,open,next,contacts,rest,x_entries,x_first,x_loss,x_again,d_entries,d_first,d_loss,d_again,g_entries,g_first,g_loss,g_again,x,y,d,gap,low,high,min_before,d_low,d_high,g_low,g_high,E0,P0,dry_h,dry_r,dry_d,numerical,tip,heel,inflow,return,peak_reader,dE,dP,local,force\n".into(),
        phases:"name,mode,q,last,g_diff,peak_gap,peak_d_sum,d_distinct,old_until,old_full,old_signs\n".into(),
        readings:"name,t,x,y,d,h,r,v,p,other_x,other_y,other_d,tip,foot,core,store,jaw,impulse\n".into(),
        work:"name,q,before,t,zero,hand_target,x_loss,g_loss,normal_x,normal_g,cut_x,cut_g,core,reader,kinetic,need,paid,tip,heel,loss3,residual,first_difference\n".into(),
        change:"q,step,factor,x0,y0,d0,rel,E0,heat,P0,touch,first,g_first,rest,x,g,d,err_e,err_p\n".into(),
    }
    }
    fn log(&mut self, name: &str, mode: &str, q: usize) {
        let t = fixture(name, mode).unwrap();
        let (joint, [start, _], cut) = trial(name, mode, q).unwrap();
        let m = joint.instrument();
        let g = m.reader;
        if q == 4 {
            writeln!(
                self.fixtures,
                "{name},{mode},{},{},{},{:e},{},{:e},{:e},{},{:e},{:e}",
                g.tap.name(),
                g.mass,
                g.spring,
                g.friction,
                g.stiffness,
                g.play,
                g.offset,
                t.drive,
                g.stop_energy(&start),
                m.store(&start)
            )
            .unwrap()
        }
        let mut tip = 0.;
        let mut foot = 0.;
        let r = compare(name, mode, q, |i, [s, b], bill| {
            if q != 4
                || mode != "normal"
                || !matches!(name, "listen" | "near" | "far" | "give" | "over" | "both")
                || i > 1250
            {
                return;
            }
            tip += bill[0].tip;
            foot += bill[0].heel;
            write!(self.readings, "{name},{i}").unwrap();
            for z in s.y.into_iter().chain(s.v).chain(b.y).chain([
                tip,
                foot,
                m.core(&s),
                m.store(&s),
                g.stop_energy(&s),
                bill[0].touch,
            ]) {
                write!(self.readings, ",{z:e}").unwrap()
            }
            self.readings.push('\n')
        })
        .unwrap();
        for (i, w) in r.read.into_iter().enumerate() {
            write!(self.twins, "{name},{mode},{q},{i},{}", cut[i]).unwrap();
            summary(&mut self.twins, w);
        }
        writeln!(
            self.phases,
            "{name},{mode},{q},{},{},{:e},{:e},{},{:e},{:e},{}",
            r.last,
            r.difference,
            r.max_gap,
            r.max_sum,
            r.first_distinct,
            r.old_until,
            r.old_full,
            r.old_signs
        )
        .unwrap();
        if mode == "normal" && matches!(name, "near" | "far" | "edge" | "give" | "over") {
            self.transfer(name, q, r.read[0])
        }
    }
    fn transfer(&mut self, name: &str, q: usize, a: Watch) {
        let (joint, [start, _], _) = trial(name, "normal", q).unwrap();
        let m = joint.instrument();
        let h = DURATION * 64 * q;
        assert!(a.next > a.open && a.open > 0);
        let before = a.next - 1;
        let target = if a.x.again > before {
            a.x.again
        } else if a.g.again > before {
            a.g.again
        } else {
            a.held
        };
        assert!(target > before);
        let live = joint.clone();
        let mut cut = joint.clone();
        let (mut s, mut other) = (start, start);
        let mut zero = 0;
        let mut divergence = 0;
        let mut last = State::default();
        let mut tip = 0.;
        let mut heel = 0.;
        let mut loss = 0.;
        for i in 1..=target {
            let w = live.advance(&mut s, [0.; 2]).unwrap();
            cut.advance(&mut other, [0.; 2]).unwrap();
            if i == a.open {
                cut.open(&other).unwrap()
            }
            if s != other && divergence == 0 {
                divergence = i
            }
            if s.y[0] <= 0. && zero == 0 {
                zero = i
            }
            if i == before {
                last = s
            }
            if i > before {
                tip += w.tip;
                heel += w.heel;
                loss += w.core_loss
            }
        }
        assert_eq!(divergence, a.next);
        assert!(m.reader.stop_energy(&last) == 0. && last.y[0].abs() < MARK);
        let kinetic = m.store(&last) - 0.5 * m.reader.spring * last.y[2] * last.y[2];
        let need = deficit(m, &last).unwrap();
        let paid = m.core(&s) - m.core(&last) + loss;
        write!(
            self.work,
            "{name},{q},{before},{target},{zero},{},{},{}",
            u8::from(a.x.again == target),
            a.x.loss,
            a.g.loss
        )
        .unwrap();
        for z in [
            s.y[0],
            s.gap(),
            other.y[0],
            other.gap(),
            m.core(&last),
            m.store(&last),
            kinetic,
            need,
            paid,
            tip,
            heel,
            loss,
            paid - tip - heel,
        ] {
            write!(self.work, ",{z:e}").unwrap()
        }
        writeln!(self.work, ",{divergence}").unwrap();
        if name != "give" {
            return;
        }
        let at = q * 80;
        assert!(a.d.loss > 0 && at >= a.d.loss && at < before && at < a.g.again && at < a.x.again);
        let mut p = start;
        for _ in 1..=at {
            live.advance(&mut p, [0.; 2]).unwrap();
        }
        assert!(
            p.y[0].abs() < MARK
                && p.gap().abs() < MARK
                && p.y[2].abs() < MARK
                && m.reader.stop_energy(&p) == 0.
        );
        let rel = p.v[2] - m.core_speed(&p);
        for n in -32..=32 {
            let factor = n as f64 / 32.;
            let (z, heat) = impulse(m, p, factor);
            let result = isolated(joint.clone(), z, h - at, 0, |_, _, _| {}).unwrap();
            let row = &mut self.change;
            write!(row, "{q},{at},{factor}").unwrap();
            for v in [
                p.y[0],
                p.y[1],
                p.y[2],
                rel,
                m.energy(&z),
                heat,
                m.momentum(&z),
            ] {
                write!(row, ",{v:e}").unwrap()
            }
            write!(
                row,
                ",{},{},{},{}",
                result.first, result.x.first, result.g.first, result.held
            )
            .unwrap();
            for v in [
                result.end.y[0],
                result.end.gap(),
                result.end.y[2],
                result.residual[0],
                result.residual[1],
            ] {
                write!(row, ",{v:e}").unwrap()
            }
            row.push('\n');
        }
    }
}

/// Multiply only the relative velocity of D versus the old triple.
/// The core receives a common increment. Only the laboratory does this.
fn impulse(m: Instrument, s: State, factor: f64) -> (State, f64) {
    let mass = m.reader.mass;
    let ratio = mass / m.mount.mass();
    let rel = s.v[2] - m.core_speed(&s);
    let delta = rel * (1. - factor);
    let mut p = s;
    for i in [0, 1, 3] {
        p.v[i] += delta * ratio
    }
    p.v[2] -= delta * (1. - ratio);
    let heat = 0.5 * mass * (1. - ratio) * rel * rel * (1. - factor * factor);
    assert!(
        (m.momentum(&p) - m.momentum(&s)).abs() < 1e-17
            && (m.energy(&p) + heat - m.energy(&s)).abs() < 1e-21
    );
    (p, heat)
}
fn main() {
    let (dir, sample) = files::output();
    let mut t = Tables::new();
    for q in MESHES {
        if sample && q != 4 {
            continue;
        }
        for n in NAMES {
            for mode in MODES {
                t.log(n, mode, q)
            }
        }
    }
    for (name, out) in [
        ("fixtures", t.fixtures),
        ("twins", t.twins),
        ("comparison", t.phases),
        ("readings", t.readings),
        ("work", t.work),
        ("direction", t.change),
    ] {
        files::save(&dir, name, out)
    }
}
