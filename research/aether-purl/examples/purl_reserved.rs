#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    lab::{date, First, Screen},
    probe::{bound, margin},
};
use aether_purl::{
    design::{Setting, SETTINGS},
    lab::{substeps, Audit, History, Ring, END, RATE, READ},
    press::{compare, floor},
    Medium,
};
use std::fmt::Write;

#[derive(Clone, Copy, Default)]
struct Life {
    birth: usize,
    clean: bool,
    min: f64,
    impulse: f64,
    work: f64,
    margin: f64,
    longest: usize,
    run: usize,
}
impl Life {
    fn reset(&mut self, k: usize) {
        *self = Self {
            birth: k,
            clean: true,
            ..Self::default()
        };
    }
}
struct Trial {
    history: History,
    first: Option<First>,
    second: Option<First>,
    held: Life,
    closed: Option<usize>,
    pass: bool,
}
fn matches(p: Option<First>, q: Option<First>, sub: usize) -> bool {
    matches!((p,q),(Some(a),Some(b)) if a.ties==1&&b.ties==1&&a.i==b.i&&a.side==b.side&&a.t.abs_diff(b.t*sub)<=sub)
}

fn trial(mut w: Ring, s: Setting, returning: bool, rate: usize) -> Trial {
    let m = Medium::usual(rate);
    let sub = substeps(m);
    let mut dense = Screen::default();
    let mut audit = Audit::default();
    let mut first = None;
    let mut second = None;
    let mut life = Life::default();
    let mut closed = None;
    let mut to = None;
    let mut lo = f64::INFINITY;
    let mut last = vec![(0., 0., 0.); rate + 1];
    let dir = f64::from(if returning { s.direction } else { -s.direction });
    let mut pass = false;
    for k in 0..=(END + 8 * READ) * sub {
        if k > 0 {
            if to.is_none() && audit.needs_bound() {
                m.inspect(&mut w, |a, b| lo = lo.min(bound(a, b)));
            } else {
                m.step(&mut w);
            }
        }
        dense.read(k, &w.line);
        if let Some(q) = dense.arrival(k, rate) {
            if first.is_none() {
                first = Some(q);
            } else if second.is_none() {
                second = Some(q);
            }
        }
        let spot = dense.spot[s.j];
        if spot.born {
            life.reset(k);
        }
        let v = w.local(s.j);
        let f = v.force(m);
        if spot.side != 0 {
            let ok = spot.side == s.side && dir * f > 0.;
            life.clean &= ok;
            life.run = if ok { life.run + 1 } else { 0 };
            life.longest = life.longest.max(life.run);
        } else {
            life.run = 0;
        }
        last[k % (rate + 1)] = (f, v.power(m), margin(&w.line, s.j, s.side));
        if let Some(at) = to {
            if !spot.two {
                closed = Some(k);
                break;
            }
            if k >= at + 8 * rate {
                break;
            }
        } else if k % sub == 0 {
            audit.observe(k / sub, m, &w, lo);
            lo = f64::INFINITY;
            let h = audit.history;
            let arrival = if returning { h.second } else { h.first };
            if let Some(q) = arrival {
                if q.event.ties != 1 || q.event.i != s.j || q.event.side != s.side {
                    break;
                }
                to = Some(k);
                life.min = f64::INFINITY;
                life.margin = f64::INFINITY;
                for j in k - rate..=k {
                    let (force, p, r) = last[j % (rate + 1)];
                    let weight = if j == k || j == k - rate { 0.5 } else { 1. };
                    life.impulse += weight * force / rate as f64;
                    life.work += weight * p / rate as f64;
                    life.min = life.min.min(dir * force);
                    life.margin = life.margin.min(r);
                }
                pass = matches(first, h.first.map(|r| r.event), sub)
                    && (!returning || matches(second, h.second.map(|r| r.event), sub))
                    && life.margin > 0.
                    && life.min > 0.;
            } else if k == END * sub {
                break;
            }
        }
    }
    if to.is_none() {
        life = Life::default();
    }
    Trial {
        history: audit.history,
        first,
        second,
        held: life,
        closed,
        pass,
    }
}
fn pair(out: &mut String, design: Setting, seed: u64, bits: u32, rate: usize) {
    let (s, [w, v]) = design.prepare(seed, bits);
    let a = trial(w, s, true, rate);
    let b = trial(v, s, false, rate);
    let h = a.history;
    let g = b.history;
    let mut result = compare(h, g);
    if matches!(result, "out" | "in") {
        let p = h.first.unwrap().event;
        if p.i != s.i || h.second.unwrap().event.i != s.j || p.side != s.side {
            result = "moved";
        } else if (result == "out") != (s.direction > 0) {
            result = "flipped";
        }
    }
    let sample = matches!(result, "out" | "in");
    let dense = sample && a.pass && b.pass;
    let all = dense && a.held.clean && b.held.clean && a.closed.is_some() && b.closed.is_some();
    write!(out,"{},{seed},{bits},{rate},{},{},{},{},{:.10},{},{},{},{},{},{},{:.10e},{:.10e},{result},{dense},{all}",s.seed,s.i,s.j,s.side,s.direction,w.energy(),h.result::<16>(),date(h.first.map(|p|p.event.t)),date(h.gap),date(h.second.map(|p|p.event.t)),date(g.first.map(|p|p.event.t)),date(a.second.map(|p|p.t)),floor(h.second.unwrap_or_default()),floor(g.first.unwrap_or_default())).unwrap();
    for x in [a, b] {
        let r = x.held;
        write!(
            out,
            ",{},{},{},{},{},{},{:.10e},{:.10e},{:.10e},{:.10e}",
            date(x.first.map(|p| p.t)),
            r.birth,
            date(x.closed),
            r.clean,
            r.longest,
            x.pass,
            r.min,
            r.margin,
            r.impulse,
            r.work
        )
        .unwrap();
    }
    out.push('\n');
}
fn main() {
    let run = common::Run::start();
    let mut out=String::from("design,seed,bits,rate,i,j,side,dir,energy,a,first,gap,second,b,second_step,fa,fb,result,dense,whole");
    for arm in ["a", "b"] {
        for name in [
            "first", "birth", "closed", "clean", "long", "pass", "force", "margin", "impulse",
            "work",
        ] {
            write!(out, ",{name}_{arm}").unwrap();
        }
    }
    out.push('\n');
    for s in SETTINGS {
        if run.small && !matches!(s.seed, 915 | 80) {
            continue;
        }
        for rate in [RATE, 128, 256, 512] {
            pair(&mut out, s, 0, 0, rate);
        }
        for bits in [24, 16, 8, 4] {
            for seed in 49152..if run.small { 49154 } else { 49216 } {
                pair(&mut out, s, seed, bits, RATE);
            }
        }
    }
    run.write("reserved", &out);
}
