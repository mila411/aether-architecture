//! A passive instrument at the moving point between two particles.
//! The dispatcher can take any available pair. There is no global
//! minimum-time test, common time step, or simultaneous end surface.
use super::{
    elastic, hand, harbour, law, marks, num, periods, Check, Dials, Law, AMPLITUDE, COLUMNS,
};
use aether_sea::{
    measure::Reading,
    prepare,
    strand::{Cadence, Meeting, Order, Run, Strand},
};
use std::f64::consts::TAU;

mod clocks;
pub(super) use clocks::{experiment as clocks, waits};

const WIDTH: f64 = 8.;
const STOP: f64 = 2.0;

#[derive(Clone, Copy)]
struct Trial {
    n: usize,
    ticks: usize,
    schedule: Option<u64>,
    order: Order,
    relay: Option<bool>,
    spacing: Option<u64>,
    wind: f64,
    observer: f64,
    sound: f64,
    amplitude: f64,
    mode: usize,
    law: Law,
    stop: f64,
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            n: 32,
            ticks: 256,
            schedule: Some(211),
            order: Order::Front,
            relay: None,
            spacing: Some(73),
            wind: 0.4,
            observer: 0.,
            sound: 0.,
            amplitude: AMPLITUDE,
            mode: 1,
            law: elastic(),
            stop: STOP,
        }
    }
}

#[derive(Default)]
struct Log {
    trace: Vec<Reading>,
    events: usize,
    backwards: usize,
    simultaneous_error: f64,
    spread: f64,
    max_strain: f64,
    momentum_error: f64,
    heat: f64,
}

// This apparatus only reads meetings. The time integrator has no
// access to the instrument, elapsed durations or stopping criterion.
struct Probe {
    initial: f64,
    speed: f64,
    circumference: f64,
    turns: f64,
    log: Log,
}
impl Probe {
    fn see(&mut self, event: Meeting, age: f64) -> aether_sea::Result {
        let distance =
            (self.initial + self.speed * age - event.left).rem_euclid(self.circumference);
        if distance >= event.length {
            return Ok(());
        }
        let [a, b] = event.state;
        let sample = |i: usize| a.n[i] + distance / event.length * (b.n[i] - a.n[i]);
        let point = Reading {
            clock: [sample(0), sample(1)],
            tilt: sample(2),
            light: sample(3),
        };
        if let Some(last) = self.log.trace.last() {
            let [x, y] = last.clock;
            let [a, b] = point.clock;
            let (dot, cross) = (x * a + y * b, x * b - y * a);
            if !(dot > 0. && cross > 0.) {
                return Err("probe lost its local hand");
            }
            self.turns += cross.atan2(dot) / TAU;
        }
        self.log.trace.push(point);
        Ok(())
    }
}

impl Trial {
    fn lengths(self) -> Vec<f64> {
        let mut seed = self.spacing;
        let mut v = (0..self.n)
            .map(|_| seed.as_mut().map_or(1., |s| 1. + 0.46 * prepare::draw(s)))
            .collect::<Vec<_>>();
        let scale = WIDTH / v.iter().sum::<f64>();
        for l in &mut v {
            *l *= scale;
        }
        v
    }

    fn prepare(self, sign: f64, lengths: &[f64]) -> Check<Strand> {
        let base = hand(self.law);
        let cadence = Cadence {
            max: 1. / self.ticks as f64,
            seed: self.schedule,
        };
        let mut ring = Strand::new(self.law, 3., lengths, cadence, |x| {
            (self.wind + self.sound * (TAU * x / WIDTH).sin(), base)
        })?;
        let k = TAU * self.mode as f64 / ring.circumference();
        let c = self.law.shear.map_or(self.law.light, |s| s.speed());
        ring.excite(|x| {
            let (s, q) = (k * (x - 0.37 * lengths[0])).sin_cos();
            (self.amplitude * q, sign * c * k * self.amplitude * s)
        })?;
        Ok(ring)
    }
    fn launch(self, sign: f64) -> Check<Log> {
        self.inspect(sign, |_, _, _| {})
    }

