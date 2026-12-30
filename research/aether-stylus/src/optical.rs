//! A single optical preparation, followed by passive motion. The
//! paired alternative crosses two response lines for their entire life.
use crate::{
    bench::{rate, Watch},
    circuit::{grid, Circuit, Flow, Lock, Log, Road},
    State,
};
use aether_harp::Result;
pub const MODES: [&str; 8] = [
    "normal", "free", "locked", "cut", "apart", "cross", "reverse", "still",
];
#[derive(Debug, Clone, Copy)]
pub struct Trial {
    pub road: Road,
    pub row: usize,
    pub q: usize,
    pub speed: f64,
    pub duration: usize,
}
#[derive(Debug, Clone)]
pub struct Record {
    pub ledger: Log,
    pub other: Option<Log>,
    pub bound: Option<Lock>,
    pub before: Watch,
    pub first_answer: usize,
    pub first_gap: usize,
    pub different_emission: usize,
    pub until: usize,
    pub last_slide: usize,
    pub gap_speed: f64,
}
impl Trial {
    pub fn run(self, mode: &str, mut see: impl FnMut(usize, State, &Flow)) -> Result<Record> {
        let Self {
            road,
            row,
            q,
            speed,
            duration,
        } = self;
        if !MODES.contains(&mode) || !(32..=512).contains(&duration) {
            return Err("unknown connection or duration");
        }
        let step = rate(q)?;
        let v = match mode {
            "still" => 0.,
            "reverse" => -speed,
            _ => speed,
        };
        let mut m = grid(row)?;
        if matches!(mode, "free" | "locked") {
            m = m.free()
        }
        if mode == "locked" {
            m.drag = 1000.
        }
        let make = |g: crate::bench::Material| {
            Circuit::new(road, g.reader(road.tap(), 0.), q, v, mode == "apart")
        };
        let mut pair = [make(m)?, make(m.free())?];
        let mut logs = pair.each_ref().map(Log::begin);
        if pair
            .iter()
            .any(|w| w.instrument().energy(&w.receiver()) != 0.)
        {
            return Err("loaded receiver");
        }
        let mut before = logs[0].c;
        let mut first_answer = 0;
        let mut first_gap = 0;
        let mut different_emission = 0;
        let mut gap_speed = 0_f64;
        let mut last_slide = 0;
        let third = pair[0].approach() + 3 * pair[0].flight();
        let cross = mode == "cross";
        for i in 1..=step * duration {
            let r = if cross {
                let [a, b] = Circuit::cross(&mut pair)?;
                logs[1].tick(i, &pair[1], &b);
                if different_emission == 0 && a.c.sent[1] != b.c.sent[1] {
                    different_emission = i
                }
                a
            } else {
                let gain = if mode == "cut" && i <= 16 * step {
                    0.
                } else {
                    1.
                };
                pair[0].with_return(gain)?
            };
            let w = &pair[0];
            let s = w.receiver();
            if !s.stuck() {
                last_slide = i
            }
            if mode == "locked" && s.y[2] != 0. {
                return Err("fused control slipped");
            }
            if r.answer != 0. && first_answer == 0 {
                first_answer = i
            }
            if s.gap() != 0. && first_gap == 0 {
                first_gap = i
            }
            if road == Road::Level && s.gap() != 0. {
                return Err("symmetry broken");
            }
            gap_speed = gap_speed.max((s.v[0] - s.v[1]).abs());
            logs[0].tick(i, w, &r);
            see(i, s, &r);
            if i == third {
                before = logs[0].c
            }
        }
        logs[0].finish(&pair[0])?;
        if cross {
            logs[1].finish(&pair[1])?;
            if logs[0].cost[3] != -logs[1].cost[3] || logs[0].cost[4] != -logs[1].cost[4] {
                return Err("pair exchange");
            }
        }
        let bound = if cross || mode == "apart" {
            None
        } else {
            pair[0].bound()
        };
        let [ledger, other] = logs;
        Ok(Record {
            ledger,
            other: cross.then_some(other),
            bound,
            before,
            first_answer,
            first_gap,
            different_emission,
            until: step * duration,
            last_slide,
            gap_speed,
        })
    }
}

pub const SELECTED: [(Road, usize); 6] = [
    (Road::Level, 1478),
    (Road::Round, 57),
    (Road::Level, 78),
    (Road::Level, 3327),
    (Road::Level, 2829),
    (Road::Round, 99),
];
