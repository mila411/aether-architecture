use super::*;
use aether_vestige::{
    glass::Glass,
    junction::{self as port, amplitude, stroke, Pair, DRAW, PRICE},
    launch::Launch,
};

pub(super) fn stack(m: Material, lamp: Launch, width: usize) -> World {
    let mut w = World::dark(
        Bonds {
            width,
            ..Bonds::stack(Wiring::Advance)
        },
        m,
    );
    lamp.column(&mut w);
    lamp.reflected().at(&mut w, 0);
    w
}

#[derive(Default)]
struct Score {
    arc: f64,
    peak: f64,
    turn: Option<usize>,
    turn_sign: i8,
    first: Option<usize>,
    direction: i8,
    first_work: f64,
    more: f64,
    payments: usize,
    actions: Vec<(usize, i8)>,
    units: usize,
    paid: f64,
}
impl Score {
    fn rotate(&mut self, t: usize, law: Law, c: Meeting) {
        if law.energy(c.after) <= law.stiffness {
            self.arc = 0.;
            return;
        }
        self.arc += c.arc / TAU;
        self.peak = self.peak.max(self.arc.abs());
        if self.arc.abs() >= 1. && self.turn.is_none() {
            self.turn = Some(t);
            self.turn_sign = self.arc.signum() as i8;
        }
    }
    fn receive(&mut self, t: usize, flash: Option<Flash>) {
        if let Some(f) = flash {
            if self.first.is_none() {
                self.first = Some(t);
                self.direction = f.port;
                self.first_work = f.work;
            } else {
                self.more = self.more.max(f.work);
            }
            self.payments += 1;
            self.units += (f.work / PRICE).floor() as usize;
            self.paid += f.work;
            let act = stroke(flash);
            if act != 0 {
                self.actions.push((t, act));
            }
        }
    }
    fn first_action(&self) -> i32 {
        index(self.actions.first().map(|x| x.0))
    }
    fn sign(&self) -> i8 {
        self.actions.first().map_or(0, |x| x.1)
    }
    fn again(&self) -> i32 {
        index(self.actions.get(1).map(|x| x.0))
    }
}

pub(super) struct Test {
    pair: Pair,
    arm: [Score; 2],
    pub(super) lost: f64,
    pub(super) supplied: f64,
    pub(super) pending: f64,
    extraction: f64,
    law: Law,
    prior_peak: f64,
    pub(super) error: f64,
    old: Option<[f64; 2]>,
    pub(super) shared: Option<usize>,
    pub(super) mismatch: Option<usize>,
    same_count: usize,
    residual: Option<[Rotor; 2]>,
}

impl Test {
    pub(super) fn new(g: Glass) -> Self {
        Self {
            pair: Pair::cold(g),
            arm: Default::default(),
            lost: 0.,
            supplied: 0.,
            pending: 0.,
            extraction: 0.,
            law: g.material.law,
            prior_peak: 0.,
            error: 0.,
            old: None,
            shared: None,
            mismatch: None,
            same_count: 0,
            residual: None,
        }
    }

