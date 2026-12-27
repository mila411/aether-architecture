//! March in the incident characteristic q. For each hand the local
//! launch date is s=q-c[i]. At q+alpha*z the light meets the slide.
//! It reaches the joint at u=q+z and returns at local label u+1.
//! Accounting uses a simultaneous physical cut through all three legs.
use crate::{
    drive::Drive,
    hand::{Beam, Hand, Local},
    joint::{Joint, MODES},
    Result, Rig, CUT, DRIFT, STROKE,
};
use aether_reed::{
    contact::MASS,
    fold::{Fold, Piece},
};
use std::collections::VecDeque;

const EPS: f64 = 2e-13;
const C: [f64; 2] = [(1. + DRIFT) / 2., (1. - DRIFT) / 2.];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Account {
    pub upstream: f64,
    pub in_spur: f64,
    pub downstream: f64,
    pub extension: f64,
    pub strain: f64,
    pub slide_heat: f64,
    pub spin: f64,
    pub brake: f64,
    pub clock: f64,
    pub clock_heat: f64,
    pub shaft: f64,
    pub springs: f64,
    pub absorbed: f64,
    pub terminated: f64,
    pub injected: f64,
    pub error: f64,
    pub peak_work: f64,
    pub peak_chord: f64,
    pub peak_iterations: u8,
    pub slide_work: [f64; 3],
    pub joint_work: [f64; MODES],
    pub lamp_inputs: [f64; 2],
    pub reserve: f64,
    pub overshoot: f64,
    pub bridge_error: f64,
}
impl Account {
    pub fn total(self) -> f64 {
        self.upstream
            + self.in_spur
            + self.downstream
            + self.strain
            + self.slide_heat
            + self.spin
            + self.brake
            + self.clock
            + self.clock_heat
            + self.shaft
            + self.springs
            + self.absorbed
            + self.terminated
    }
}

/// Laboratory film. Times in this row label different places on the
/// same characteristic, never simultaneous remote observations.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub q: f64,
    pub turn: f64,
    pub at: f64,
    pub z: f64,
    pub gain: f64,
    pub angle: f64,
    pub speed: f64,
    pub kinetic: f64,
    pub brake: f64,
    pub work: [f64; MODES],
    pub back: [f64; 2],
    pub report: [f64; 2],
    pub spring: [f64; 2],
}
/// A separate diagnostic. Follow the front received by one shaft
/// backwards to the joint and integrate its three work channels up
/// to that front. No instrument sees the other outlet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Prefix {
    pub incident: [f64; 2],
    pub outgoing: [f64; 2],
    pub report_work: f64,
    pub brake: f64,
}
impl Prefix {
    pub fn spring_work(self) -> f64 {
        self.incident.iter().sum::<f64>() - self.outgoing.iter().sum::<f64>()
    }
    pub fn spin(self) -> f64 {
        self.spring_work() + self.report_work - self.brake
    }
    fn accrue(&mut self, r: Self, h: f64) {
        for i in 0..2 {
            self.incident[i] += h * r.incident[i];
            self.outgoing[i] += h * r.outgoing[i];
        }
        self.report_work += h * r.report_work;
        self.brake += h * r.brake;
    }
}

