#![forbid(unsafe_code)]
//! How much of a life can fit behind one equal snapshot?
mod common;
use aether_loom::{lab::Screen, probe::margin};
use aether_purl::{
    lab::{observe, substeps, thermal, Audit, Ring, END, RATE, READ},
    twins::{replay, verdict, Swap},
    Medium,
};
use std::fmt::Write;

#[derive(Clone, Copy, Default)]
struct Compare {
    peak: f64,
    force: f64,
    same: [bool; 4],
    cross: bool,
    lo: f64,
}
impl Compare {
    fn new() -> Self {
        Self {
            same: [true; 4],
            lo: f64::INFINITY,
            ..Self::default()
        }
    }
    fn see(&mut self, w: &[Ring; 2], j: usize, m: Medium) {
        let [x, y] = w.each_ref().map(|z| z.local(j));
        let a = x.bend().shape();
        let b = y.bend().shape();
        self.cross |= a.is_some() != b.is_some() || x.side() != y.side();
        self.force = self.force.max((x.force(m) - y.force(m)).abs());
        for (u, v) in x.values().into_iter().zip(y.values()) {
            self.peak = self.peak.max((u - v).abs());
            for (same, k) in self.same.iter_mut().zip([1e3_f64, 1e5, 1e7, 1e9]) {
                *same &= (k * u).round() == (k * v).round();
            }
        }
    }
}