    fn inspect(self, sign: f64, mut snapshot: impl FnMut(&Probe, &Strand, &[f64])) -> Check<Log> {
        let lengths = self.lengths();
        let ring = self.prepare(sign, &lengths)?;
        let mut probe = self.probe(&ring, lengths[0])?;
        if let Some(reverse) = self.relay {
            if self.observer != 0. {
                return Err("relay aperture must be stationary".into());
            }
            ring.listen(probe.initial, reverse, 25_000, |event| {
                probe.see(event, 0.)?;
                Ok(probe.turns >= self.stop)
            })?;
            return Ok(probe.log);
        }
        let initial = ring.momentum();
        let mut run = Run::new(ring, self.order);
        self.follow(&mut run, &mut probe, &lengths, &mut snapshot)?;
        probe.log.momentum_error = run.ring().momentum() - initial;
        Ok(probe.log)
    }

    fn probe(self, ring: &Strand, length: f64) -> Check<Probe> {
        let mut probe = Probe {
            initial: 0.37 * length,
            speed: self.observer,
            circumference: ring.circumference(),
            turns: 0.,
            log: Log::default(),
        };
        // Anchor every record at launch, independent of the first pair
        // selected by the dispatcher. Only this initial slice is shared.
        let first = [0, 1].map(|i| ring.particle(i).unwrap().2);
        probe.see(
            Meeting {
                edge: 0,
                left: 0.,
                length,
                state: first,
                elapsed: [0.; 2],
                heat: 0.,
            },
            0.,
        )?;
        Ok(probe)
    }

    fn follow(
        self,
        run: &mut Run,
        probe: &mut Probe,
        lengths: &[f64],
        snapshot: &mut impl FnMut(&Probe, &Strand, &[f64]),
    ) -> Check {
        let n = self.n;
        // Audit only. Sum flight durations independently on each
        // participant, after commit. These are not scheduler inputs.
        let mut ages = vec![0.; n];
        let mut last = 0.;
        snapshot(probe, run.ring(), &ages);
        while probe.turns < self.stop {
            if probe.log.events >= n * self.ticks * 70 {
                return Err("no further local observations".into());
            }
            let event = run.advance()?;
            let i = event.edge;
            let j = (i + 1) % n;
            ages[i] += event.elapsed[0];
            ages[j] += event.elapsed[1];
            let log = &mut probe.log;
            log.events += 1;
            log.backwards += usize::from(ages[i] < last);
            last = ages[i];
            log.simultaneous_error = log.simultaneous_error.max((ages[i] - ages[j]).abs());
            log.max_strain = log.max_strain.max((event.length / lengths[i] - 1.).abs());
            log.heat += event.heat;
            let count = log.trace.len();
            probe.see(event, ages[i])?;
            if probe.log.trace.len() != count {
                snapshot(probe, run.ring(), &ages);
            }
        }
        probe.log.spread = ages.iter().copied().fold(0., f64::max)
            - ages.iter().copied().fold(f64::INFINITY, f64::min);
        Ok(())
    }
    fn record(self) -> Check<(Dials, Log)> {
        let mut f = self.launch(1.)?;
        let b = self.launch(-1.)?;
        Ok((
            Dials {
                a: std::mem::take(&mut f.trace),
                b: b.trace,
            },
            f,
        ))
    }

    fn row(self, name: &str) -> Check {
        let (d, log) = self.record()?;
        let expected = (self.wind - self.observer) / elastic().light;
        let seed = |s: Option<u64>| s.map_or_else(|| "even".to_owned(), |v| v.to_string());
        println!(
            "{name},{},{},{},{},{},{},{},{},{},{},{},{},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
            self.n,
            self.ticks,
            self.mode,
            seed(self.spacing),
            seed(self.schedule),
            self.wind,
            self.observer,
            self.sound,
            self.amplitude,
            marks(&d),
            expected,
            num(periods(&d)[2].map(|v| v - expected)),
            log.max_strain,
            log.heat,
            log.momentum_error,
            log.simultaneous_error,
            log.spread
        );
        Ok(())
    }
}