#[derive(Debug)]
pub struct Run {
    pub rig: Rig,
    pub hands: [Hand; 2],
    pub at_stroke: [Option<Prefix>; 2],
    pub account: Account,
    pub joint: Joint,
    pub film: Vec<Frame>,
    pub log: [Vec<Local>; 2],
}
impl Run {
    fn pitch(&self, i: usize, position: f64) -> Option<f64> {
        let log = self.log.get(i)?;
        let k = log.partition_point(|s| s.dial < position);
        let a = log.get(k.checked_sub(1)?)?.dial;
        let b = log.get(k)?.dial;
        (b > a).then(|| (k as f64 - 1. + (position - a) / (b - a)) / self.rig.n as f64)
    }
    pub fn triggers(&self) -> Result<[f64; 2]> {
        Ok([
            self.pitch(0, 1.).ok_or("left pitch missing")?,
            self.pitch(1, 1.).ok_or("right pitch missing")?,
        ])
    }
    pub fn at(&self, i: usize, t: f64) -> Option<Local> {
        if !(0.0..=CUT).contains(&t) {
            return None;
        }
        let v = self.log.get(i)?;
        let y = t * self.rig.n as f64;
        let k = y as usize;
        let a = v.get(k)?;
        let b = v.get(k + 1).unwrap_or(a);
        let lerp = |x: f64, z: f64| x + (y - k as f64) * (z - x);
        Some(Local {
            mass: lerp(a.mass, b.mass),
            dial: lerp(a.dial, b.dial),
            shaft: lerp(a.shaft, b.shaft),
            dose: lerp(a.dose, b.dose),
            reply: lerp(a.reply, b.reply),
            travel: std::array::from_fn(|j| lerp(a.travel[j], b.travel[j])),
        })
    }
    /// A held or disconnected return admits an upper bound on future
    /// input. An open feedback loop earns no such negative verdict here.
    pub fn verdict(&self, i: usize, margin: f64) -> Option<bool> {
        let p = self.hands.get(i)?.local.shaft;
        if !(margin > 0. && margin.is_finite() && self.account.overshoot <= margin) {
            return None;
        }
        if p > STROKE + margin {
            Some(true)
        } else if (self.rig.feed[i] == 0. || !self.rig.release.iter().any(|x| *x))
            && p + STROKE * self.account.reserve / (STROKE + self.rig.fee) + margin < STROKE
        {
            Some(false)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Strip {
    end: f64,
    ports: [Beam; 2],
    rates: Prefix,
}
struct Guide {
    slide: Fold,
    returns: VecDeque<Strip>,
    run: Run,
}

impl Guide {
    fn new(rig: Rig, clock: bool) -> Result<Self> {
        let mut hands = [Hand::default(); 2];
        let energy = if clock {
            hands[rig.arm(0)].velocity = 2.;
            1.
        } else {
            0.
        };
        Ok(Self {
            slide: rig.slide.unwrap_or(crate::SOFT).mount(DRIFT)?,
            returns: VecDeque::from([Strip {
                end: 1.,
                ..Strip::default()
            }]),
            run: Run {
                rig,
                hands,
                at_stroke: [None; 2],
                account: Account {
                    injected: energy,
                    ..Account::default()
                },
                joint: rig.bearing.start()?,
                film: Vec::new(),
                log: std::array::from_fn(|_| vec![Local::default()]),
            },
        })
    }
    fn receive(&mut self, q: f64) -> Result<Strip> {
        while self.returns.front().is_some_and(|s| s.end <= q + EPS) {
            self.returns.pop_front();
        }
        self.returns
            .front()
            .copied()
            .ok_or("missing incoming characteristic")
    }

    fn fold(&mut self, q: f64, h: f64, power: f64) -> Result<(f64, Piece)> {
        if self.run.rig.slide.is_none() {
            return Ok((h, Piece::FIXED));
        }
        let mut trial = self.slide;
        let step = trial.scatter(h, power)?;
        if trial.time(q + h) <= CUT + EPS {
            self.slide = trial;
            return Ok((h, step));
        }
        let (mut lo, mut hi) = (0., h);
        for _ in 0..42 {
            let w = 0.5 * (lo + hi);
            let mut check = self.slide;
            check.scatter(w, power)?;
            if check.time(q + w) < CUT {
                lo = w;
            } else {
                hi = w;
            }
        }
        Ok((hi, self.slide.scatter(hi, power)?))
    }

    fn launch(&mut self, q: f64, h: f64, sent: [Beam; 2]) -> Result<()> {
        let power = sent[0].power() + sent[1].power();
        if self.slide.time(q) >= CUT - EPS {
            self.run.account.upstream += h * power;
            return Ok(());
        }
        let (w, p) = self.fold(q, h, power)?;
        let clock = sent
            .iter()
            .flat_map(|v| v.clock)
            .map(|x| x * x)
            .sum::<f64>();
        let spring = sent.iter().map(|v| v.lines[2].powi(2)).sum::<f64>();
        let a = &mut self.run.account;
        a.upstream += (h - w) * power;
        a.peak_work = a.peak_work.max(p.residual.abs());
        for (total, b) in a
            .slide_work
            .iter_mut()
            .zip([clock, power - clock - spring, spring])
        {
            *total += w * (1. - p.gain) * b;
        }
        let u = q + p.before;
        let duration = w / p.gain;
        let du = (CUT - u).clamp(0., duration);
        a.in_spur += (duration - du) * p.gain * p.gain * power;
        if du == 0. {
            return Ok(());
        }
        let input = sent.map(|p0| p0.lines.map(|x| x * p.gain));
        let joint = &mut self.run.joint;
        let f = joint.scatter(input, du)?;
        for (bill, v) in a.joint_work.iter_mut().zip(f.work) {
            *bill += v;
        }
        a.peak_chord = a.peak_chord.max(f.chord_error);
        a.peak_work = a.peak_work.max(f.residual.abs());
        a.peak_iterations = a.peak_iterations.max(f.iterations);
        let end = u + du + 1.;
        if self
            .returns
            .back()
            .is_none_or(|s| (s.end - u - 1.).abs() > 4e-11)
        {
            return Err("broken characteristic at joint");
        }
        let ports = std::array::from_fn(|i| {
            let v = Beam {
                clock: sent[1 - i].clock.map(|x| x * p.gain),
                lines: f.out[i],
            };
            a.downstream += (end - CUT - C[self.run.rig.arm(i)]).clamp(0., du) * v.power();
            v
        });
        let rates = Prefix {
            incident: input.map(|x| x[2] * x[2]),
            outgoing: f.out.map(|x| x[2] * x[2]),
            report_work: (f.work[0] + f.work[1]) / du,
            brake: f.heat / du,
        };
        self.returns.push_back(Strip { end, ports, rates });
        let film = &mut self.run.film;
        if u + du + EPS >= (film.len() + 1) as f64 / 64. || u + du >= CUT - EPS {
            let dq = p.gain * du;
            let z = p.before + du - dq;
            film.push(Frame {
                q: q + dq,
                turn: q + dq + C[0] * z,
                at: u + du,
                z,
                gain: p.gain,
                angle: joint.angle(),
                speed: joint.speed(),
                kinetic: joint.kinetic(),
                brake: joint.heat(),
                work: a.joint_work,
                back: input.map(|x| x[2] * x[2]),
                report: f.out.map(|x| x[0] * x[0] + x[1] * x[1]),
                spring: f.out.map(|x| x[2] * x[2]),
            });
        }
        Ok(())
    }
    fn finish(mut self, source: Option<&Drive>) -> Result<Run> {
        let a = &mut self.run.account;
        a.strain = self.slide.stored();
        a.extension = self.slide.extension();
        a.slide_heat = self.slide.heat();
        a.spin = self.run.joint.kinetic();
        a.brake = self.run.joint.heat();
        if let Some(d) = source {
            a.lamp_inputs = d.total;
            a.bridge_error = d.peak;
            a.reserve = d.reserve;
            a.overshoot = d.overshoot;
        }
        a.injected += a.lamp_inputs.iter().sum::<f64>();
        for (i, h) in self.run.hands.iter().enumerate() {
            a.clock += 0.5 * MASS[self.run.rig.arm(i)] * h.velocity.powi(2);
            a.clock_heat += h.clock_heat;
            a.shaft += h.local.shaft - h.caught;
            a.springs += h.held;
            a.absorbed += h.local.dose + h.local.reply - h.recycled;
            if (h.local.shaft + h.sent - h.recycled - a.lamp_inputs[i]).abs() > 1e-9 {
                return Err("shaft input disagrees with drive");
            }
        }
        a.error = a.injected - a.total();
        if !(a.error.abs() < 1e-8
            && (a.slide_work.iter().sum::<f64>() - a.slide_heat - a.strain).abs() < 1e-9
            && (a.joint_work.iter().sum::<f64>() - a.spin - a.brake).abs() < 1e-9)
        {
            return Err("unbalanced physical cut");
        }
        Ok(self.run)
    }
}

pub(crate) fn sweep(rig: Rig, source: Option<&Drive>, clock: bool) -> Result<Run> {
    let mut path = Guide::new(rig, clock)?;
    let n = rig.n as f64;
    let leg = [C[rig.arm(0)], C[rig.arm(1)]];
    let skip = leg.map(|x| (x * n) as usize);
    let limit = (CUT * n) as usize;
    let mut next = [0; 2];
    let mut prefix = [Prefix::default(); 2];
    let order = if rig.reverse { [1, 0] } else { [0, 1] };
    for j in 0..limit + skip[0].max(skip[1]) {
        let active = skip.map(|k| j >= k && j < limit + k);
        let mut q = j as f64 / n;
        let stop = (j + 1) as f64 / n;
        while q < stop - EPS {
            let incoming = path.receive(q)?;
            let mut end = stop.min(incoming.end);
            let mut raw = [0.; 2];
            let hands = &mut path.run.hands;
            if let Some(d) = source {
                for i in order {
                    if !active[i] {
                        continue;
                    }
                    let stream = &d.streams[i];
                    while stream
                        .get(next[i])
                        .is_some_and(|v| v.end + leg[i] <= q + EPS)
                    {
                        next[i] += 1;
                    }
                    let f = stream.get(next[i]).ok_or("drive ended before cut")?;
                    raw[i] = f.power;
                    let until = hands[i].until(rig, incoming.ports[i].lines);
                    end = end.min(f.end + leg[i]).min(q + until.max(0.) + EPS);
                }
            }
            if end <= q {
                return Err("unresolved characteristic width");
            }
            let h = end - q;
            let mut sent = [Beam::default(); 2];
            for i in order {
                if !active[i] {
                    continue;
                }
                if clock {
                    sent[i].clock = hands[i].tick(rig.arm(i), incoming.ports[i].clock, h);
                }
                if source.is_some() {
                    sent[i].lines =
                        hands[i].work(rig, i, q - leg[i], h, raw[i], incoming.ports[i].lines)?;
                    if rig.terminate[i] {
                        let [x, y, _] = sent[i].lines;
                        path.run.account.terminated += h * (x * x + y * y);
                        sent[i].lines[0] = 0.;
                        sent[i].lines[1] = 0.;
                    }
                    if path.run.at_stroke[i].is_none() {
                        let dt = hands[i].stroke.map_or(h, |t| (t + leg[i] - q).clamp(0., h));
                        prefix[i].accrue(incoming.rates, dt);
                        path.run.at_stroke[i] = hands[i].stroke.map(|_| prefix[i]);
                    }
                }
            }
            path.launch(q, h, sent)?;
            q = end;
        }
        for (i, yes) in active.into_iter().enumerate() {
            if yes {
                path.run.log[i].push(path.run.hands[i].local);
            }
        }
    }
    path.finish(source)
}
