#![forbid(unsafe_code)]
//! Look at the same past under several loads and both update orders.
mod common;
use aether_notch::{
    scenes::{loads, scene, Scene},
    study::{tick, Watch},
    twins::distance,
    Design, Ends, Machine, END, TEMP,
};
use common::Run;
use std::fmt::Write;

#[derive(Default)]
struct Tables {
    trials: String,
    film: String,
    prefix: String,
}
impl Tables {
    fn start() -> Self {
        Self{
          trials:String::from("scene,source,ends,rate,probe,inside,load,energy,initial_f,initial_ink,peak,signed,when,swept,first,last,visits,max_work,work,first_ridge,crossings,held,side,stored,tail,stable,pen_in,pen_back,tip,ink,error\n"),
          film:String::from("scene,load,tick,f,v,work,x,p,y,side,ink,held,pen_in,pen_back,tip,peak,swept,crossings\n"),
          prefix:String::from("scene,ridge,before,difference,f_plain,f_record,plain_work,work,x,p,ink,into,back\n"),
        }
    }
    fn trial(&mut self, name: &str, scene: Scene, d: Design, film: bool) {
        let w = Machine::new(d).unwrap();
        let start = scene.release(&w);
        let base = start.energy(d);
        let energy = start.record_energy(d);
        assert_eq!(start.side(d), 0);
        let mut linear = Vec::new();
        for (load, d) in loads(d) {
            let m = Machine::new(d).unwrap();
            let mut x = start.clone();
            let mut r = Watch::start(&m, &x);
            assert_eq!(base, x.energy(d));
            let mut gap = 0.0_f64;
            for i in 0..=END * d.rate {
                if i > 0 {
                    r.advance(&m, &mut x);
                }
                if !film {
                    continue;
                }
                if load == "plain" {
                    linear.push(x.clone());
                }
                if load == "record" && (r.first_ridge.is_none() || r.first_ridge == Some(i)) {
                    let diff = distance(&linear[i], &x);
                    if r.first_ridge == Some(i) {
                        assert_eq!(gap, 0.);
                        writeln!(self.prefix,"{name},{i},{gap:.6e},{diff:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                            linear[i].f(),x.f(),r.work(&linear[i]),r.work(&x),x.ink.q,x.ink.p,x.record_energy(d),r.pen.sent,r.pen.back).unwrap();
                    } else {
                        gap = gap.max(diff);
                    }
                }
                if i % 8 == 0
                    || i == 727
                    || i == 213
                    || i == 217
                    || [r.first, r.first_ridge, r.first_held].contains(&Some(i))
                {
                    writeln!(self.film,"{name},{load},{i},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{:.12},{},{:.12},{:.12},{:.12},{:.12},{:.12},{}",
                      x.f(),x.line.speed(aether_cradle::F),r.work(&x),x.ink.q,x.ink.p,x.position(d),x.side(d),x.record_energy(d),
                      r.stored(),r.pen.sent,r.pen.back,r.tip.net(),r.peak,r.swept,r.crossings).unwrap();
                }
            }
            if load == "bare" && start.confined(d) {
                assert_eq!(r.crossings, 0);
            }
            writeln!(self.trials,"{name},{},{:?},{},{},{},{load},{base:.12},{:.12},{energy:.12},{:.12},{:.12},{},{:.12},{},{},{},{:.12},{:.12},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.6e}",
               scene.source,d.ends,d.rate,d.probe_first,d.inside,r.initial_f,r.peak,r.signed,r.when,r.swept,tick(r.first),tick(r.last),r.visits,r.max_work(),r.work(&x),
               tick(r.first_ridge),r.crossings,tick(r.first_held),x.side(d),r.stored(),r.hold,r.stable,r.pen.sent,r.pen.back,r.tip.net(),x.record_energy(d),r.error).unwrap();
        }
    }
}
// Resume the entire cohort that was initially ready and still had
// an outside record at 128. Keep returns distinct from continuous survival.
fn aging(run: &Run) {
    let d = Design::default();
    let w = Machine::new(d).unwrap();
    let mut s=String::from("seed,time,clean_128,side_128,side,stored,same,continuous,confined,first_exit,first_loss,after,crossings,first,peak,swept,max_work,work,x,p,error\n");
    let seeds: Vec<u64> = if run.small {
        vec![0, 1206, 1978]
    } else {
        (0..2048).collect()
    };
    let mut count = 0;
    for seed in seeds {
        let mut x = w.warm(seed, TEMP, false);
        if x.side(d) != 0 || !x.confined(d) {
            continue;
        }
        let mut r = Watch::finish(&w, &mut x);
        if !r.stored() {
            continue;
        }
        count += 1;
        let base = x.side(d);
        let before = r.crossings;
        let clean = r.clean_gap();
        let mut left = None;
        let mut lost = None;
        let mut visit = None;
        let last = if run.small { 256 } else { 1024 };
        for i in END * d.rate..=last * d.rate {
            if i != END * d.rate {
                r.advance(&w, &mut x);
                if r.crossings > before {
                    left.get_or_insert(i);
                }
                if x.side(d) != base || !r.stored() || left.is_some() {
                    lost.get_or_insert(i);
                }
                if x.f().abs() >= 1. {
                    visit.get_or_insert(i);
                }
            }
            if i % (END * d.rate) == 0 {
                writeln!(s,"{seed},{},{clean},{base},{},{},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e}",
                i/d.rate,x.side(d),r.stored(),x.side(d)==base && r.stored(),left.is_none(),lost.is_none(),
                tick(left),tick(lost),tick(visit),r.crossings,tick(r.first),r.peak,r.swept,r.max_work(),r.work(&x),x.ink.q,x.ink.p,r.error).unwrap();
            }
        }
    }
    assert_eq!(count, if run.small { 3 } else { 92 });
    run.write("aging", &s);
}
fn main() {
    let run = Run::start();
    let mut t = Tables::start();
    for name in [
        "edge", "other", "deep", "late", "born", "dust", "past", "ink", "cold", "lit",
    ] {
        let s = scene(name).unwrap();
        let basic = matches!(name, "cold" | "lit" | "ink" | "other");
        if run.small && !matches!(name, "edge" | "dust" | "past" | "cold" | "lit") {
            continue;
        }
        for rate in [16, 32, 64, 128, 256] {
            for order in 0..4 {
                let standard = rate == 32 && order == 0;
                if (basic || run.small) && !standard {
                    continue;
                }
                let d = Design {
                    rate,
                    probe_first: order % 2 == 1,
                    inside: order >= 2,
                    ..s.d
                };
                t.trial(name, s, d, standard);
                if matches!(name, "edge" | "other") {
                    t.trial(
                        name,
                        Scene {
                            source: "opposite",
                            ..s
                        },
                        d,
                        false,
                    );
                }
            }
        }
        if !run.small && matches!(name, "dust" | "past" | "edge") {
            for ends in [Ends::Linear, Ends::Alike] {
                t.trial(name, s, Design { ends, ..s.d }, false);
            }
        }
    }
    run.write("resolution", &t.trials);
    run.write("passage", &t.film);
    run.write("fork", &t.prefix);
    aging(&run);
}
