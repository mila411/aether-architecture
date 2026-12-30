//! The two comparisons live in one medium. Three C returns are
//! permanently wired to the next B. There is no timer or collector.
use crate::{
    bench::{rate, History, MARK},
    circuit::{fresh, grid, Circuit, Flow, Lock, Log, Road},
    State,
};
use aether_harp::Result;
pub const MODES: [&str; 6] = ["mixed", "equal", "dark", "opposite", "reverse", "free"];
#[derive(Debug, Clone, Copy)]
pub struct Launch {
    pub bare: f64,
    pub late: f64,
}
impl Launch {
    pub fn prepare() -> Result<Self> {
        Ok(Self {
            bare: fresh(History::Bare)?.0.speed,
            late: fresh(History::Late)?.0.speed,
        })
    }
}
#[derive(Debug, Clone, Default)]
pub struct Difference {
    /// First unequal samples. Each index is a laboratory date.
    /// Feed entering B, incident on C, hand strain, gap, reader,
    /// gap rate, reader rate, detector dry reaction and outgoing C.
    pub first: [usize; 9],
    pub count: [usize; 9],
    pub peak: [f64; 9],
    pub last_contact: [usize; 2],
    pub last_motion: [usize; 2],
    /// Worst remaining travel and dry force from the first possible
    /// unequal C input, including that update, through the end.
    pub space: f64,
    pub margin: f64,
    pub after: usize,
}
#[derive(Debug, Clone)]
pub struct Report {
    pub logs: [Log; 3],
    pub test: Option<[Lock; 3]>,
    pub difference: Difference,
    pub until: usize,
}
impl Report {
    pub fn fixed(&self) -> bool {
        self.test.is_some_and(|s| s.iter().all(|a| a.slack > 0.))
    }
    pub fn equal_displays(&self) -> bool {
        self.difference.count[3..7] == [0; 4]
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub near: [State; 3],
    pub dry: [f64; 2],
    pub flows: [Flow; 3],
}
pub fn run(
    launch: Launch,
    row: usize,
    q: usize,
    mode: &str,
    duration: usize,
    mut see: impl FnMut(usize, &Sample),
) -> Result<Report> {
    let rate = rate(q)?;
    let Launch { bare: v, late: u } = launch;
    let speeds = match mode {
        "mixed" | "free" => [v, v, u],
        "equal" => [v; 3],
        "dark" => [v, v, 0.],
        "opposite" => [v, v, -v],
        "reverse" => [-v, -v, -u],
        _ => return Err("unknown ring preparation"),
    };
    if !(32..=512).contains(&duration) {
        return Err("ring horizon");
    }
    let mut m = grid(row)?;
    if mode == "free" {
        m = m.free()
    }
    let g = m.reader(Road::Level.tap(), 0.);
    let make = |v| Circuit::new(Road::Level, g, q, v, false);
    let mut w = [make(speeds[0])?, make(speeds[1])?, make(speeds[2])?];
    let mut logs = w.each_ref().map(Log::begin);
    let mut d = Difference {
        space: f64::INFINITY,
        margin: f64::INFINITY,
        after: w[0].approach() + 3 * w[0].flight() + 1,
        ..Difference::default()
    };
    let until = rate * duration;
    for i in 1..=until {
        let prev = w.each_ref().map(Circuit::receiver);
        let r = Circuit::cycle(&mut w)?;
        for k in 0..3 {
            logs[k].tick(i, &w[k], &r[k])
        }
        let near = w.each_ref().map(Circuit::receiver);
        let dry = std::array::from_fn(|k| {
            let a = near[k];
            let old = prev[k];
            let f = (r[k].c.touch - m.mass * (a.v[2] - old.v[2])) * rate as f64
                - 0.5 * m.spring * (old.y[2] + a.y[2]);
            if r[k].c.touch != 0. {
                d.last_contact[k] = i
            }
            if a.v[2] != a.v[3] {
                d.last_motion[k] = i
            }
            if i >= d.after {
                d.space = d.space.min(g.play - g.reach(a.y).abs());
                d.margin = d.margin.min(g.friction - f.abs())
            }
            f
        });
        if i < d.after && (r[0].incident != r[1].incident || near[0] != near[1]) {
            return Err("shortened flight");
        }
        let read = |k: usize| {
            let z = near[k];
            [
                r[k].answer,
                r[k].incident,
                z.y[0],
                z.gap(),
                z.y[2],
                z.v[0] - z.v[1],
                z.v[2] - z.v[3],
                dry[k],
                r[k].c.sent[1],
            ]
        };
        for (k, (a, b)) in read(0).into_iter().zip(read(1)).enumerate() {
            if a.to_bits() != b.to_bits() {
                if d.first[k] == 0 {
                    d.first[k] = i
                }
                d.count[k] += 1;
                d.peak[k] = d.peak[k].max((a - b).abs())
            }
        }
        see(
            i,
            &Sample {
                near,
                dry,
                flows: r,
            },
        )
    }
    for (l, s) in logs.iter_mut().zip(&w) {
        l.finish(s)?
    }
    if logs.iter().map(|l| l.cost[3]).sum::<f64>().abs() > 1e-10 * MARK * MARK
        || logs.iter().map(|l| l.cost[4]).sum::<f64>().abs() > 1e-10 * MARK
    {
        return Err("exports do not cancel");
    }
    Ok(Report {
        logs,
        test: Circuit::cycle_bound(&w),
        difference: d,
        until,
    })
}
