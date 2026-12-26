#![forbid(unsafe_code)]
//! A second integration of the shared device. This executable imports
//! only the earlier Shuttle apparatus. Step in medium time. Locate the
//! two moving fronts by interpolation of cumulative source traces.
//! It has no Reed queue, pressure iteration, meter or release code.
use aether_shuttle::{
    bridge::Feed,
    shuttle::{rig, TURN},
    Pair, Result,
};
use std::fmt::Write;

const PRICE: f64 = 0.375;
const G: f64 = 0.999;
type Four = [f64; 4];
fn blend<const N: usize>(a: [f64; N], b: [f64; N], f: f64) -> [f64; N] {
    std::array::from_fn(|i| a[i] + f * (b[i] - a[i]))
}
#[derive(Clone, Copy, Default)]
struct Source {
    wave: Four,
    light: f64,
    charge: f64,
    reply: f64,
}
impl Source {
    fn between(a: Self, b: Self, f: f64) -> Self {
        let [light, charge, reply] = blend(
            [a.light, a.charge, a.reply],
            [b.light, b.charge, b.reply],
            f,
        );
        Self {
            wave: blend(a.wave, b.wave, f),
            light,
            charge,
            reply,
        }
    }
    fn total(self) -> f64 {
        self.light + self.charge + self.reply
    }
}
#[derive(Clone, Copy, Default)]
struct Arrival {
    wave: Four,
    // Received energy, report displacement and paid spring energy.
    meters: [f64; 3],
}
#[derive(Clone, Copy, Default)]
struct Front {
    exit: f64,
    records: [Arrival; 2],
}
#[derive(Clone, Copy, Default)]
struct Hand {
    seen: Arrival,
    guide: f64,
    speed: f64,
    tick: Option<f64>,
    retained: f64,
    stroke: Option<f64>,
    energy: Option<f64>,
    area: Option<f64>,
    closure: Option<f64>,
    catch: f64,
}

#[derive(Clone, Copy)]
struct Spec {
    u: f64,
    k: f64,
    b: f64,
    skew: f64,
    fee: f64,
    by_area: bool,
    hold: bool,
    share: f64,
}
impl Spec {
    fn half(self, i: usize) -> f64 {
        0.5 * (1. + if i == 0 { self.u } else { -self.u })
    }
    // The resistance variable y=v/(1+εv) obeys a quadratic. Use the
    // positive characteristic branch, avoiding a subtractive root.
    fn slope(self, z: f64, power: f64) -> f64 {
        let a = self.half(0) + self.skew;
        let c = self.b + self.k * z * (1. - a) + a * power;
        let f = power - self.k * z;
        let y = 2. * f / (c + (c * c + 4. * self.b * (1. - a) * f).sqrt());
        y / (1. - self.skew * y)
    }
}

struct World {
    law: Spec,
    n: usize,
    outgoing: Vec<[Source; 2]>,
    returning: Vec<Front>,
    index: [usize; 2],
    hands: [Hand; 2],
    surface: f64,
    prior: [Source; 2],
}
impl World {
    fn empty(law: Spec, n: usize) -> Self {
        Self {
            law,
            n,
            outgoing: vec![[Source::default(); 2]],
            returning: vec![Front::default()],
            index: [0; 2],
            hands: [
                Hand {
                    speed: 2.,
                    ..Hand::default()
                },
                Hand::default(),
            ],
            surface: 0.,
            prior: [Source::default(); 2],
        }
    }

    fn sample(&self, t: f64, i: usize) -> Source {
        let x = t * self.n as f64;
        if x <= 0. {
            return Source::default();
        }
        let j = x.floor() as usize;
        Source::between(self.outgoing[j][i], self.outgoing[j + 1][i], x - j as f64)
    }
    fn receive(&mut self, t: f64, i: usize) -> Arrival {
        let j = 1 - i;
        let x = t - self.law.half(j);
        if x <= 0. {
            return Arrival::default();
        }
        let pos = &mut self.index[i];
        while self.returning[*pos + 1].exit < x {
            *pos += 1
        }
        let [a, b] = [self.returning[*pos], self.returning[*pos + 1]];
        let f = (x - a.exit) / (b.exit - a.exit);
        Arrival {
            wave: blend(a.records[j].wave, b.records[j].wave, f),
            meters: blend(a.records[j].meters, b.records[j].meters, f),
        }
    }

