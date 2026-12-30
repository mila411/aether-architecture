//! External measurements. These objects never go into a Chamber.
use crate::{balance, band, Chamber, Fibre, Head, Mark, Result, Setup, Update, A, B, C};
pub const LAWS: [&str; 5] = ["ideal", "cold", "warm", "swell", "flex"];
pub const DESIGNS: [&str; 4] = ["near", "skew", "edge", "far"];
pub fn fibre(name: &str) -> Result<Fibre> {
    match name {
        "ideal" => Ok(Fibre::ideal()),
        "cold" => Ok(Fibre::fixed_rate()),
        "warm" => Ok(Fibre::default()),
        "swell" => Ok(Fibre {
            swell: 0.375,
            ..Fibre::default()
        }),
        "flex" => Ok(Fibre {
            swell: 0.25,
            compliance: 0.125,
            ..Fibre::default()
        }),
        "shrink" => Ok(Fibre {
            swell: -0.375,
            ..Fibre::default()
        }),
        "lag" => Ok(Fibre {
            swell: 0.25,
            compliance: 0.125,
            lag: 0.25,
            ..Fibre::default()
        }),
        _ => Err("unknown road"),
    }
}

pub fn pair(a: i8, c: i8, prior: i8, kick: f64, design: &str) -> Result<Setup> {
    if design == "edge" {
        let mut s = balance::prepare(a, c, prior, kick, "near")?;
        s.lengths = [320; 2];
        Ok(s)
    } else {
        balance::prepare(a, c, prior, kick, design)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Audit {
    pub start: f64,
    pub initial: f64,
    pub work: [f64; 3],
    pub flow: [f64; 2],
    pub geometry: [f64; 2],
    pub lost: f64,
    lines: f64,
    path: f64,
    start_path: f64,
    heat: f64,
}
impl Audit {
    pub fn new(w: &Chamber) -> Self {
        let t = w.total();
        Self {
            start: t.energy(),
            initial: t.charge,
            lost: 0.,
            work: [0.; 3],
            flow: [0.; 2],
            geometry: [0.; 2],
            path: t.path_heat.iter().sum(),
            start_path: t.path_heat.iter().sum(),
            lines: t.travelling.iter().sum(),
            heat: t.contact_heat,
        }
    }
    pub fn see(&mut self, step: &Update) {
        for (k, p) in step.ports.paid.iter().enumerate() {
            self.work[k] += p.work;
            self.lost += p.loss;
            self.heat += p.drag_heat + p.flow_heat + p.dry_heat;
        }
        for (k, p) in step.roads.iter().enumerate() {
            self.flow[k] += p.flow;
            self.geometry[k] += p.geometry;
            self.path += p.heat;
        }
    }
    /// Closed balance, signed drift, power at the ports and both kinds of heat.
    pub fn check(&self, w: &Chamber) -> Result<[f64; 5]> {
        let t = w.total();
        let changes = self.flow[1] - self.flow[0] + self.geometry[0] - self.geometry[1];
        let e = [
            t.energy() + self.lost - self.start,
            t.charge - self.initial - changes,
            t.travelling.iter().sum::<f64>() - self.lines
                + self.work.iter().sum::<f64>()
                + self.path
                - self.start_path,
            t.contact_heat - self.heat,
            t.path_heat.iter().sum::<f64>() - self.path,
        ];
        if !e.iter().all(|a| a.abs() <= 2e-9 * (1. + self.start)) {
            return Err("chamber audit failed");
        }
        Ok(e)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Score {
    pub audit: Audit,
    pub hand: [Mark; 3],
    pub offset: [Mark; 3],
    pub quiet: Option<usize>,
    /// First simultaneous hand and offset with both ends blank since their last marks.
    pub alone: Option<usize>,
    pub alone_sign: i8,
    pub alone_count: usize,
    pub load: [f64; 3],
    pub first_slide: [Option<usize>; 3],
    pub max_change: [f64; 2],
    pub first_bound: Option<usize>,
    pub max_error: f64,
}
fn blank(x: Head) -> bool {
    band(x.y) == 0 && band(x.offset()) == 0
}
impl Score {
    pub fn new(w: &Chamber) -> Self {
        let mut s = Self {
            audit: Audit::new(w),
            hand: [Mark::default(); 3],
            offset: [Mark::default(); 3],
            quiet: None,
            alone: None,
            alone_sign: 0,
            alone_count: 0,
            load: [0.; 3],
            first_slide: [None; 3],
            max_change: [0.; 2],
            first_bound: None,
            max_error: 0.,
        };
        s.marks(0, w.heads());
        s
    }
    fn marks(&mut self, n: usize, heads: [Head; 3]) {
        for (i, x) in heads.iter().enumerate() {
            self.hand[i].see(n, x.y);
            self.offset[i].see(n, x.offset());
        }
        if blank(heads[A]) && blank(heads[C]) {
            self.quiet.get_or_insert(n);
            let sign = self.hand[B].now;
            if sign != 0 && sign == self.offset[B].now {
                if self.alone.is_none() {
                    self.alone = Some(n);
                    self.alone_sign = sign;
                }
                self.alone_count += 1;
            }
        } else {
            self.quiet = None;
            self.alone = None;
            self.alone_sign = 0;
            self.alone_count = 0;
        }
    }
    pub fn observe(&mut self, n: usize, w: &Chamber, u: &Update) {
        self.audit.see(u);
        for (i, p) in u.ports.paid.iter().enumerate() {
            self.load[i] = self.load[i].max(p.force.abs() / p.limit);
            if p.slide != 0. {
                self.first_slide[i].get_or_insert(n);
            }
        }
        for (i, p) in u.roads.iter().enumerate() {
            self.max_change[i] = self.max_change[i].max(p.extension.abs())
        }
        self.marks(n, w.heads())
    }
    pub fn checkpoint(&mut self, n: usize, w: &Chamber) -> Result<()> {
        for e in self.audit.check(w)? {
            self.max_error = self.max_error.max(e.abs())
        }
        if self.first_bound.is_none() && w.radius().iter().all(|r| *r < 1.) {
            self.first_bound = Some(n)
        }
        Ok(())
    }
}
