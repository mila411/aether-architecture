//! A design experiment with a prescribed intermediate motion. The
//! recipient and the old bend must both be found after the evolution.
use crate::{
    lab::{advance, date, distance, Balance, First, Screen, READ},
    probe::gap,
    Line, Motion,
};
pub const WINDOW: usize = 24 * READ;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub id: usize,
    pub n: usize,
    pub speed: f64,
    pub dose: f64,
    pub fraction: f64,
}
pub fn grid() -> Vec<Setting> {
    let mut out = Vec::new();
    for n in [12, 16] {
        for a in [2, 3, 4, 5, 6, 8, 10, 12, 14, 16] {
            for e in [4, 6, 8, 10, 12, 16, 20, 24, 28, 32, 40, 48, 56, 64] {
                for p in [2, 4, 6, 8, 10, 12, 14, 15] {
                    out.push(Setting {
                        id: out.len(),
                        n,
                        speed: a as f64 / 16.,
                        dose: f64::from(e),
                        fraction: p as f64 / 16.,
                    });
                }
            }
        }
    }
    out
}
#[derive(Debug, Clone, Copy)]
pub enum Launch {
    Both,
    Axial,
    Light,
    None,
    Reverse,
}
impl Launch {
    pub fn name(self) -> &'static str {
        match self {
            Self::Both => "both",
            Self::Axial => "axial",
            Self::Light => "light",
            Self::None => "none",
            Self::Reverse => "reverse",
        }
    }
}
/// Only the projection onto the two-point transverse mode carries a
/// sign difference between the two intermediate conditions.
pub fn middle<const L: usize>(cfg: Setting, seed: u64, temp: f64, kind: Launch) -> [Line<L>; 2] {
    assert_eq!(L, cfg.n);
    let mut start = if temp == 0. {
        Line::straight()
    } else {
        Line::thermal(seed, temp)
    };
    let frac = match kind {
        Launch::Both | Launch::Reverse => cfg.fraction,
        Launch::Axial => 1.,
        Launch::Light => 0.,
        Launch::None => return [start; 2],
    };
    let x = cfg.dose * frac;
    let y = cfg.dose - x;
    let h = start.energy();
    if x > 0. {
        let p = &mut start.0;
        let a = ((p[0].a + p[1].a) - (p[L - 1].a + p[2].a)) * 0.5;
        let t = 0.5 * ((2. * x + a * a).sqrt() - a);
        p[0].a += t;
        p[1].a += t;
        p[L - 1].a -= t;
        p[2].a -= t;
    }
    let mut out = [start; 2];
    for (w, sign) in out.iter_mut().zip([1, -1]) {
        if y > 0. {
            w.pulse(crate::prepare::Axis::Across, 0, sign, y);
        }
        if matches!(kind, Launch::Reverse) {
            w.reverse();
        }
        assert!((w.energy() - h - cfg.dose).abs() < 1e-10);
    }
    out
}
/// Internal energy on a moving three-point region. Only its two
/// outer bonds can change this sum in continuous time.
pub fn stock<const L: usize>(w: &Line<L>, i: usize) -> f64 {
    w.0[(i + L - 1) % L].energy() + w.0[i].energy() + w.0[(i + 1) % L].kinetic()
}
pub fn remote<const L: usize>(j: usize) -> bool {
    (4..=L - 3).contains(&j)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Arm {
    pub anywhere: [Option<First>; 2],
    pub first: [Option<First>; 2],
    pub site: Option<usize>,
    pub date: Option<usize>,
    pub sides: [i8; 2],
    pub gain: [f64; 2],
    pub floor: f64,
    pub reserve: f64,
    pub developed: [bool; 2],
    pub absent: [bool; 2],
    pub err: f64,
}
impl Arm {
    pub fn both_first(&self) -> bool {
        self.first
            .iter()
            .zip(self.anywhere)
            .all(|(p, q)| matches!((p,q),(Some(a),Some(b)) if b.ties==1&&b.i==a.i&&b.t==a.t))
    }
}
pub fn arm<const L: usize>(
    m: Motion,
    rate: usize,
    initial: [Line<L>; 2],
    before: bool,
    check: Option<usize>,
) -> Arm {
    let mut s = initial;
    if before {
        for w in &mut s {
            w.reverse()
        }
    }
    let mut out = Arm {
        floor: f64::INFINITY,
        ..Arm::default()
    };
    let mut board = [Screen::<L>::default(); 2];
    let mut bal = s.map(|v| Balance::new(&v));
    let sub = rate / READ;
    assert!(rate.is_multiple_of(READ));
    let mut compared = false;
    for t in 0..=WINDOW {
        for j in 0..2 {
            let w = &mut s[j];
            if t > 0 {
                if t <= READ / 4 {
                    out.floor = out.floor.min(gap(&m, w, sub));
                } else {
                    advance(&m, w, sub)
                }
            }
            bal[j].check(w, 0.);
            let a = &mut board[j];
            a.read(t, w);
            if out.anywhere[j].is_none() {
                out.anywhere[j] = a.arrival(t, READ);
            }
            if out.first[j].is_none() {
                let mut c = *a;
                for (i, v) in c.spot.iter_mut().enumerate() {
                    if !remote::<L>(i) {
                        v.fresh = false;
                    }
                }
                out.first[j] = c.arrival(t, READ);
            }
            if let Some(i) = out.site {
                out.developed[j] |= !a.spot[i].two;
            }
        }
        if !compared {
            if let [Some(p), Some(q)] = out.first {
                compared = true;
                if p.ties != 1 || q.ties != 1 || p.i != q.i {
                    continue;
                }
                let i = p.i;
                let x = board[0].spot[i];
                let y = board[1].spot[i];
                if x.side != p.side
                    || y.side != q.side
                    || x.since != p.t - READ
                    || y.since != q.t - READ
                {
                    continue;
                }
                out.site = Some(i);
                out.date = Some(t);
                out.sides = [x.side, y.side];
                out.reserve = x.reserve.min(y.reserve);
                for j in 0..2 {
                    out.gain[j] = stock(&s[j], i) - stock(&initial[j], i);
                    out.absent[j] = check.is_some_and(|k| !board[j].spot[k].two);
                }
            }
        }
    }
    out.err = bal[0].worst.max(bal[1].worst);
    out
}
#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub past: Arm,
    pub future: Arm,
    pub why: &'static str,
    pub direct: bool,
    pub paid: bool,
    pub first: bool,
    pub reserve: f64,
}
impl Trial {
    pub fn calculate<const L: usize>(cfg: Setting, w: [Line<L>; 2], rate: usize) -> Self {
        let m = Motion::new(cfg.speed, rate).unwrap();
        let past = arm(m, rate, w, true, None);
        let future = arm(m, rate, w, false, past.site);
        let mut r = Trial {
            past,
            future,
            why: "gap",
            direct: false,
            paid: false,
            first: false,
            reserve: 0.,
        };
        if past.floor.min(future.floor) <= 0. {
            return r;
        }
        r.why = "old";
        let Some(i) = past.site else { return r };
        if past.sides[0] == past.sides[1] || !past.developed.iter().all(|&v| v) {
            return r;
        }
        r.why = "new";
        let Some(j) = future.site else { return r };
        if future.sides[0] == future.sides[1] {
            return r;
        }
        r.why = "overlap";
        if distance::<L>(i, j) < 3 || !future.absent.iter().all(|&v| v) {
            return r;
        }
        r.direct = past.sides == future.sides;
        r.why = if r.direct { "direct" } else { "inverted" };
        r.paid = future.gain.iter().all(|&v| v >= 0.5);
        r.first = past.both_first() && future.both_first();
        r.reserve = past.reserve.min(future.reserve);
        r
    }
}
pub fn trial(cfg: Setting, seed: u64, temp: f64, kind: Launch, rate: usize) -> Trial {
    match cfg.n {
        12 => Trial::calculate(cfg, middle::<12>(cfg, seed, temp, kind), rate),
        16 => Trial::calculate(cfg, middle::<16>(cfg, seed, temp, kind), rate),
        _ => panic!("unknown chamber"),
    }
}
pub const KEYS:&str="id,n,speed,dose,fraction,seed,temp,launch,bound,p1,p2,f1,f2,old,back,pa,pb,new,next,fa,fb,result,first,paid,reserve,gain_a,gain_b,error";
pub fn row(cfg: Setting, seed: u64, temp: f64, kind: Launch, v: Trial) -> String {
    let (p, f) = (v.past, v.future);
    let place = |k: Option<First>| k.map_or(-1, |q| if q.ties > 1 { -2 } else { q.i as i64 });
    format!("{},{},{},{},{},{seed},{temp},{},{:.12},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.6e}\n",
 cfg.id,cfg.n,cfg.speed,cfg.dose,cfg.fraction,kind.name(),p.floor.min(f.floor),
 place(p.first[0]),place(p.first[1]),place(f.first[0]),place(f.first[1]),
 date(p.site),date(p.date),p.sides[0],p.sides[1],date(f.site),date(f.date),f.sides[0],f.sides[1],v.why,v.first,v.paid,v.reserve,f.gain[0],f.gain[1],p.err.max(f.err))
}

/// Row selected solely from the screen and training block.
pub fn selected() -> Setting {
    Setting {
        id: 1103,
        n: 12,
        speed: 1.,
        dose: 48.,
        fraction: 15. / 16.,
    }
}
