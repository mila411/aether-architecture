#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    flight::{exchange, prior, remove, replay, Cord, Windows, N},
    lab::{advance, date, RATE, READ},
    shuttle::{middle, selected, stock, Launch, Trial},
    Motion,
};
use common::Run;
use std::fmt::Write;

struct Tables {
    replay: String,
    frames: String,
    states: String,
    translations: String,
}
impl Tables {
    fn new() -> Self {
        Self{
            replay:"seed,temp,rate,copy,old,new,pa,fa,back,next,developed,old_min,new_min,absent,bound,loose,lost,gain,left,right,middle_error,final_error,energy_error,closure,swapped,swap_cost,off_loose,off_lost,off_work,off_error,off_min,passed\n".into(),
            frames:"seed,temp,copy,t,map,from_z,to_z,from_energy,to_energy,b0,b1,smallest\n".into(),
            states:"seed,temp,copy,t,site,x,y,a,b\n".into(),
            translations:"seed,temp,copy,shift,old,new,first_gap,error\n".into(),
        }
    }
    fn watch(&mut self, tag: &str, k: usize, w: &Cord, t: Windows) {
        let date = (k as i64 - t.zero as i64) * READ as i64 / t.rate as i64;
        let mut label = String::new();
        let mut smallest = f64::INFINITY;
        for i in 0..N {
            let b = w.bend(i);
            smallest = smallest.min(-b.discriminant());
            label.push(match b.shape().map(|z| z.side) {
                None => 'o',
                Some(-1) => 'm',
                Some(1) => 'p',
                _ => 'u',
            });
        }
        writeln!(
            self.frames,
            "{tag},{date},{label},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{smallest:.12}",
            w.bend(t.old).z,
            w.bend(t.new).z,
            stock(w, t.old),
            stock(w, t.new),
            w.0[0].b,
            w.0[1].b
        )
        .unwrap();
        if [0, t.begin, t.source(), t.zero, t.end, 2 * t.zero].contains(&k) {
            for (i, p) in w.0.iter().enumerate() {
                writeln!(
                    self.states,
                    "{tag},{date},{i},{:.17e},{:.17e},{:.17e},{:.17e}",
                    p.x, p.y, p.a, p.b
                )
                .unwrap();
            }
        }
    }
    fn translate(&mut self, tag: &str, m: &Motion, start: Cord, t: Windows) {
        let mut v: Vec<_> = (0..N).map(|i| start.rotated(i)).collect();
        let mut delta = [0.0_f64; N];
        let mut seen = [None; N];
        for k in 0..=2 * t.zero {
            if k > 0 {
                for q in &mut v {
                    m.step(q)
                }
            }
            let a = v[0];
            for (i, q) in v.iter().enumerate() {
                delta[i] = delta[i].max(a.rotated(i).difference(q));
                if k >= t.source() && q.bend((t.old + i) % N).shape().is_none() {
                    seen[i].get_or_insert(k - t.source());
                }
            }
        }
        for i in 0..N {
            writeln!(
                self.translations,
                "{tag},{i},{},{},{},{:.6e}",
                (t.old + i) % N,
                (t.new + i) % N,
                date(seen[i]),
                delta[i]
            )
            .unwrap();
        }
    }

    fn set(&mut self, seed: u64, temp: f64) {
        let cfg = selected();
        let mid = middle::<N>(cfg, seed, temp, Launch::Both);
        let r = Trial::calculate(cfg, mid, RATE);
        if !r.paid {
            return;
        }
        // Frozen windows from the original rate, even for the other grids.
        let detail = seed == 8192 && [0., 1. / 4096.].contains(&temp);
        for rate in [32, 64, 128, 256] {
            if rate != RATE && !detail && seed >= 8208 {
                continue;
            }
            let m = Motion::new(cfg.speed, rate).unwrap();
            for (j, w) in mid.iter().enumerate() {
                let t = Windows::of(r, j, rate);
                let tag = format!("{seed},{temp},{j}");
                let start = prior(&m, *w, t.zero);
                let mut source = start;
                let film = detail && rate == RATE;
                let z = replay(&m, start, t, |k, u| {
                    if k == t.source() {
                        source = *u;
                    }
                    if film && k % (rate / READ) == 0 {
                        self.watch(&tag, k, u, t);
                    }
                });
                if film {
                    self.translate(&tag, &m, start, t);
                }
                let mut predicted = *w;
                advance(&m, &mut predicted, t.zero);
                let rm = remove(&m, source, t);
                let (low, cost) = exchange(&m, z.at_zero, t);
                writeln!(self.replay,"{seed},{temp},{rate},{j},{},{},{},{},{},{},{},{:.12},{:.12},{},{:.12},{},{},{:.12},{:.12},{:.12},{:.6e},{:.6e},{:.6e},{:.6e},{low:.12},{cost:.6e},{},{},{:.12},{:.6e},{:.12},{}",t.old,t.new,t.sign,t.next,r.past.date.unwrap(),r.future.date.unwrap(),z.developed,z.old_min,z.new_min,z.absent,z.bound,date(z.loose),date(z.lost),z.gain,z.left,z.right,z.at_zero.difference(w),z.final_state.difference(&predicted),z.error,z.closure,date(rm.loose),date(rm.lost),rm.cost,rm.err,rm.new_min,z.passed()).unwrap();
            }
        }
    }
}

fn main() {
    let run = Run::start();
    let mut d = Tables::new();
    d.set(8192, 0.);
    for temp in [1. / 65536., 1. / 4096., 1. / 256., 1. / 16., 1. / 4., 1.] {
        for seed in 8192..if run.small { 8194 } else { 8704 } {
            d.set(seed, temp);
        }
    }
    run.write("replay", &d.replay);
    run.write("flight", &d.frames);
    run.write("launch", &d.states);
    run.write("translations", &d.translations);
}