    pub(super) fn visit(&mut self, t: usize, f: [Option<Flash>; 4]) -> [Meeting; 2] {
        self.try_visit(t, f).expect("unresolved trial")
    }
    pub(super) fn try_visit(&mut self, t: usize, f: [Option<Flash>; 4]) -> Option<[Meeting; 2]> {
        let result = self.pair.try_step(f)?;
        self.supplied += f.iter().flatten().map(|v| v.work).sum::<f64>();
        self.lost += result.rejected;
        for (k, x) in result.ends.iter().enumerate() {
            self.arm[k].rotate(t, self.law, x.hit);
            self.arm[k].receive(t, x.flash);
            self.lost += x.lost_light;
        }
        self.pending = self.pair.energy();
        self.error = self
            .error
            .max((self.pending + self.lost + self.extraction + self.paid() - self.supplied).abs());
        assert!(self.error < 1e-11);
        let [x, y] = result.ends.map(|r| r.hit);
        if self.old.is_some() {
            if !light(x.rays, y.rays) {
                self.mismatch.get_or_insert(t);
            }
            if x.rays != Light::DARK && light(x.rays, y.rays) {
                self.same_count += 1;
                if self.shared.is_none() {
                    self.residual = Some([x.before, y.before]);
                    self.shared = Some(t);
                }
            }
        } else if x.rays != Light::DARK || y.rays != Light::DARK {
            self.old = Some([x.rays.a, y.rays.a]);
        }
        if self.shared.is_none() {
            self.prior_peak = self
                .prior_peak
                .max(self.law.energy(x.after))
                .max(self.law.energy(y.after));
        }
        Some([x, y])
    }
    pub(super) fn disturb(&mut self, control: &str) -> f64 {
        match control {
            "intact" => {}
            "exchange" => self.pair.exchange(),
            "phase" => self.pair.exchange_phases(),
            "rate" => self.pair.exchange_rates(),
            "clear" => self.extraction += self.pair.clear(),
            _ => panic!("unknown motion control"),
        }
        self.pending = self.pair.energy();
        self.extraction
    }
    pub(super) fn paid(&self) -> f64 {
        self.arm[0].paid + self.arm[1].paid
    }
    fn margin(&self) -> (f64, f64) {
        let [l, r] = &self.arm;
        (l.first_work.min(r.first_work), l.more.max(r.more))
    }
    pub(super) fn signs(&self) -> [i8; 2] {
        self.old
            .unwrap_or([0.; 2])
            .map(|x| if x == 0. { 0 } else { x.signum() as i8 })
    }
    pub(super) fn prepared(&self) -> bool {
        self.old.is_some_and(|[l, r]| l != 0. && l == -r)
            && self
                .residual
                .is_some_and(|[l, r]| l == invert(r) && l != Rotor::default())
            && self.mismatch.is_none()
            && self.prior_peak <= self.law.stiffness
    }
    pub(super) fn first_correct(&self) -> bool {
        self.shared.is_some_and(|t| {
            self.arm
                .iter()
                .zip(self.signs())
                .all(|(q, d)| q.first.is_some_and(|v| v >= t) && q.direction == d)
        })
    }
    pub(super) fn works(&self) -> bool {
        self.shared.is_some_and(|t| {
            self.arm
                .iter()
                .zip(self.signs())
                .all(|(q, d)| q.actions.len() == 1 && q.sign() == d && q.actions[0].0 >= t)
        })
    }
    pub(super) fn summary(&self) -> String {
        let [l, r] = &self.arm;
        let (low, high) = self.margin();
        format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
          index(l.turn),l.turn_sign,l.peak,index(r.turn),r.turn_sign,r.peak,
          self.extraction,self.prior_peak,index(self.shared),index(self.mismatch),self.same_count,u8::from(self.prepared()),
          index(l.first),l.direction,index(r.first),r.direction,l.payments,r.payments,u8::from(self.first_correct()),
          low,high,low-high,l.first_action(),l.sign(),l.again(),l.actions.len(),l.units,r.first_action(),r.sign(),r.again(),r.actions.len(),r.units,u8::from(self.works()),
          self.supplied,self.pending,self.lost,self.paid(),(l.actions.len()+r.actions.len()) as f64*PRICE,self.error,
          self.old.map_or(0.,|v|v[0]))
    }
}
pub(super) const SUMMARY:&str="left_turn,left_turn_dir,left_extent,right_turn,right_turn_dir,right_extent,cleared,early_peak,common,unequal,pulses,prepared,left_first,left_dir,right_first,right_dir,left_n,right_n,correct,weaker,extra,margin,left_action,left_sign,left_next,left_count,left_units,right_action,right_sign,right_next,right_count,right_units,works,input,stored,lost,released,used,error,old_left";

fn subject() -> World {
    stack(mat(1. / 16.), Launch::twist(), WIDTH)
}

pub fn twins(table: &str) {
    match table {
        "draws" | "scale" => scan(table),
        "junction" | "switches" | "repeat" => series(table),
        _ => unreachable!(),
    }
}