struct Pair {
    seed: u64,
    kind: Swap,
    t: usize,
    j: usize,
    sign: i8,
    starts: [Ring; 2],
    ends: [Ring; 2],
}
impl Pair {
    fn row(&self, rate: usize, out: &mut String) {
        let m = Medium::usual(rate);
        let steps = substeps(m);
        let Pair {
            seed,
            kind,
            t,
            j,
            sign,
            ..
        } = *self;
        let mut end = self.starts;
        let mut audit = [Audit::default(); 2];
        let mut dense = [Screen::default(); 2];
        let mut at = [0usize; 2];
        let mut any = [0usize; 2];
        let mut prior = [0usize; 2];
        let mut life = Compare::new();
        let mut held = Compare::new();
        let mut seen = 0;
        let mut death = 0;
        let mut last = 0;
        let mut gap = [f64::INFINITY; 2];
        let mut energy = 0f64;
        let mut errors = [0.; 2];
        // Keep every integration endpoint in a rolling run of the current
        // two-minimum shape. Continue beyond confirmation until it disappears.
        for k in 0..=t * steps + 8 * rate {
            for d in 0..2 {
                let w = &mut end[d];
                let a = &mut audit[d];
                if k > 0 {
                    if a.needs_bound() {
                        m.inspect(w, |l, r| {
                            gap[d] = gap[d].min(aether_loom::probe::bound(l, r))
                        });
                    } else {
                        m.step(w);
                    }
                }
                if k % steps == 0 && k <= t * steps {
                    a.observe(k / steps, m, w, gap[d]);
                    gap[d] = f64::INFINITY;
                }
                let e = (w.energy() - self.starts[d].energy()).abs();
                assert!(e < 1e-5);
                energy = energy.max(e);
                let prev = dense[d];
                dense[d].read(k, &w.line);
                if k <= t * steps {
                    for (i, (old, new)) in prev.spot.iter().zip(dense[d].spot).enumerate() {
                        if new.run == 1 || new.run == 0 || i != j {
                            prior[d] = prior[d].max(old.run);
                        }
                        if i != j {
                            prior[d] = prior[d].max(new.run);
                        }
                    }
                    if let Some(q) = dense[d].arrival(k, rate) {
                        if any[d] == 0 {
                            any[d] = k;
                        }
                        if q.i == j && q.ties == 1 {
                            at[d] = k;
                        }
                    }
                }
                if k == t * steps {
                    errors[d] = w.distance(&self.ends[d]);
                }
            }
            let present = dense.each_ref().map(|a| a.spot[j].two);
            if k <= t * steps && present == [false; 2] {
                life = Compare::new();
                seen = k + 1;
            } else if k > t * steps && present == [false; 2] {
                death = k;
                break;
            } else {
                life.see(&end, j, m);
                last = k;
            }
            if ((t - READ) * steps..=t * steps).contains(&k) {
                held.see(&end, j, m);
                for w in &end {
                    held.lo = held.lo.min(margin(&w.line, j, sign));
                }
            }
        }
        let mut exact = Compare::new();
        exact.see(&self.ends, j, m);
        assert_eq!(exact.peak, 0.);
        let [a, b] = audit;
        let yes = a.history.result::<16>();
        let check = if let Some(r) = a
            .history
            .second
            .filter(|r| r.event.t == t && r.event.i == j && r.event.side == sign)
        {
            verdict(&b, r.event)
        } else {
            "moved"
        };
        let d = |t: usize| t as f64 / rate as f64;
        write!(
            out,
            "{seed},{},{rate},{t},{j},{sign},{yes},{check},{:.8e},{:.8e},{:.8e},{:.8e},",
            kind.name(),
            errors[0],
            errors[1],
            a.history.floor,
            energy
        )
        .unwrap();
        write!(
            out,
            "{},{},{},{},{:.9},{:.9},{:.9},{:.9},{},{:.8e},",
            any[0],
            any[1],
            at[0],
            at[1],
            d(prior[0].saturating_sub(1)),
            d(prior[1].saturating_sub(1)),
            d(seen),
            d(last),
            death > 0,
            held.lo
        )
        .unwrap();
        writeln!(
            out,
            "{:.8e},{:.8e},{},{},{},{},{},{:.8e},{:.8e},{},{},{},{},{}",
            held.peak,
            held.force,
            held.cross,
            held.same[0],
            held.same[1],
            held.same[2],
            held.same[3],
            life.peak,
            life.force,
            life.cross,
            life.same[0],
            life.same[1],
            life.same[2],
            life.same[3]
        )
        .unwrap();
    }
    fn boundary(&self, out: &mut String) {
        for (label, pair) in [("start", self.starts), ("anchor", self.ends)] {
            for (arm, w) in ["return", "first"].into_iter().zip(pair) {
                for (i, (z, v)) in w.line.0.into_iter().zip(w.wave).enumerate() {
                    writeln!(out,"{},{},{},{},{label},{arm},{i},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}",self.seed,self.kind.name(),self.t,self.j,z.x,z.y,v.r,z.a,z.b,v.p).unwrap();
                }
            }
        }
    }
}
fn main() {
    let run = common::Run::start();
    let mut out=String::from("seed,swap,rate,tick,j,sign,a,b,error_a,error_b,floor,energy,first_a,first_b,at_a,at_b,prior_a,prior_b,birth,last,complete,margin,hold,force,side_change,q3,q5,q7,q9,life,life_force,life_change,life3,life5,life7,life9\n");
    let mut state = String::from("seed,swap,tick,j,stage,arm,i,x,y,r,a,b,p\n");
    let m = Medium::usual(RATE);
    for seed in 0..if run.small { 32 } else { 2048 } {
        let w = thermal::<16>(seed, 1.);
        let mut anchor = w;
        let (h, _) = observe(m, w, END, |t, q, a| {
            if a.history.second.is_some_and(|r| r.event.t == t) {
                anchor = *q;
            }
        });
        if h.result::<16>() != "repeat" {
            continue;
        }
        let g = h.second.unwrap().event;
        for kind in [Swap::Axial, Swap::Light, Swap::Third, Swap::All] {
            let b = kind.change(anchor, g.i);
            let q = replay(m, b, anchor, g);
            if verdict(&q.lab, g) != "first" {
                continue;
            }
            let pair = Pair {
                seed,
                kind,
                t: g.t,
                j: g.i,
                sign: g.side,
                starts: [w, q.start],
                ends: [anchor, b],
            };
            pair.row(64, &mut out);
            pair.row(128, &mut out);
            if matches!(
                (seed, kind),
                (25, Swap::Light) | (80, Swap::Axial) | (1015, Swap::Light) | (1796, Swap::Axial)
            ) {
                pair.boundary(&mut state);
                for k in [256, 512] {
                    pair.row(k, &mut out);
                }
            }
        }
    }
    run.write("lives", &out);
    run.write("boundary", &state);
}