fn linear_memory() -> Law {
    let mut k = law();
    k.coupling = 0.;
    k.opacity = 0.;
    k.shear.as_mut().unwrap().thinning = None;
    k
}

pub(super) fn free() -> Check {
    println!("case,n,ticks,mode,spacing,schedule,wind,observer,sound,amplitude,{COLUMNS},elastic_limit,minus_limit,max_strain,heat,momentum_error,meeting_error,age_spread");
    let base = Trial::default();
    for n in [16, 32, 64, 128] {
        let t = Trial { n, ..base };
        for wind in [-0.4, 0., 0.4] {
            Trial { wind, ..t }.row("irregular")?;
        }
        Trial { spacing: None, ..t }.row("equal_lengths")?;
        Trial { mode: 5, ..t }.row("short")?;
        Trial {
            wind: 0.,
            observer: -0.4,
            ..t
        }
        .row("relabel")?;
        Trial { observer: 0.4, ..t }.row("riding")?;
    }
    for n in [32, 64] {
        let t = Trial { n, ..base };
        Trial { amplitude: 0., ..t }.row("dark")?;
        Trial {
            amplitude: 0.05,
            ..t
        }
        .row("pressure")?;
        Trial { sound: 0.08, ..t }.row("compression")?;
        Trial {
            law: linear_memory(),
            ..t
        }
        .row("memory")?;
        Trial { law: law(), ..t }.row("joint")?;
    }
    Ok(())
}

pub(super) fn order() -> Check {
    println!("case,ticks,sample_count,events,regressions,age_spread,meeting_error,raw_equal,compared,changed,max_bins,{COLUMNS},minus_reference");
    let t = Trial {
        ticks: 64,
        ..Trial::default()
    };
    let (baseline, _) = t.record()?;
    let at = |d: &Dials| d.expose(1e-10, 64, 112);
    let reference = at(&baseline)?;
    for (name, run) in [
        ("front", t),
        (
            "back",
            Trial {
                order: Order::Back,
                ..t
            },
        ),
        (
            "shuffled",
            Trial {
                order: Order::Any(37),
                ..t
            },
        ),
        (
            "other_schedule",
            Trial {
                schedule: Some(37),
                ..t
            },
        ),
        (
            "equal_intervals",
            Trial {
                schedule: None,
                ..t
            },
        ),
        ("half", Trial { ticks: 128, ..t }),
        ("quarter", Trial { ticks: 256, ..t }),
        ("eighth", Trial { ticks: 512, ..t }),
        (
            "other_lengths",
            Trial {
                spacing: Some(37),
                ..t
            },
        ),
        (
            "moving_observer",
            Trial {
                wind: 0.,
                observer: -0.4,
                ..t
            },
        ),
    ] {
        let (d, log) = run.record()?;
        let same = d.a == baseline.a && d.b == baseline.b;
        let diff = reference.compare(&at(&d)?)?;
        let gap = periods(&d)[2]
            .zip(periods(&baseline)[2])
            .map(|(x, y)| x - y);
        println!(
            "{name},{},{},{},{},{:.10e},{:.10e},{same},{},{},{},{},{}",
            run.ticks,
            d.a.len(),
            log.events,
            log.backwards,
            log.spread,
            log.simultaneous_error,
            diff.compared,
            diff.differing,
            diff.maximum,
            marks(&d),
            num(gap)
        );
    }
    Ok(())
}

pub(super) fn trace(args: &[&str]) -> Check {
    let wind = args.first().map_or(Ok(0.4), |s| s.parse())?;
    if !(-0.5..=0.5).contains(&wind) {
        return Err("expected |wind| <= 0.5".into());
    }
    let t = Trial {
        wind,
        ticks: 64,
        ..Trial::default()
    };
    harbour::print_dials(&t.record()?.0)
}

