#![forbid(unsafe_code)]
//! Exploratory selection. Keep each upstream setting and the best
//! margin in its downstream grid even when nothing works. The short
//! screen ends before any response from C can reach B.
use aether_trestle::{
    bench::{fresh, Filter, History, Trial, Window, MARK},
    bound::screen as compare,
    materials::initial,
    Contact, Mount, Site,
};
use std::{env, fmt::Write, fs, path::Path};

#[derive(Clone, Copy)]
struct Source {
    mass: f64,
    z: f64,
    stiffness: f64,
    link: f64,
    lift: usize,
    direct: f64,
}
impl Source {
    fn build(self, v: f64) -> Trial {
        let mut d = initial();
        d.mounts[1].foot = self.mass;
        d.mounts[1].pair.spring[0] = self.stiffness;
        d.mounts[1].pair.link = self.link;
        d.half.z = self.z;
        if self.direct == 0. {
            d.direct = None
        } else {
            d.direct.as_mut().unwrap().z = self.direct
        }
        let mut t = Trial::closed(d, 4, v);
        if self.lift != 0 {
            t.lift = d.approach(t.rate()) + self.lift * 4
        }
        t
    }
}
#[derive(Clone, Copy, Default)]
struct Fit {
    raw: f64,
    only: f64,
    omit: f64,
    coast: f64,
    ratio: f64,
}
impl Fit {
    fn margin(self) -> f64 {
        (-self.raw - 1.)
            .min(-self.only - 1.)
            .min(1. - self.omit)
            .min(1. - self.coast)
            .min(1. - self.ratio)
    }
}
struct Screen {
    wave: Vec<f64>,
    coast: Vec<f64>,
    win: Window,
    peak_k: f64,
    at: usize,
}
fn gather(t: Trial) -> Screen {
    let mut w = t.world().unwrap();
    let at = t.layout.approach(t.rate());
    let mut wave = Vec::new();
    let mut win = Window::default();
    let mut high = 0.;
    let mut s = 0.;
    for i in 1..=at + t.rate() * 3 {
        let x = t.advance(&mut w, i).unwrap();
        if i <= at {
            assert_eq!(x.sent, 0.);
            continue;
        }
        let b = w.sites()[1];
        wave.push(x.sent);
        if win.blank == 0 {
            if b.y[0] > high {
                win.peak = i;
                high = b.y[0];
                s = b.v[2]
            }
            if high >= MARK && b.y[0].abs() < MARK {
                win.blank = i
            }
        }
    }
    let m = t.layout.mounts[1].foot;
    let peak_k = 0.5 * m * s * s;
    let coast = (1..=wave.len())
        .map(|k| {
            if win.inside(at + k) {
                s *= m / (m + t.layout.half.z * 0.5 / t.rate() as f64);
                s * 0.5
            } else {
                0.
            }
        })
        .collect();
    Screen {
        wave,
        coast,
        win,
        peak_k,
        at,
    }
}
fn read(c: Mount, z: f64, d: &Screen) -> Fit {
    let port = Contact::new(c, [0., 0., z], 256).unwrap();
    let mut site = [Site::default(); 4];
    let mut m = Fit::default();
    for (i, (&a, &b)) in d.wave.iter().zip(&d.coast).enumerate() {
        let inside = d.win.inside(d.at + i + 1);
        let waves = [
            a,
            if inside { a } else { 0. },
            if inside { 0. } else { a },
            b,
        ];
        for (s, u) in site.iter_mut().zip(waves) {
            port.advance(s, [0., 0., u]);
        }
        m.omit = m.omit.max(site[2].y[0].abs() / MARK);
        m.coast = m.coast.max(site[3].y[0].abs() / MARK);
    }
    m.raw = site[0].y[0] / MARK;
    m.only = site[1].y[0] / MARK;
    m.ratio = d.peak_k / (4. * (c.pair.drag[0] * MARK + 0.5 * c.pair.stiffness() * MARK * MARK));
    m
}

