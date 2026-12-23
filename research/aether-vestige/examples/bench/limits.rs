//! Match a stroke with its own episode. The table of alternatives is
//! solely for the bench. Each physical load needs only the current pulse.
use super::{
    twins::{self, Test},
    *,
};
use aether_vestige::{
    glass::Glass,
    junction::{self as port, DRAW, PRICE},
    launch::Launch,
};

const SECOND: f64 = 9. / 65536.;

#[derive(Default)]
struct End {
    peak: f64,
    next: f64,
    at: Option<usize>,
    port: i8,
    episode: Option<usize>,
    completed: Option<usize>,
    direction: i8,
    // Current episode
    entry: Option<usize>,
    arc: f64,
    turn: Option<usize>,
    sign: i8,
    // One fixed price for the specific trial
    actions: Vec<(usize, i8)>,
}
impl End {
    fn see(&mut self, t: usize, g: Glass, h: Meeting, price: f64) {
        if g.material.law.energy(h.after) <= g.material.law.stiffness {
            self.entry = None;
            self.arc = 0.;
            self.turn = None;
            self.sign = 0;
        } else {
            self.entry.get_or_insert(t);
            self.arc += h.arc / TAU;
            if self.arc.abs() >= 1. && self.turn.is_none() {
                self.turn = Some(t);
                self.sign = self.arc.signum() as i8;
            }
        }
        let work = h.paid * g.scale;
        if work > self.peak {
            self.next = self.peak;
            self.peak = work;
            self.at = Some(t);
            self.port = h.crest;
            self.episode = self.entry;
            self.completed = None;
            self.direction = 0;
        } else {
            self.next = self.next.max(work);
        }
        if self.entry.is_some() && self.episode == self.entry {
            self.completed = self.turn;
            self.direction = self.sign;
        }
        if work >= price {
            self.actions.push((t, h.crest));
        }
    }
}

struct Trial {
    g: Glass,
    price: f64,
    lab: Test,
    arms: [End; 2],
}
impl Trial {
    fn new(g: Glass, price: f64) -> Self {
        Self {
            g,
            price,
            lab: Test::new(g),
            arms: Default::default(),
        }
    }
    fn visit(&mut self, t: usize, f: [Option<Flash>; 4]) {
        for (arm, hit) in self.arms.iter_mut().zip(self.lab.visit(t, f)) {
            arm.see(t, self.g, hit, self.price);
        }
    }
    fn report(&self) -> String {
        let [l, r] = &self.arms;
        let lo = l.next.max(r.next);
        let hi = l.peak.min(r.peak);
        let many = lo.max(l.peak.max(r.peak) / 2.);
        let colors = self.lab.signs();
        let common = self.lab.shared;
        let possible = self.lab.prepared()
            && lo < hi
            && self
                .arms
                .iter()
                .zip(colors)
                .all(|(q, d)| q.port == d && q.at >= common);
        let completed = possible
            && self
                .arms
                .iter()
                .all(|q| q.completed.is_some() && q.direction == q.port);
        let before = completed && self.arms.iter().all(|q| q.completed < q.at);
        let by = completed && self.arms.iter().all(|q| q.completed <= q.at);
        let fixed = possible && self.price > lo && self.price <= hi;
        let script = |q: &End| {
            if q.actions.is_empty() {
                "-".to_string()
            } else {
                q.actions
                    .iter()
                    .map(|(t, p)| format!("{p}@{t}"))
                    .collect::<Vec<_>>()
                    .join("|")
            }
        };
        format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.g.scale,self.g.material.load,self.price,index(common),index(self.lab.mismatch),u8::from(self.lab.prepared()),
            index(l.at),l.port,index(l.completed),l.direction,l.peak,index(r.at),r.port,index(r.completed),r.direction,r.peak,
            lo,hi,many,u8::from(possible),u8::from(completed),u8::from(by),u8::from(before),u8::from(completed&&many<hi),
            u8::from(fixed),u8::from(fixed&&completed),script(l),script(r),self.lab.error)
    }
}
const DETAILS:&str="scale,draw,price,common,unequal,prepared,left_at,left_port,left_turn,left_dir,left_peak,right_at,right_port,right_turn,right_dir,right_peak,low,high,burst_low,possible,both,by,before,burst_both,fixed,fixed_both,left,right,error";

pub fn limits(table: &str) {
    let scan = table == "frontier";
    let mut w = twins::stack(mat(1. / 16.), Launch::twist(), WIDTH);
    let mut trials = vec![];
    if scan {
        for units in (3200..=4800).step_by(50) {
            for j in 1..=64 {
                trials.push(Trial::new(
                    Glass {
                        scale: 1. / f64::from(units),
                        ..port::material(f64::from(j) / 64.)
                    },
                    PRICE,
                ));
            }
        }
    } else {
        for (draw, price) in [(DRAW, PRICE), (17. / 32., SECOND), (1. / 8., PRICE)] {
            trials.push(Trial::new(port::material(draw), price));
        }
    }
    println!("slots,{DETAILS}");
    let n = if scan { END } else { 512 };
    for t in 0..n {
        let feed = port::advance(&mut w);
        for v in &mut trials {
            v.visit(t, feed.pulses);
        }
        if t + 1 == n
            || !scan && [47, 71, 97, 111, 112, 113, 114, 115, 116, 117, 127, 255].contains(&t)
        {
            for v in &trials {
                println!("{},{}", t + 1, v.report());
            }
        }
    }
}
