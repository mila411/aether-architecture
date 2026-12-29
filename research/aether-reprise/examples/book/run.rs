//! Out-of-band ledger. Every recorded sign is derived from velocities.
//! Acoustic/optical inputs are frozen at the old material tap.
use super::input::{Road, HIST};
use aether_harp::{Reading, Sum};
use aether_reprise::{Apparatus, Event, Material, Port};
use std::fmt::Write;
pub const DELTA: f64 = 0.00001;

#[derive(Clone, Copy)]
pub struct Trial {
    pub title: &'static str,
    pub m: Material,
    pub port: Port,
    pub sub: usize,
    pub end: bool,
}
impl Trial {
    pub fn new(title: &'static str) -> Self {
        let mut m = Material::default();
        let mut port = Port::Coupled;
        match title {
            "recall" | "test" => (),
            "linear" => m.cubic = 0.,
            "stiff" => m.cubic = 4000.,
            "hold" => m.friction = 0.02,
            "mixed" => m.friction = 0.0003,
            "heavy" => m.mass = 2.,
            "light" => m.mass = 0.5,
            "soft" => m.restitution = 0.5,
            "absorber" => port = Port::Absorber,
            "open" => port = Port::Open,
            _ => panic!("unknown device"),
        }
        Self {
            title,
            m,
            port,
            sub: 1,
            end: false,
        }
    }
    pub fn id(self, t: &Road) -> String {
        format!(
            "{},{},{},{}",
            t.key(),
            self.title,
            self.sub,
            if self.end { "end" } else { "start" }
        )
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Window {
    pub start: usize,
    pub last: usize,
}
impl Window {
    pub fn add(&mut self, k: usize) {
        if self.start == 0 {
            self.start = k;
            self.last = k;
        } else if k == self.last + 1 {
            self.last = k;
        }
    }
    pub fn common(batch: &[Line], f: impl Fn(&Line) -> Window) -> Self {
        let start = batch.iter().map(|r| f(r).start).max().unwrap();
        let last = batch.iter().map(|r| f(r).last).min().unwrap();
        if last < start {
            Self::default()
        } else {
            Self { start, last }
        }
    }
}

#[derive(Default)]
pub struct Line {
    pub hit: usize,
    pub t_hit: f64,
    pub speed: f64,
    pub paid: f64,
    pub seat: f64,
    pub first_pass: f64,
    pub back: f64,
    pub returned: f64,
    pub missed: usize,
    pub signs: String,
    pub quiet: Window,
    pub visible: Window,
    pub held: usize,
    pub y: f64,
    pub u: f64,
    pub strain: f64,
    pub err: f64,
    pub impulse: f64,
    pub heat: [Sum; 4],
    pub stored: f64,
}
pub fn sign(x: f64) -> i8 {
    if x > 0. {
        1
    } else if x < 0. {
        -1
    } else {
        0
    }
}
impl Line {
    fn at(&mut self, e: Event, k: usize, time: f64) -> (&'static str, f64, f64) {
        match e {
            Event::Strike { speed, received } => {
                assert_eq!(self.hit, 0, "second incoming drive");
                self.hit = k;
                self.t_hit = time;
                self.speed = speed;
                self.paid = received;
                ("strike", speed, received)
            }
            Event::Seat => {
                if self.seat == 0. {
                    self.seat = time
                }
                ("seat", 0., 0.)
            }
            Event::Return { speed, delivered } => {
                assert!(delivered > 0.);
                if self.first_pass == 0. {
                    self.first_pass = time
                }
                if self.back == 0. {
                    self.back = time;
                    self.returned = delivered
                }
                self.signs.push(if speed > 0. { 'P' } else { 'N' });
                ("return", speed, delivered)
            }
            Event::Miss { speed } => {
                if self.first_pass == 0. {
                    self.first_pass = time
                }
                self.missed += 1;
                ("miss", speed, 0.)
            }
        }
    }
    pub fn letters(&self) -> &str {
        if self.signs.is_empty() {
            "-"
        } else {
            &self.signs
        }
    }
    pub fn heat(&self) -> f64 {
        self.heat.iter().map(|s| s.get()).sum()
    }
}
pub const RUNS:&str="case,n,device,steps,edge,past,hit,at,speed,received,seat,first_pass,back,work_back,signs,misses,quiet,until,read,last,held,y,u,strain,stored,drag,impact,seat_heat,rub,error,impulse\n";
pub const LOG: &str = "case,n,device,steps,edge,past,k,at,event,speed,work\n";
pub const TRACE: &str =
    "device,past,k,light,guide,R,T,x,v,x_R,v_R,x_T,v_T,y,u,strain,held,heat,axial\n";
pub const SCORES:&str="case,n,device,steps,edge,end_burst,next,paid,oriented,pair_quiet,pair_until,pair_read,pair_last,quiet,until,read,last,first,matched,pair,four,held,marks,returns,misses\n";

#[derive(Default)]
pub struct Tables {
    pub runs: String,
    pub log: String,
    pub trace: String,
    pub scores: String,
}
impl Tables {
    pub fn new() -> Self {
        Self {
            runs: RUNS.into(),
            log: LOG.into(),
            trace: TRACE.into(),
            scores: SCORES.into(),
        }
    }
    pub fn add(&mut self, t: &Road, d: Trial) {
        let id = d.id(t);
        let group = std::array::from_fn::<_, 4, _>(|i| run(t, d, i, Some(self)));
        let r = &group;
        let score = Score::of(r);
        let pair = Score::of(&r[1..3]);
        let held = r.iter().filter(|l| l.held > 0).count();
        let marks = r
            .iter()
            .enumerate()
            .filter(|(i, l)| l.held > 0 && l.y * expected(*i) <= -DELTA)
            .count();
        writeln!(
            self.scores,
            "{id},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{held},{marks},{},{}",
            t.last,
            t.next,
            r.iter().filter(|a| a.paid > 0.).count(),
            r.iter()
                .enumerate()
                .filter(|(i, a)| a.speed * expected(*i) < 0.)
                .count(),
            pair.q.start,
            pair.q.last,
            pair.v.start,
            pair.v.last,
            score.q.start,
            score.q.last,
            score.v.start,
            score.v.last,
            score.first as u8,
            score.matched as u8,
            pair.valid as u8,
            score.valid as u8,
            r.iter().map(|a| a.signs.len()).sum::<usize>(),
            r.iter().map(|a| a.missed).sum::<usize>()
        )
        .unwrap()
    }
}
fn expected(i: usize) -> f64 {
    if i < 2 {
        1.
    } else {
        -1.
    }
}
pub struct Score {
    pub q: Window,
    pub v: Window,
    pub first: bool,
    pub matched: bool,
    pub valid: bool,
}
impl Score {
    pub fn of(r: &[Line]) -> Self {
        let q = Window::common(r, |l| l.quiet);
        let v = Window::common(r, |l| l.visible);
        let first = r.iter().enumerate().all(|(j, l)| {
            l.paid > 0.
                && if j < r.len() / 2 {
                    l.speed < 0.
                } else {
                    l.speed > 0.
                }
        });
        let matched = r.iter().all(|l| {
            l.back > 0.
                && l.back == l.first_pass
                && matches!(
                    (sign(l.speed), l.signs.as_bytes().first()),
                    (-1, Some(b'P')) | (1, Some(b'N'))
                )
        });
        let valid = first && matched && q.start > 0 && v.start > q.last;
        Self {
            q,
            v,
            first,
            matched,
            valid,
        }
    }
}

pub fn run(t: &Road, d: Trial, i: usize, mut data: Option<&mut Tables>) -> Line {
    let mut a = Apparatus::new(t.start, d.m, d.port).unwrap();
    let mut l = Line::default();
    let mut input = Reading {
        received: vec![0.],
        ..Reading::default()
    };
    let mut received = Sum::default();
    let h = 1. / (t.n * d.sub) as f64;
    let start = a.energy();
    let record = t.base() && d.sub == 1 && !d.end;
    let key = format!("{},{}", d.id(t), HIST[i]);
    for (k, p) in t.planes.iter().enumerate().skip(1) {
        input.received[0] = p[i];
        received.add(p[i]);
        a.absorb(&input, t.n).unwrap();
        for j in 0..d.sub {
            let loss = a
                .advance(h, d.end, |dt, event| {
                    let at = (k - 1) as f64 + j as f64 / d.sub as f64 + dt * t.n as f64;
                    let (kind, speed, work) = l.at(event, k, at);
                    if let Some(b) = data.as_deref_mut() {
                        writeln!(b.log, "{key},{k},{at:.16e},{kind},{speed:.16e},{work:.16e}")
                            .unwrap()
                    }
                })
                .unwrap();
            for (acc, q) in l
                .heat
                .iter_mut()
                .zip([loss.drag, loss.impact, loss.seat, loss.rub])
            {
                assert!(q >= 0.);
                acc.add(q)
            }
            l.impulse = l.impulse.max(loss.impulse_error);
            let err = (a.energy() + l.heat() - start - received.get()).abs();
            assert!(err < 1e-11, "{key} at {k}");
            l.err = l.err.max(err);
        }
        if l.paid > 0. && k > t.last && k < t.next {
            assert_eq!(p[i], 0.);
            if l.first_pass == 0. && a.quiet() {
                l.quiet.add(k)
            }
            if l.signs.len() == 1 && a.pointer().x * expected(i) >= DELTA {
                l.visible.add(k)
            }
        }
        if a.held() && l.held == 0 {
            l.held = k
        }
        if record
            && match d.title {
                "recall" => (1440..=2032).contains(&k) || k == 2284,
                "hold" => (1640..=1960).contains(&k) || k == 3072,
                "stiff" | "heavy" | "linear" | "light" => {
                    i == 1 && ((k >= 1790 && k % 4 == 0) || (1950..=1962).contains(&k))
                }
                _ => false,
            }
        {
            if let Some(b) = data.as_deref_mut() {
                let [r, z, x, v, f, g, c, e] = a.local();
                let y = a.recipient();
                writeln!(b.trace,"{},{},{k},{:.16e},{},{r:.16e},{z:.16e},{x:.16e},{v:.16e},{f:.16e},{g:.16e},{c:.16e},{e:.16e},{:.16e},{:.16e},{:.16e},{},{:.16e},{:.16e}",
                    d.title,HIST[i],p[i],a.guide(),y.x,y.v,d.m.strain(y.x),a.held() as u8,l.heat(),a.axial()).unwrap()
            }
        }
    }
    let m = a.recipient();
    l.y = m.x;
    l.u = m.v;
    l.strain = d.m.strain(m.x);
    l.stored = a.energy();
    if l.held > 0 {
        assert!(a.held() && l.strain > 0.);
        let mut dark = a;
        for _ in 0..2 * t.n {
            dark.advance(1. / t.n as f64, false, |_, _| {}).unwrap();
            assert!(dark.held() && dark.recipient() == m);
        }
    }
    if let Some(b) = data {
        assert_eq!(l.hit, t.hit[i]);
        assert_eq!(sign(l.speed), t.side[i]);
        writeln!(b.runs,"{key},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{},{},{},{},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
            l.hit,l.t_hit,l.speed,l.paid,l.seat,l.first_pass,l.back,l.returned,l.letters(),l.missed,l.quiet.start,l.quiet.last,l.visible.start,l.visible.last,l.held,l.y,l.u,l.strain,l.stored,l.heat[0].get(),l.heat[1].get(),l.heat[2].get(),l.heat[3].get(),l.err,l.impulse).unwrap()
    }
    l
}