fn examine(id: usize, a: Source, v: f64, s: &mut String, l: &mut String) {
    let mut t = a.build(v);
    let d = gather(t);
    let mut best = Fit::default();
    let mut count = 0;
    let mut kept = 0;
    let mut score = f64::NEG_INFINITY;
    let mut witness = t.layout.mounts[2];
    if d.win.valid() {
        for foot in [0.03125, 0.125, 0.5] {
            for hand in [0.0625, 0.125, 0.25, 0.5, 1.] {
                for force in [0.25, 0.5, 0.75, 1., 1.5, 2., 3., 4., 6., 8.] {
                    let mut c = t.layout.mounts[2];
                    c.foot = foot;
                    c.pair.mass[0] = hand;
                    c.pair.drag = [force * MARK, 4. * MARK];
                    let f = read(c, a.z, &d);
                    count += 1;
                    let m = f.margin();
                    kept += usize::from(m > 0.);
                    if m > score {
                        score = m;
                        best = f;
                        witness = c
                    }
                }
            }
        }
    }
    if count == 0 {
        score = -999.
    }
    writeln!(s,"{id},{},{},{},{},{},{},{},{},{:e},{count},{kept},{},{},{:e},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",a.mass,a.z,a.stiffness,a.link,a.lift,a.direct,d.win.peak,d.win.blank,d.peak_k,witness.foot,witness.pair.mass[0],witness.pair.drag[0],best.raw,best.only,best.omit,best.coast,best.ratio,score).unwrap();
    if score <= 0. {
        return;
    }
    t.layout.mounts[2] = witness;
    for (case, filter) in [
        ("main", Filter::Pass),
        ("omit", Filter::Omit(d.win)),
        ("only", Filter::Only(d.win)),
    ] {
        t.filter = filter;
        let (w, r) = t.record(|_, _, _| {}).unwrap();
        let b = compare(&w).unwrap();
        let c = r.read[2];
        assert_eq!((d.win.peak, d.win.blank), (r.win.peak, r.win.blank));
        writeln!(
            l,
            "{id},{case},{},{},{},{},{},{},{},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:e},{:e}",
            r.read[1].entries,
            r.read[1].last,
            c.first,
            c.blank,
            c.entries,
            c.last,
            c.moved,
            c.low / MARK,
            c.high / MARK,
            r.end[1].y[0] / MARK,
            r.end[2].y[0] / MARK,
            b.radius[2] / MARK,
            b.c_margin.unwrap_or(-1.),
            r.balance()[0],
            r.balance()[1]
        )
        .unwrap()
    }
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let (sample, dir) = match args.as_slice() {
        [a, b] if a == "--sample" => (true, b),
        [a] => (false, a),
        _ => panic!("trestle_sieve [--sample] NEW_DIRECTORY"),
    };
    let dir = Path::new(dir);
    fs::create_dir(dir).unwrap();
    let speed = fresh(History::Bare).unwrap().0.speed;
    let mut s=String::from("id,B_foot,Z,B_k,link,lift,direct,peak,blank,foot_kinetic,tested,passing,C_foot,C_hand,C_drag,raw,only,omit,coast,ratio,margin\n");
    let mut l=String::from("id,case,B_entries,B_last,C_first,C_blank,C_entries,C_last,C_move,C_low,C_high,B_end,C_end,C_radius,C_margin,energy_error,impulse_error\n");
    let mut id = 0;
    for mass in [0.0625, 0.125, 0.25, 0.5, 1., 2., 4.] {
        for z in [1., 2., 4., 8., 16., 32.] {
            for stiffness in [2., 4., 8., 16.] {
                for link in [2., 8.] {
                    for lift in [0, 8, 12, 16] {
                        for direct in [0., 8., 24.] {
                            id += 1;
                            if !sample || (mass == 0.5 && z == 4. && stiffness == 8. && link == 8.)
                            {
                                examine(
                                    id,
                                    Source {
                                        mass,
                                        z,
                                        stiffness,
                                        link,
                                        lift,
                                        direct,
                                    },
                                    speed,
                                    &mut s,
                                    &mut l,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
    for (name, out) in [("screen", s), ("shortlist", l)] {
        assert!(!out.contains("NaN") && !out.contains("inf"));
        println!("{name} {} rows", out.lines().count() - 1);
        fs::write(dir.join(format!("{name}.csv")), out).unwrap();
    }
}