    fn reflect(&mut self, end: f64, dt: f64) -> Result<()> {
        let s = self.law;
        let a = s.half(0);
        let past = self.surface;
        let mut next = past;
        let mut rays = [Source::default(); 2];
        let mut convergence = f64::INFINITY;
        // Average the intercepted energy over the two swept pieces.
        // Solve the endpoint by contraction on the physical grid.
        for _ in 0..24 {
            let dq = dt - a * (next - past);
            if dq <= 0. {
                return Err("nonpositive swept incident interval");
            }
            let mut power = 0.;
            for (i, v) in rays.iter_mut().enumerate() {
                *v = self.sample(end - a * next - s.half(i), i);
                power += (v.total() - self.prior[i].total()) / dq;
            }
            let trial = past + dt * s.slope((next + past) * 0.5, power);
            convergence = (trial - next).abs();
            next = trial;
            if convergence < 3e-15 {
                break;
            }
        }
        if !(convergence < 2e-13 && next >= 0.) {
            return Err("physical grid did not converge");
        }
        let edge = end + (1. - a) * next;
        let mut front = *self.returning.last().unwrap();
        let gain = (dt - a * (next - past)) / (edge - front.exit);
        if !(gain > 0. && gain.is_finite()) {
            return Err("crossing physical edges");
        }
        front.exit = edge;
        for (i, x) in front.records.iter_mut().enumerate() {
            let b = rays[i];
            let old = self.prior[i];
            x.wave = b.wave;
            x.meters[0] += gain * (b.charge - old.charge);
            x.meters[1] = b.charge;
            x.meters[2] += gain * (b.reply - old.reply);
        }
        self.prior = rays;
        self.surface = next;
        self.returning.push(front);
        Ok(())
    }

    fn run(mut self, inputs: &[Pair]) -> Result<[Hand; 2]> {
        let dt = 1. / self.n as f64;
        let tap = ((1. - G * G) / 3.).sqrt();
        for (j, input) in inputs.iter().enumerate().skip(1) {
            let t = j as f64 * dt;
            self.reflect(t, dt)?;
            let mut source = *self.outgoing.last().unwrap();
            for (i, s) in source.iter_mut().enumerate() {
                let x = self.receive(t, i);
                let hand = &mut self.hands[i];
                let old = hand.seen;
                hand.seen = x;
                let first = |a: f64, b: f64, target: f64| {
                    if a < target && b >= target {
                        Some(t - dt * (b - target) / (b - a))
                    } else {
                        None
                    }
                };
                // Integrate the mass exactly over the mean incident wave.
                let m = [0.5, 1.25][i];
                let a = G * (x.wave[0] - old.wave[0]) / dt;
                let d = 0.5 * hand.speed - a;
                let decay = (-0.5 * dt / m).exp();
                let travel = a * dt + 2. * m * d * (1. - decay);
                let y = hand.guide + travel + a * dt;
                hand.tick = hand.tick.or_else(|| first(hand.guide, y, 1.));
                hand.guide = y;
                hand.speed = 2. * (a + d * decay);
                s.wave = [
                    s.wave[0] + travel,
                    tap * x.wave[0],
                    tap * x.wave[0],
                    x.wave[2],
                ];
                let tap_rate = tap * a / G;
                let third = (x.wave[2] - old.wave[2]) / dt;
                s.light += a * a * dt
                    + 4. * a * m * d * (1. - decay)
                    + d * d * m * (1. - decay * decay)
                    + dt * (2. * tap_rate * tap_rate + third * third);

                let raw = [input.0, input.1][i] + self.law.share * x.meters[2];
                let fee = self.law.fee;
                s.charge = raw * fee / (PRICE + fee);
                let kept = raw - s.charge;
                hand.stroke = hand.stroke.or_else(|| first(hand.retained, kept, PRICE));
                hand.energy = hand
                    .energy
                    .or_else(|| first(old.meters[0], x.meters[0], fee));
                hand.area = hand.area.or_else(|| first(old.meters[1], x.meters[1], fee));
                let shut = if self.law.by_area {
                    hand.area
                } else {
                    hand.energy
                };
                if let Some(at) = shut {
                    if hand.closure.is_none() {
                        hand.catch =
                            (kept - (kept - hand.retained) * (t - at) / dt - PRICE).max(0.);
                        hand.closure = Some(at);
                    }
                    if !self.law.hold {
                        s.reply = hand.catch * (1. - (-2. * (t - at)).exp());
                    }
                }
                hand.retained = kept;
            }
            self.outgoing.push(source);
        }
        Ok(self.hands)
    }
}
fn trial(x: Spec, n: usize) -> Result<[Hand; 2]> {
    let starts = World::empty(x, n).run(&vec![Pair::ZERO; 4 * n + 1])?;
    let mut b = rig(x.u, PRICE, 0.)?;
    b.origins = Pair(
        starts[0].tick.ok_or("no left")?,
        starts[1].tick.ok_or("no right")?,
    );
    let mut loads = vec![];
    b.run(&Feed::oblique(TURN)?, n, 16., false, |p| {
        loads.push(p.work())
    })?;
    let events = World::empty(x, n).run(&loads)?;
    for i in 0..2 {
        assert_eq!(starts[i].tick, events[i].tick)
    }
    Ok(events)
}

