#![forbid(unsafe_code)]
mod common;
#[path = "common/criterion.rs"]
mod criterion;
use aether_loom::lab::Spot;
use aether_purl::{
    design::Setting,
    lab::{advance, substeps, Ring, READ},
    press::{read, turn, Mode},
    twins::{past, Swap},
    Control, Medium,
};
use std::fmt::Write;
struct Book {
    windows: String,
    starts: String,
    scores: String,
    local: String,
    release: String,
}
impl Book {
    fn record(&mut self, name: &str, role: &str, mut w: Ring, j: usize, t: usize) {
        let m = Medium::usual(64);
        let n = substeps(m);
        for (i, (p, q)) in w.line.0.into_iter().zip(w.wave).enumerate() {
            writeln!(
                self.starts,
                "{name},{role},{t},{j},{i},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}",
                p.x, p.y, q.r, p.a, p.b, q.p
            )
            .unwrap();
        }
        let mut born = None;
        let mut until = 0;
        let mut seen = 0;
        let mut visit = Spot::default();
        for k in 0..=(t + 8 * READ) * n {
            if k > 0 {
                m.step(&mut w);
            }
            let v = w.local(j);
            let shape = v.bend().shape();
            visit.read(k, shape);
            if visit.born {
                born = Some((k, w));
            }
            if k == t * n {
                for (i, z) in v.values().into_iter().enumerate() {
                    writeln!(
                        self.local,
                        "{name},{role},{t},{j},{i},{z:.17e},{},{:.12},{:.12}",
                        v.side(),
                        v.force(m),
                        v.power(m)
                    )
                    .unwrap();
                }
                seen = visit.at;
            }
            if k > t * n && visit.at != seen {
                break;
            }
            if k + 4 * 64 >= t * n && k % 2 == 0 {
                writeln!(
                    self.windows,
                    "{name},{role},{t},{j},{k},{},{},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                    shape.is_some(),
                    v.side(),
                    v.bend().z,
                    shape.map_or(0., |s| s.reserve),
                    v.chord(),
                    v.shear(),
                    v.force(m),
                    v.power(m)
                )
                .unwrap();
            }
            if k > t * n && !visit.two {
                until = k;
                break;
            }
        }
        let (k, state) = born.unwrap();
        assert!(k == seen && until > t * n);
        // Only the laboratory can remove a force at this exact site and
        // time. Use the shape as it was first found on the live arm.
        for (arm, control) in [
            ("live", Control::Free),
            ("off", Control::Detached(j)),
            ("supply", Control::Driven(j)),
        ] {
            let mut v = state;
            let mut spot = Spot::default();
            let mut at = 0;
            let mut max = 0;
            let mut external = 0.;
            let mut energy = 0.;
            let mut err = 0.0_f64;
            let mut held = 0;
            for step in k..until {
                if step > k {
                    let bill = m.measure(&mut v, control);
                    external += bill.external;
                    energy += bill.into[j];
                    err = err.max((v.energy() - state.energy() - external).abs());
                }
                spot.read(step, v.line.bend(j).shape());
                max = max.max(spot.run);
                if step == t * n {
                    at = spot.side;
                    if spot.run > 64 {
                        held = at;
                    }
                }
            }
            writeln!(self.release,"{name},{role},{arm},{j},{k},{until},{t},{at},{held},{max},{energy:.12},{external:.12},{err:.6e}").unwrap();
        }
    }
}
fn main() {
    let r = common::Run::start();
    let mut u = Book {
        windows: String::from("case,role,tick,j,k,place,side,z,reserve,s,shear,force,power\n"),
        starts: String::from("case,role,tick,j,i,x,y,r,a,b,p\n"),
        scores: criterion::header(),
        local: String::from("case,role,tick,j,n,value,side,force,power\n"),
        release: String::from(
            "case,role,arm,j,birth,until,tick,side,held,longest,into,external,error\n",
        ),
    };
    let m = Medium::usual(64);
    for (seed, extra, bits, name) in [
        (80, 0, 0, "triple"),
        (1118, 0, 0, "whole"),
        (514, 49214, 24, "rare"),
        (915, 0, 0, "push"),
    ] {
        let setup = Setting::for_seed(seed).unwrap();
        let (s, [a, b]) = setup.prepare(extra, bits);
        let j = s.j;
        let t = read(m, a, true).second.unwrap().event.t;
        let first = read(m, b, false).first.unwrap().event.t;
        u.record(name, "return", a, j, t);
        u.record(name, "first", b, j, first);
        if seed == 80 {
            let c = turn(a, s.i, Mode::Axial, 5);
            let mut anchor = a;
            advance(m, &mut anchor, t * substeps(m));
            let pair = Swap::Axial.change(anchor, j);
            u.record(
                name,
                "other",
                c,
                j,
                read(m, c, false).first.unwrap().event.t,
            );
            u.record(name, "replay", past(m, pair, t), j, t);
            let v = pair.local(j);
            for (i, z) in v.values().into_iter().enumerate() {
                writeln!(
                    u.local,
                    "{name},twin,{t},{j},{i},{z:.17e},{},{:.12},{:.12}",
                    v.side(),
                    v.force(m),
                    v.power(m)
                )
                .unwrap();
            }
        }
        for rate in [64, 128, 256, 512, 1024, 2048] {
            if r.small && rate != 64 {
                continue;
            }
            criterion::pair(&mut u.scores, setup, extra, bits, rate);
        }
        if r.small {
            break;
        }
    }
    r.write("windows", &u.windows);
    r.write("arrivals", &u.starts);
    r.write("narrow", &u.scores);
    r.write("local", &u.local);
    r.write("exits", &u.release);
}
