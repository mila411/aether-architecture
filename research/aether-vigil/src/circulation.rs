//! A finite lab around the continuously listening body. Schedules, source
//! settings and area signs are confined to this side of the aperture.
use crate::{lab::*, optics::*, *};
pub const ROUTE: usize = 13;
pub const PACES: [&str; 7] = [
    "even",
    "slow",
    "fast",
    "bursts",
    "pause",
    "irregular",
    "rush",
];

/// A linear extension of two independent sequences of encounters. Execute
/// this many source contacts before the next encounter of the receiver.
pub fn steps(pace: &str, j: usize) -> usize {
    match pace {
        "even" => 1,
        // Six contacts, then 41 single contacts and five empty encounters.
        "stagger" => match (j - 1) % 47 {
            0 => 6,
            42..=46 => 0,
            _ => 1,
        },
        "slow" => usize::from(j % 2 == 1),
        "fast" => 2,
        "bursts" => [3, 0, 0, 1, 2, 0][(j - 1) % 6],
        "pause" => usize::from(!(9..=45).contains(&j)),
        "irregular" => [1, 1, 0, 2, 0, 1, 1, 2, 3, 0, 0][(j - 1) % 11],
        "rush" => [1, 1, 7, 0, 0, 0, 0, 0, 0, 1][(j - 1) % 10],
        _ => panic!("unknown pace"),
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Meter {
    pub input: f64,
    pub spent: f64,
    pub error: f64,
}
impl Meter {
    pub fn check(&mut self, stored: f64) {
        let error = (self.input - self.spent - stored).abs();
        assert!(error < 1e-9 * self.input.max(1.));
        self.error = self.error.max(error);
    }
}

#[derive(Default, Debug)]
pub struct Curve {
    pub log: Log,
    pub meter: Meter,
    pub source: usize,
    pub hand: f64,
    pub overflow: f64,
    pub arrivals: usize,
    pub min: f64,
    pub delivered: f64,
    pub recoil: f64,
    pub load: f64,
    pub held: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Pump {
    pub first: Ray,
    pub second: Ray,
    pub strength: f64,
    pub gap: usize,
    pub link: f64,
}
impl Default for Pump {
    fn default() -> Self {
        Self {
            first: H,
            second: V,
            strength: 32.,
            gap: 4,
            link: 1. / 64.,
        }
    }
}
pub fn circulate(
    p: Pump,
    pace: &str,
    len: usize,
    mut observer: impl FnMut(usize, &Curve, Spring, Reaction),
) -> Curve {
    let mut pump = Spring::default();
    let mut ear = Vigil::new(ROUTE);
    let mut channel = Cavity::default();
    let mut home = Guide::new(ROUTE);
    let mut r = Curve {
        min: f64::INFINITY,
        ..Curve::default()
    };
    for j in 1..=len {
        for _ in 0..steps(pace, j) {
            r.source += 1;
            let light = packet(r.source, 1, p.gap, p.first, p.second) * p.strength;
            let (leak, back) = pump.contact(light, p.link);
            if r.source == 1 + p.gap {
                r.hand = pump.area();
            }
            let spill = channel.enter(leak);
            r.overflow += spill.energy();
            r.recoil += back.energy();
            r.meter.input += light.energy();
            r.meter.spent += spill.energy() + back.energy();
            r.meter
                .check(ear.energy() + home.energy() + pump.energy() + channel.0.energy());
        }
        let (foreign, lost) = DARK.mix(channel.drain(), 0.5);
        let (mouth, spare) = home.exit().mix(foreign, 0.5);
        let o = ear.contact(mouth);
        home.advance(o.sent);
        r.meter.spent += lost.energy() + spare.energy() + o.absorbed();
        r.held = ear.energy() + home.energy() + pump.energy() + channel.0.energy();
        r.meter.check(r.held);
        r.load += o.load.energy();
        r.log.see(j, o.body);
        r.arrivals += usize::from(o.received != DARK);
        r.min = r.min.min(o.received.energy());
        r.delivered += o.received.energy();
        observer(j, &r, pump, o);
    }
    r
}
