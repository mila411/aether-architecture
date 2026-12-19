//! Two moving holes. The lab can compare readings with positions and
//! integration times. The local reader never gets those columns.
use aether_sea::{
    chronometer::{self, Mark},
    measure::Reading,
    prepare, Law, Result, Sea,
};
use std::io::Read;

#[derive(Clone, Copy)]
pub struct Trial {
    pub label: &'static str,
    pub across: bool,
    pub ramp: f64,
    pub distance: f64,
    pub n: usize,
    pub ticks: usize,
    pub law: Law,
    pub other: bool,
    pub tilt: f64,
}

impl Trial {
    pub fn new(ramp: f64, across: bool) -> Self {
        Self {
            label: "standard",
            across,
            ramp,
            distance: 17.,
            n: 128,
            ticks: 6,
            law: prepare::clear(),
            other: true,
            tilt: 0.2,
        }
    }
    fn prepare(self, dir: [f64; 2]) -> Result<Sea> {
        let offset = dir.map(|s| s * self.distance);
        prepare::pair(
            [self.n, self.n],
            64. / self.n as f64,
            self.law,
            offset,
            [self.ramp, 0.],
            self.tilt,
            self.other,
        )
    }
}

pub struct Observation {
    pub first: Vec<Reading>,
    pub second: Vec<Reading>,
    pub centre: Vec<[f64; 2]>,
    pub size: [f64; 2],
    pub separation: f64,
    pub energy_error: f64,
}

pub fn record(t: Trial) -> Result<Observation> {
    record_in(t, if t.across { [0., 1.] } else { [1., 0.] })
}

pub fn record_in(t: Trial, dir: [f64; 2]) -> Result<Observation> {
    let mut w = t.prepare(dir)?;
    let e = w.budget().energy;
    let mut lost = 0.;
    let mut first = Vec::new();
    let mut second = Vec::new();
    let mut centre = Vec::new();
    let mut size = [0.; 2];
    let mut gap = 0.;
    let along = |c: [f64; 2]| c[0] * dir[0] + c[1] * dir[1];
    for step in 0..=40 * t.ticks {
        if step != 0 {
            lost += w.step(1. / t.ticks as f64)?;
        }
        let mut bodies = w.patches();
        bodies.sort_by(|a, b| along(a.centre).total_cmp(&along(b.centre)));
        if bodies.len() != 1 + usize::from(t.other) {
            return Err("unresolved moving pair");
        }
        first.push(bodies[0].reading);
        if t.other {
            second.push(bodies[1].reading);
        }
        centre.push(bodies[0].centre);
        if step > 8 * t.ticks {
            let weight = 1. / (32 * t.ticks) as f64;
            for (s, r) in size.iter_mut().zip(bodies[0].radius) {
                *s += weight * r;
            }
            if t.other {
                gap += weight * (along(bodies[1].centre) - along(bodies[0].centre));
            }
        }
    }
    Ok(Observation {
        first,
        second,
        centre,
        size,
        separation: gap,
        energy_error: (w.budget().energy + lost - e) / e,
    })
}

pub fn interp(values: &[f64], i: f64) -> f64 {
    let j = i.floor() as usize;
    let frac = i - j as f64;
    (1. - frac) * values[j] + frac * values[(j + 1).min(values.len() - 1)]
}

pub(super) fn value(v: Option<f64>) -> String {
    v.map_or_else(String::new, |x| format!("{x:.10e}"))
}