fn show(x: Option<f64>) -> String {
    x.map_or_else(|| "NA".to_owned(), |y| format!("{y:.11}"))
}
fn main() -> Result<()> {
    let soft = Spec {
        u: 0.25,
        k: 0.25,
        b: 0.75,
        skew: 0.,
        fee: 0.0095,
        by_area: false,
        hold: false,
        share: 0.,
    };
    let plain = Spec {
        u: 0.,
        k: 1.,
        b: 1.,
        fee: 1. / 64.,
        by_area: true,
        ..soft
    };
    let mut out = String::from("case,n,start_l,start_r,left,right,energy_r,travel_r,kept_l,lag\n");
    for n in [256, 512, 1024, 2048, 4096] {
        for (name, x) in [
            ("rest", plain),
            (
                "copy",
                Spec {
                    u: 0.375,
                    skew: -0.1875,
                    ..plain
                },
            ),
            (
                "wrong",
                Spec {
                    u: 0.328125,
                    ..plain
                },
            ),
            (
                "held",
                Spec {
                    fee: 0.0083,
                    hold: true,
                    ..soft
                },
            ),
            (
                "released",
                Spec {
                    fee: 0.0083,
                    ..soft
                },
            ),
            (
                "early",
                Spec {
                    fee: 0.0085,
                    ..soft
                },
            ),
            ("empty", soft),
            (
                "below",
                Spec {
                    share: 0.00406,
                    ..soft
                },
            ),
            (
                "edge",
                Spec {
                    share: 0.00407,
                    ..soft
                },
            ),
            (
                "above",
                Spec {
                    share: 0.00408,
                    ..soft
                },
            ),
            (
                "short",
                Spec {
                    share: 0.003,
                    ..soft
                },
            ),
            (
                "enough",
                Spec {
                    share: 0.005,
                    ..soft
                },
            ),
            ("loop", Spec { share: 1., ..soft }),
            (
                "quiet",
                Spec {
                    by_area: true,
                    share: 1.,
                    ..soft
                },
            ),
        ] {
            let [l, r] = trial(x, n)?;
            let lag = l.stroke.zip(r.stroke).map(|(a, b)| b - a);
            writeln!(
                out,
                "{name},{n},{},{},{},{},{},{},{:.11},{}",
                show(l.tick),
                show(r.tick),
                show(l.stroke),
                show(r.stroke),
                show(r.energy),
                show(r.area),
                l.retained,
                show(lag)
            )
            .unwrap();
        }
    }
    print!("{out}");
    Ok(())
}