pub(super) fn recurrence() -> Check {
    use super::smooth::{Medium, Mode};
    use aether_sea::instruments::crossings;
    println!("law,solver,n,launch,crossing,local_turn,interval,delta_continuous");
    for (name, medium, k) in [
        ("elastic", Medium::Elastic, Some(elastic())),
        ("memory", Medium::Memory, Some(linear_memory())),
        ("preloaded", Medium::Preloaded, None),
    ] {
        let mode = Mode {
            medium,
            wind: 0.4,
            observer: 0.,
            harmonic: 1,
        };
        let reference = mode.record(2048, false);
        let emit = |solver: &str, n: usize, d: &Dials| -> Check {
            for (launch, trace, exact) in
                [("plus", &d.a, &reference.a), ("minus", &d.b, &reference.b)]
            {
                let read = |t: &[Reading]| crossings(t, super::FLOOR, t.len());
                let expected = read(exact)?;
                let mut prev = None;
                for (i, x) in read(trace)?.into_iter().enumerate() {
                    println!(
                        "{name},{solver},{n},{launch},{},{x:.10e},{},{}",
                        i + 1,
                        num(prev.map(|p| x - p)),
                        num(expected.get(i).map(|y| x - y))
                    );
                    prev = Some(x);
                }
            }
            Ok(())
        };
        emit("smooth", 0, &reference)?;
        if let Some(law) = k {
            for n in [16, 32, 64, 128] {
                let t = Trial {
                    n,
                    law,
                    stop: 4.,
                    ..Trial::default()
                };
                emit("strand", n, &t.record()?.0)?;
            }
        }
    }
    Ok(())
}

// A new material partition and new encounter intervals for every seed.
// Keep all three wind signs on the same realization within a row.
pub(super) fn ensemble() -> Check {
    println!("n,ticks,spacing,schedule,minus,still,plus,odd,even,odd_error");
    for n in [16, 32, 64] {
        for seed in [17, 37, 73, 101, 211, 313, 421, 503] {
            let schedule = seed * 13 + 1;
            let t = Trial {
                n,
                ticks: 2 * n,
                spacing: Some(seed),
                schedule: Some(schedule),
                ..Trial::default()
            };
            let at = |wind| -> Check<f64> {
                periods(&Trial { wind, ..t }.record()?.0)[2]
                    .ok_or_else(|| "missing interval in ensemble".into())
            };
            let (a, b, c) = (at(-0.4)?, at(0.)?, at(0.4)?);
            let odd = 0.5 * (c - a);
            let even = 0.5 * (c + a);
            println!("{n},{},{seed},{schedule},{a:.10e},{b:.10e},{c:.10e},{odd:.10e},{even:.10e},{:.10e}",
              t.ticks,odd-0.4/elastic().light);
        }
    }
    Ok(())
}

pub(super) fn balance() -> Check {
    println!("law,cadence,ticks,order,cut,events,start,end,heat,residual,momentum_error,age_spread,mixed_residual");
    for (name, law) in [("elastic", elastic()), ("memory", linear_memory())] {
        for schedule in [None, Some(211)] {
            for ticks in [64, 128, 256, 512] {
                let t = Trial {
                    ticks,
                    amplitude: 0.05,
                    sound: 0.08,
                    schedule,
                    law,
                    ..Trial::default()
                };
                let ring = t.prepare(1., &t.lengths())?;
                for order in [Order::Front, Order::Back] {
                    let a = ring.audit(4., 500_000, order)?;
                    let label = if schedule.is_some() { "local" } else { "even" };
                    println!("{name},{label},{ticks},{order:?},4,{},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e}",
                        a.events,a.start,a.end,a.heat,a.residual(),a.momentum_change,a.age_spread,a.mixed_residual);
                }
            }
        }
    }
    Ok(())
}