fn run(t: Trial) -> Result {
    let o = record(t)?;
    let m = chronometer::read(&o.first, &o.second)?;
    let clock = chronometer::turns(&o.first)?;
    let peer = chronometer::turns(&o.second)?;
    let [a, b, c] = [m.emission, m.reception, m.reflection];
    let time = |p: Option<Mark>| p.map(|q| q.sample / t.ticks as f64);
    let exchange = m.complete();
    let rate = |s: &[f64]| s.last().map(|x| (x - s[0]) / 40.);
    let vx = (o.centre.last().unwrap()[0] - o.centre[0][0]) / 40.;
    let arm = if t.across { "across" } else { "along" };
    let fields = [
        t.other.then_some(o.separation),
        Some(vx),
        Some(o.size[0]),
        Some(o.size[1]),
        rate(&clock),
        rate(&peer),
        time(a),
        time(b),
        time(c),
        a.zip(c)
            .map(|(x, z)| (z.sample - x.sample) / (2. * t.ticks as f64)),
        a.map(|m| m.turn),
        b.map(|m| m.turn),
        c.map(|m| m.turn),
        exchange.map(|e| e.distance()),
        exchange.map(|e| e.correction()),
        exchange.map(|e| e.reception.turn + e.correction() - interp(&clock, e.reception.sample)),
        b.map(|m| m.level),
        c.map(|m| m.level),
        Some(o.energy_error),
    ]
    .map(value);
    println!(
        "{},{arm},{},{},{},{},{},{},{},{}",
        t.label,
        t.ramp,
        t.n,
        t.ticks,
        t.distance,
        t.law.light,
        t.law.axial_loss,
        t.tilt,
        fields.join(",")
    );
    Ok(())
}

pub fn clocks() -> Result {
    println!("case,arm,ramp,n,ticks,initial_gap,c,loss,tilt,mean_gap,vx,width_x,width_y,rate_a,rate_b,lab_send,lab_arrive,lab_return,lab_half,a_send,b_arrive,a_return,radar_turns,add_to_b,simultaneity_error,incident,echo,error");
    for k in [0., 0.30, -0.30, 0.50, -0.50] {
        run(Trial::new(k, false))?;
        if k >= 0. {
            run(Trial::new(k, true))?;
        }
    }
    let t = Trial::new(0.30, false);
    for case in [
        Trial {
            label: "alone",
            other: false,
            ..t
        },
        Trial {
            label: "unlit",
            tilt: 0.,
            ..t
        },
        Trial {
            label: "uncoupled",
            law: Law {
                coupling: 0.,
                ..t.law
            },
            ..t
        },
        Trial {
            label: "slow_light",
            law: Law {
                light: 0.9,
                ..t.law
            },
            ..t
        },
        Trial {
            label: "slow_alone",
            law: Law {
                light: 0.9,
                ..t.law
            },
            other: false,
            ..t
        },
        Trial {
            label: "fast_light",
            law: Law {
                light: 1.1,
                ..t.law
            },
            ..t
        },
        Trial {
            label: "fast_alone",
            law: Law {
                light: 1.1,
                ..t.law
            },
            other: false,
            ..t
        },
        Trial {
            label: "low_loss",
            law: Law::default(),
            ..t
        },
        Trial {
            label: "low_loss_alone",
            law: Law::default(),
            other: false,
            ..t
        },
        Trial {
            label: "near",
            distance: 15.,
            ..t
        },
        Trial {
            label: "far",
            distance: 19.,
            ..t
        },
        Trial {
            label: "time",
            ticks: 12,
            ..t
        },
        Trial {
            label: "mesh",
            n: 192,
            ticks: 10,
            ..t
        },
        Trial {
            label: "mesh",
            n: 192,
            ticks: 10,
            across: true,
            ..t
        },
    ] {
        run(case)?;
    }
    Ok(())
}

const HEADER: &str = "ear,hand_x,hand_y,light";
const AXIAL: &str = "ear,hand_x,hand_y,tilt";
pub fn dump(a: &[Reading], b: &[Reading], tilt: bool) {
    println!("{}", if tilt { AXIAL } else { HEADER });
    for (name, items) in [("A", a), ("B", b)] {
        for s in items {
            println!(
                "{name},{:.17e},{:.17e},{:.17e}",
                s.clock[0],
                s.clock[1],
                if tilt { s.tilt } else { s.light }
            );
        }
    }
}