fn scan(table: &str) {
    let mut w = subject();
    let trials: Vec<_> = if table == "draws" {
        (0..=128)
            .map(|j| port::material(f64::from(j) / 128.))
            .collect()
    } else {
        (2500..5300)
            .step_by(5)
            .map(|n| Glass {
                scale: 1. / f64::from(n),
                ..port::material(1. / 8.)
            })
            .collect()
    };
    // Independent counterfactual loads on an absorbing port. Generate
    // one common supply on the fly. No light from a load can re-enter.
    let mut variants: Vec<_> = trials.into_iter().map(|g| (g, Test::new(g))).collect();
    for t in 0..END {
        let f = port::advance(&mut w);
        for (_, v) in &mut variants {
            v.visit(t, f.pulses);
        }
    }
    println!("scale,draw,slots,{SUMMARY}");
    for (g, v) in variants {
        println!("{},{},{END},{}", g.scale, g.material.load, v.summary());
    }
}

fn series(table: &str) {
    let mut controls = &["intact"][..];
    match table{
        "junction"=>println!("draw,t,u,v,z,left_in,right_in,left_q,left_p,right_q,right_p,left_e,right_e,left_crest,right_crest,left_paid,right_paid,left_act,right_act,primary,stored,lost,released,error"),
        "switches"=>{
            controls=&["intact","clear","exchange","invert_z","no_u","no_v","no_z","no_early","no_late","no_38","no_44","mirror"];
            println!("draw,control,slots,total,remaining,unused,removed,balance,{SUMMARY}");
        }
        "repeat"=>println!("draw,slots,total,remaining,unused,removed,balance,{SUMMARY}"),
        _=>unreachable!()
    }
    for &case in controls {
        for draw in [1. / 8., DRAW] {
            let mut w = subject();
            let g = port::material(draw);
            let mut load = Test::new(g);
            let total = w.energy();
            let mut unused = 0.;
            let mut removed = 0.;
            let mut balance = 0.0f64;
            let n = if table == "switches" { END } else { 512 };
            for t in 0..n {
                let mut feed = port::advance(&mut w);
                unused += feed.unused;
                for (i, f) in feed.pulses.iter_mut().enumerate() {
                    if case == "mirror" || case == "invert_z" && i == 2 {
                        if let Some(s) = f {
                            s.port *= -1;
                        }
                    }
                    if case == "no_u" && i == 0
                        || case == "no_v" && i == 1
                        || case == "no_z" && i == 2
                        || case == "no_early" && t < 24
                        || case == "no_late" && t >= 24
                        || case == "no_38" && t == 38
                        || case == "no_44" && t == 44
                    {
                        removed += f.take().map_or(0., |q| q.work);
                    }
                }
                let [l, r] = load.visit(t, feed.pulses);
                if t == 23 && matches!(case, "clear" | "exchange") {
                    removed += load.disturb(case);
                }
                let main = w.energy();
                balance = balance.max(
                    (total - main - load.pending - unused - removed - load.paid() - load.lost)
                        .abs(),
                );
                assert!(balance < 2e-10);
                if table == "junction" {
                    let [u, v, z, _] = feed.pulses.map(amplitude);
                    let act = |h: Meeting| {
                        if h.paid * g.scale >= PRICE {
                            h.crest
                        } else {
                            0
                        }
                    };
                    println!("{draw},{t},{u},{v},{z},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{main},{},{},{},{balance}",
                        l.rays.a,r.rays.a,l.after.q,l.after.p,r.after.q,r.after.p,g.material.law.energy(l.after),g.material.law.energy(r.after),
                        l.crest,r.crest,l.paid*g.scale,r.paid*g.scale,act(l),act(r),load.pending,load.lost,load.paid());
                } else if table == "repeat"
                    && [47, 55, 71, 97, 111, 114, 115, 116, 117, 127, 255, 511].contains(&t)
                {
                    println!(
                        "{draw},{},{total},{main},{unused},{removed},{balance},{}",
                        t + 1,
                        load.summary()
                    );
                } else if table == "switches" && t == n - 1 {
                    println!(
                        "{draw},{case},{n},{total},{main},{unused},{removed},{balance},{}",
                        load.summary()
                    );
                }
            }
        }
    }
}