pub(super) fn relays() -> Check {
    println!("law,n,ticks,wind,spawn,plus_samples,minus_samples,raw_equal,changed,{COLUMNS}");
    for (name, k) in [("elastic", elastic()), ("memory", linear_memory())] {
        for wind in [-0.4, 0., 0.4] {
            let t = Trial {
                law: k,
                n: 8,
                ticks: 32,
                wind,
                ..Trial::default()
            };
            let (direct, _) = t.record()?;
            for reverse in [false, true] {
                let (actual, _) = Trial {
                    relay: Some(reverse),
                    ..t
                }
                .record()?;
                let label = if reverse { "reverse" } else { "forward" };
                let same = actual.a == direct.a && actual.b == direct.b;
                let compare = direct
                    .expose(1e-10, 64, 112)?
                    .compare(&actual.expose(1e-10, 64, 112)?)?;
                println!(
                    "{name},{},{},{wind},{label},{},{},{same},{},{}",
                    t.n,
                    t.ticks,
                    actual.a.len(),
                    actual.b.len(),
                    compare.differing,
                    marks(&actual)
                );
            }
        }
    }
    Ok(())
}

// This is an asynchronous cut through the *actual* run. Each particle
// was last touched at a different encounter, not at a common movie time.
pub(super) fn grains() -> Check {
    println!("frame,turn,events,aperture,reading,grain,position,speed,age,light");
    let t = Trial {
        ticks: 64,
        sound: 0.08,
        ..Trial::default()
    };
    let mut frame = 0;
    t.inspect(1., |p, ring, ages| {
        if p.turns < frame as f64 / 32. {
            return;
        }
        for (i, age) in ages.iter().enumerate() {
            let (x, v, c) = ring.particle(i).unwrap();
            println!(
                "{frame},{:.10e},{},{:.10e},{:.10e},{i},{:.10e},{v:.10e},{age:.10e},{:.10e}",
                p.turns,
                p.log.events,
                p.initial,
                p.log.trace.last().unwrap().light,
                x.rem_euclid(ring.circumference()),
                c.n[3]
            );
        }
        frame += 1;
    })?;
    Ok(())
}

pub(super) fn signals() -> Check {
    use super::smooth::{Medium, Mode};
    use aether_sea::instruments::{local_samples, Sensor};
    println!("law,solver,turn,plus,minus");
    let print = |name: &str, solver: &str, d: &Dials| -> Check {
        println!(
            "{name},{solver},0,{:.10e},{:.10e}",
            d.a[0].light, d.b[0].light
        );
        let read = |t: &[Reading]| local_samples(t, Sensor::Optical, 1e-14, 128, 512);
        for (i, (a, b)) in read(&d.a)?.iter().zip(read(&d.b)?).enumerate() {
            println!(
                "{name},{solver},{:.8},{:.10e},{:.10e}",
                (i + 1) as f64 / 128.,
                a[1] as f64 * 1e-14,
                b[1] as f64 * 1e-14
            );
        }
        Ok(())
    };
    for (name, medium, k) in [
        ("elastic", Medium::Elastic, Some(elastic())),
        ("memory", Medium::Memory, Some(linear_memory())),
        ("preloaded", Medium::Preloaded, None),
    ] {
        let mode = Mode {
            medium,
            wind: 0.4,
            observer: 0.,
            harmonic: 1,
        };
        for i in 0..=512 {
            let turn = i as f64 / 128.;
            let at = |sign| mode.point(sign, TAU * turn).light;
            println!("{name},smooth,{turn:.8},{:.10e},{:.10e}", at(1.), at(-1.));
        }
        if let Some(law) = k {
            let t = Trial {
                n: 64,
                law,
                stop: 4.,
                ..Trial::default()
            };
            print(name, "strand", &t.record()?.0)?;
        }
    }
    Ok(())
}