pub fn align(input: impl Read) -> Result {
    let mut text = String::new();
    const LIMIT: u64 = 1024 * 1024;
    input
        .take(LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|_| "cannot read dials")?;
    if text.len() > LIMIT as usize {
        return Err("traces too long");
    }
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut lines = text.lines();
    let axial = match lines.next() {
        Some(HEADER) => false,
        Some(AXIAL) => true,
        _ => return Err("need two local dial traces"),
    };
    for row in lines {
        let mut fields = row.split(',');
        let trace = match fields.next() {
            Some("A") => &mut a,
            Some("B") => &mut b,
            _ => return Err("unknown dial"),
        };
        let mut number = || {
            fields
                .next()
                .ok_or("missing value")?
                .parse::<f64>()
                .map_err(|_| "invalid reading")
        };
        let clock = [number()?, number()?];
        let v = number()?;
        trace.push(Reading {
            clock,
            light: if axial { 0. } else { v },
            tilt: if axial { v } else { 0. },
        });
        if fields.next().is_some() {
            return Err("unrecognised field");
        }
    }
    let read = if axial {
        chronometer::read_tilt
    } else {
        chronometer::read
    };
    let m = read(&a, &b)?
        .complete()
        .ok_or("incomplete optical exchange")?;
    println!("A begins {:.9}  B responds {:.9}  A responds {:.9}\nhalf round trip {:.9} turns  add to B {:+.9} turns",m.emission.turn,m.reception.turn,m.reflection.turn,m.distance(),m.correction());
    Ok(())
}

/// Matching the elastic and optical spring coefficients need not make
/// a good instrument. Compare each mark with the missing-partner case
/// at the same initial position and with exactly the same recovery.
pub fn speeds() -> Result {
    println!("case,arm,ramp,n,ticks,b,c,loss,gap,recovery,vx,width_x,width_y,rate,a_send,b_arrive,a_return,echo,alone_return,alone_echo,radar_turns,add_to_b,passes_absence");
    for (case, b, ramp, loss, distance, n) in [
        ("two", 0.65, 0.45, 1.2, 17., 128),
        ("intermediate", 0.85, 0.25, 1.2, 17., 128),
        ("equal", 1., 0.18, 1.2, 17., 128),
        ("near", 1., 0.18, 1.2, 15., 128),
        ("far", 1., 0.18, 1.2, 19., 128),
        ("rest", 1., 0., 1.2, 17., 128),
        ("ringing", 1., 0.18, 0.7, 17., 128),
        ("damped", 1., 0.18, 1.8, 17., 128),
        ("strong", 1., 0.18, 3.2, 17., 128),
        ("fine", 1., 0.18, 1.2, 17., 192),
    ] {
        for across in [false, true] {
            let t = Trial {
                n,
                ticks: if n == 128 { 6 } else { 10 },
                law: Law {
                    elastic: b,
                    axial_loss: loss,
                    ..prepare::clear()
                },
                distance,
                ..Trial::new(ramp, across)
            };
            let o = record(t)?;
            let single = record(Trial { other: false, ..t })?;
            let v = (o.centre.last().unwrap()[0] - o.centre[0][0]) / 40.;
            let hand = chronometer::turns(&o.first)?;
            let rate = (hand.last().unwrap() - hand[0]) / 40.;
            let arm = if across { "across" } else { "along" };
            for recovery in [2., 2.8] {
                let both = chronometer::read_after(&o.first, &o.second, recovery)?;
                let alone = chronometer::read_after(&single.first, &[], recovery)?;
                let e = both.complete();
                let passes = e.is_some() && alone.reflection.is_none();
                let fields = [
                    both.emission.map(|m| m.turn),
                    both.reception.map(|m| m.turn),
                    both.reflection.map(|m| m.turn),
                    both.reflection.map(|m| m.level),
                    alone.reflection.map(|m| m.turn),
                    alone.reflection.map(|m| m.level),
                    e.map(|m| m.distance()),
                    e.map(|m| m.correction()),
                ]
                .map(value);
                println!("{case},{arm},{ramp},{n},{},{b},{},{loss},{distance},{recovery},{v:.9e},{:.9e},{:.9e},{rate:.9e},{},{passes}",t.ticks,t.law.light,o.size[0],o.size[1],fields.join(","));
            }
        }
    }
    Ok(())
}
