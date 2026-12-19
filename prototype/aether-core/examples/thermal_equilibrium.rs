//! Continuous pulse train sharing its geometry and source profiles with
//! thermal_routing. This measures physical detection, not packet decoding.
//! See ../docs/notes/THERMAL_EQUILIBRIUM.md for the protocol and reproducible controls.
#[path = "thermal/medium.rs"]
mod medium;
use aether_optics::{Balance, ElasticSheet, HeatBath, ThermalFeedback};
use medium::{ACTIVE, CAPACITY, EDGE, GAIN, PROBE_WORK, WORK, Y};
use std::{
    collections::VecDeque,
    error::Error,
    io::{self, Write},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const USAGE: &str = "thermal_equilibrium [--rounds N] [--drive local|A|B|both] \
    [--start A|B|both|cold] [--switch N] [--surface H] [--edge H] [--radiation R] \
    [--work W] [--disturb N W] [--period T] [--threshold L] [--conductivity K] [--slots N] \
    [--idle T] [--last-burst] [--sample T] [--restart N] [--restart-with A|B|both|cold] [--grid] [--refine] [--passive]";

#[derive(Clone, Copy, Debug)]
struct Protocol {
    rounds: usize,
    forced: Option<[bool; 2]>,
    seed: [bool; 2],
    switch: Option<usize>,
    work: f64,
    // One changed workload, with the response and probe rules unchanged.
    disturb: Option<(usize, f64)>,
    period: f64,
    threshold: f64,
    slots: usize,
    conductivity: f64,
    bath: HeatBath,
    law: ThermalFeedback,
    idle: f64,
    last_burst: bool,
    sample: f64,
    restart: usize,
    restart_seed: Option<[bool; 2]>,
    scale: usize,
    dt: f64,
}

impl Default for Protocol {
    fn default() -> Self {
        Self {
            rounds: 8,
            forced: None,
            seed: [false, true],
            switch: None,
            work: WORK,
            disturb: None,
            period: 36.,
            threshold: 0.18,
            slots: 8,
            conductivity: 0.05,
            bath: HeatBath {
                surface: 0.002,
                ..Default::default()
            },
            law: ACTIVE,
            idle: 0.,
            last_burst: false,
            sample: 4.,
            restart: 0,
            restart_seed: None,
            scale: 1,
            dt: 0.08,
        }
    }
}

impl Protocol {
    fn side(s: &str) -> Result<[bool; 2]> {
        match s {
            "A" => Ok([true, false]),
            "B" => Ok([false, true]),
            "both" => Ok([true, true]),
            "cold" => Ok([false, false]),
            _ => Err(USAGE.into()),
        }
    }

    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut p = Self::default();
        let mut refine = false;
        let mut seeded = false;
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("missing value after {flag}"))
            };
            match flag.as_str() {
                "--rounds" => p.rounds = value()?.parse()?,
                "--drive" => {
                    p.forced = match value()?.as_str() {
                        "local" => None,
                        "A" => Some([true, false]),
                        "B" => Some([false, true]),
                        "both" => Some([true, true]),
                        _ => return Err(USAGE.into()),
                    }
                }
                "--start" => {
                    seeded = true;
                    p.seed = Self::side(&value()?)?;
                }
                "--switch" => p.switch = Some(value()?.parse()?),
                "--work" => p.work = value()?.parse()?,
                "--disturb" => p.disturb = Some((value()?.parse()?, value()?.parse()?)),
                "--restart-with" => p.restart_seed = Some(Self::side(&value()?)?),
                "--threshold" => p.threshold = value()?.parse()?,
                "--period" => p.period = value()?.parse()?,
                "--conductivity" => p.conductivity = value()?.parse()?,
                "--surface" => p.bath.surface = value()?.parse()?,
                "--edge" => p.bath.edge = value()?.parse()?,
                "--radiation" => p.bath.radiation = value()?.parse()?,
                "--slots" => p.slots = value()?.parse()?,
                "--last-burst" => p.last_burst = true,
                "--idle" => p.idle = value()?.parse()?,
                "--sample" => p.sample = value()?.parse()?,
                "--restart" => p.restart = value()?.parse()?,
                "--grid" => p.scale = 2,
                "--refine" => refine = true,
                "--passive" => p.law = ThermalFeedback::default(),
                _ => return Err(USAGE.into()),
            }
        }
        p.dt = 0.08 / p.scale as f64 / if refine { 2. } else { 1. };
        if !(1..=4096).contains(&p.rounds) || p.restart > 4096 || !(1..=16).contains(&p.slots) {
            return Err("expected 1..4096 rounds, 0..4096 restarts and 1..16 slots".into());
        }
        if !p.threshold.is_finite() || p.threshold < 0.01 || !p.work.is_finite() || p.work <= 0. {
            return Err("expected positive work and threshold ≥ 0.01".into());
        }
        if let Some((n, work)) = p.disturb {
            if !(1..=p.rounds).contains(&n) || !work.is_finite() || work < 0. {
                return Err("--disturb requires a drive round and nonnegative work".into());
            }
        }
        if p.restart_seed.is_some() && p.restart == 0 {
            return Err("--restart-with needs a restart".into());
        }
        if seeded && p.forced.is_some() {
            return Err("only a local run may have a seed".into());
        }
        if let Some(n) = p.switch {
            if !matches!(p.forced, Some([true, false] | [false, true])) || n == 0 || n >= p.rounds {
                return Err("--switch N needs one forced source and 0 < N < rounds".into());
            }
        }
        if !(6.0..=360.).contains(&p.period)
            || !(0.0..=36000.).contains(&p.idle)
            || !(p.dt..=36000.).contains(&p.sample)
            || (p.restart > 0 && p.idle == 0.)
            || [p.period, p.idle, p.sample]
                .into_iter()
                .any(|v| (p.ticks(v) as f64 * p.dt - v).abs() > 1e-9)
        {
            return Err("use multiples of dt, period 6..360, idle 0..36000 and positive sample. Restart needs idle time".into());
        }
        if p.slots * p.ticks(p.period) < p.ticks(36.) {
            return Err(
                "increase slots until slots × period ≥ 36 to keep active probes distinct".into(),
            );
        }
        if p.last_burst
            && (p.forced.is_none() || p.switch.is_some() || p.period < 36. || p.idle == 0.)
        {
            return Err(
                "--last-burst requires a fixed source, no switch, period ≥ 36 and idle time".into(),
            );
        }
        Ok(p)
    }

    fn ticks(self, duration: f64) -> usize {
        (duration / self.dt).round() as usize
    }
    fn units(self) -> f64 {
        (self.scale * self.scale) as f64
    }
}

struct Train<const N: usize> {
    sheet: ElasticSheet<N>,
    p: Protocol,
    input: f64,
    index: usize,
}

#[derive(Default, Debug)]
struct Detection {
    start: usize,
    mode: usize,
    prior: [bool; 2],
    before: [f64; 2],
    peak: [f64; 2],
    accepted: [bool; 2],
}

const HEADER: &str = concat!(
    "phase,step,time,quiet_time,prior_A,prior_B,level_A,level_B,accepted_A,accepted_B,accepted_count,residual_A,residual_B,",
    "mean_rise,min_rise,max_rise,rise_A,rise_B,element_A,element_B,density_A,density_B,modulus_A,modulus_B,viscosity_A,viscosity_B,",
    "input,generated,export,thermal,thermoelastic,optical,motion,total_input,to_bath,from_bath,stored,energy_error,total_entropy",
);

impl<const N: usize> Train<N> {
    fn new(p: Protocol) -> Result<Self> {
        if p.slots * 3 > N {
            return Err("not enough physical modes".into());
        }
        let sheet = medium::sheet(p.law, p.scale, p.dt, p.conductivity, p.bath, false)?;
        Ok(Self {
            sheet,
            p,
            input: 0.,
            index: 0,
        })
    }

    fn wait(&mut self, steps: usize) -> Result<()> {
        for _ in 0..steps {
            self.sheet.advance()?;
        }
        Ok(())
    }

    fn read(&self, x: f64, y: f64) -> Result<aether_optics::LocalState<N>> {
        let s = self.p.scale as f64;
        self.sheet
            .at([x * s, y * s])
            .ok_or_else(|| "observation point outside material".into())
    }

    // The transmitter does not inspect any temperature or receiver state.
    // Give a workload in each responding region its own physical field.
    // Each set of three modes is reused only after a complete slot cycle.
    fn launch(&mut self, start: usize, prior: [bool; 2]) -> Result<Detection> {
        let work = match self.p.disturb {
            Some((n, w)) if self.index + 1 == n => w,
            _ => self.p.work,
        };
        // A zero perturbation skips the response burst for this job only.
        let prior = if work == 0. { [false; 2] } else { prior };
        let s = self.p.scale as f64;
        let base = 3 * (self.index % self.p.slots);
        for (j, &active) in prior.iter().enumerate() {
            if active {
                self.sheet
                    .kick_with_work(base + j, work * self.p.units(), |[x, y]| {
                        medium::traffic(j, x as f64 / s, y as f64 / s)
                    })?;
                self.input += work;
            }
        }
        self.index += 1;
        Ok(Detection {
            prior,
            start,
            mode: base + 2,
            ..Default::default()
        })
    }

    fn probe(&mut self, d: &mut Detection) -> Result<()> {
        let s = self.p.scale as f64;
        for (j, v) in d.before.iter_mut().enumerate() {
            *v = self.read(EDGE as f64, Y[j])?.light_rate[d.mode].abs() / GAIN;
        }
        self.sheet
            .kick_with_work(d.mode, PROBE_WORK * self.p.units(), |[x, _]| {
                medium::probe(x as f64 / s)
            })?;
        self.input += PROBE_WORK;
        Ok(())
    }

    // Keep the 32-unit observation window even when jobs overlap. A
    // response can power the next launch only after its window closes.
    // Each side follows its own preceding decision with this causal lag.
    fn stream(&mut self, out: &mut dyn Write, rounds: usize, restart: bool) -> Result<()> {
        if rounds == 0 {
            return Ok(());
        }
        let p = self.p;
        let period = p.ticks(p.period);
        let delay = p.ticks(4.);
        let end = p.ticks(36.);
        let lag = end.div_ceil(period);
        let phase = if restart { "restart" } else { "drive" };
        let seed = if restart {
            p.restart_seed.unwrap_or([false; 2])
        } else {
            p.seed
        };
        let mut ready = vec![seed; lag];
        let mut active: VecDeque<Detection> = VecDeque::with_capacity(lag);
        let mut prev = self.snapshot();
        let mut completed = 0;
        for t in 0..(rounds - 1) * period + end.max(period) {
            let i = t / period;
            if i < rounds && t % period == 0 {
                let mut senders = ready[i % lag];
                if !restart {
                    if let Some(mut fixed) = p.forced {
                        if p.switch.is_some_and(|n| i >= n) {
                            fixed.reverse();
                        }
                        senders = fixed;
                    }
                }
                active.push_back(self.launch(t, senders)?);
            }
            if i < rounds && t % period == delay {
                self.probe(active.back_mut().ok_or("missing source")?)?;
            }
            self.sheet.advance()?;
            let now = t + 1;
            if active
                .front()
                .is_some_and(|d| now > d.start + delay && now <= d.start + end)
            {
                for (j, y) in Y.into_iter().enumerate() {
                    let rates = self.read(EDGE as f64, y)?.light_rate;
                    for d in &mut active {
                        if now > d.start + delay {
                            d.peak[j] = d.peak[j].max(rates[d.mode].abs() / GAIN);
                        }
                    }
                }
            }
            if active
                .front()
                .is_some_and(|d| now == d.start + end.max(period))
            {
                let mut d = active.pop_front().ok_or("missing detection")?;
                d.accepted = d.peak.map(|v| v > p.threshold);
                ready[completed % lag] = d.accepted;
                completed += 1;
                self.report(out, phase, completed, 0., Some(&d), prev)?;
                prev = self.snapshot();
            }
        }
        if completed != rounds || !active.is_empty() {
            return Err("unobserved pulses".into());
        }
        Ok(())
    }

    // Compare successive periods at the same phase, after the detector
    // window and any additional inter-arrival time. Sample motion and
    // temperature even when no optical source or receiver is present.
    fn report(
        &self,
        out: &mut dyn Write,
        phase: &str,
        step: usize,
        quiet_time: f64,
        detection: Option<&Detection>,
        previous: (f64, Balance),
    ) -> Result<()> {
        let s = self.p.scale as f64;
        let units = self.p.units();
        let [width, height] = self.sheet.dimensions();
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for y in 0..height {
            for x in 0..width {
                let rise = self.sheet.thermal_node(x, y).unwrap().temperature_rise();
                lo = lo.min(rise);
                hi = hi.max(rise);
            }
        }
        let [a, b] = [self.read(10., Y[0])?, self.read(10., Y[1])?];
        let now = self.sheet.balance();
        let (prior_input, prev) = previous;
        let time = self.p.dt * self.sheet.tick() as f64;
        write!(out, "{phase},{step},{time:.5},{quiet_time:.5},")?;
        if let Some(d) = detection {
            write!(
                out,
                "{},{},{:.10},{:.10},{},{},{},{:.10},{:.10}",
                d.prior[0],
                d.prior[1],
                d.peak[0],
                d.peak[1],
                d.accepted[0],
                d.accepted[1],
                d.accepted.iter().filter(|&&x| x).count(),
                d.before[0],
                d.before[1]
            )?;
        } else {
            // A workload without a job and a silent interval both have no detection.
            write!(out, ",,,,,,,,")?;
        }
        for number in [
            now.thermal / (24. * 14. * CAPACITY * units),
            lo,
            hi,
            a.temperature_rise,
            b.temperature_rise,
            a.element_temperature_rise,
            b.element_temperature_rise,
            a.material.density(),
            b.material.density(),
            a.material.shear_modulus(),
            b.material.shear_modulus(),
            a.dissipation.optical_viscosity / s,
            b.dissipation.optical_viscosity / s,
            self.input - prior_input,
            (now.generated.total() - prev.generated.total()) / units,
            (now.exchange.net() - prev.exchange.net()) / units,
            now.thermal / units,
            now.thermoelastic / units,
            now.optical / units,
            (now.kinetic + now.strain) / units,
            self.input,
            now.exchange.to_bath / units,
            now.exchange.from_bath / units,
            now.energy() / units,
            now.accounted_energy() / (self.input * units) - 1.,
            now.total_entropy_change() / units,
        ] {
            if !number.is_finite() {
                return Err("non-finite measurement".into());
            }
            write!(out, ",{number:.12e}")?;
        }
        writeln!(out)?;
        Ok(())
    }

    fn snapshot(&self) -> (f64, Balance) {
        (self.input, self.sheet.balance())
    }

    fn run(&mut self, out: &mut dyn Write) -> Result<()> {
        writeln!(out, "{HEADER}")?;
        self.stream(out, self.p.rounds, false)?;
        // An optional final workload with no subsequent job allows the
        // user to observe the first instant after switching off the source,
        // including heat still generated as the last packet dissipates.
        if self.p.last_burst {
            let snap = self.snapshot();
            self.launch(0, self.p.forced.ok_or("expected fixed source")?)?;
            self.report(out, "cut", 0, 0., None, snap)?;
        }
        let end = self.p.ticks(self.p.idle);
        let mut elapsed = 0;
        let mut sample = 0;
        while elapsed < end {
            let snap = self.snapshot();
            let steps = self.p.ticks(self.p.sample).min(end - elapsed);
            self.wait(steps)?;
            elapsed += steps;
            sample += 1;
            self.report(out, "idle", sample, elapsed as f64 * self.p.dt, None, snap)?;
        }
        // By default only the job source restarts. An explicitly requested
        // local burst tests whether the same material can start up again.
        self.stream(out, self.p.restart, true)
    }
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1);
    if std::env::args().nth(1).as_deref() == Some("--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let p = Protocol::parse(args)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    match p.slots {
        1..=4 => Train::<12>::new(p)?.run(&mut out)?,
        5..=8 => Train::<24>::new(p)?.run(&mut out)?,
        _ => Train::<48>::new(p)?.run(&mut out)?,
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Protocol> {
        Protocol::parse(s.split_whitespace().map(str::to_owned))
    }

    fn run<const N: usize>(args: &str) -> Result<String> {
        let mut output = Vec::new();
        Train::<N>::new(parse(args)?)?.run(&mut output)?;
        let csv = String::from_utf8(output)?;
        assert!(csv
            .lines()
            .all(|line| line.split(',').count() == HEADER.split(',').count()));
        Ok(csv)
    }

    fn field<'a>(row: &'a str, key: &str) -> &'a str {
        let i = HEADER.split(',').position(|v| v == key).unwrap();
        row.split(',').nth(i).unwrap()
    }

    #[test]
    fn overlapping_jobs_keep_the_observation_window_and_causal_delay() -> Result<()> {
        let csv = run::<6>("--rounds 3 --period 18 --slots 2")?;
        let rows: Vec<_> = csv.lines().skip(1).collect();
        assert_eq!(rows.len(), 3);
        assert_eq!(field(rows[0], "time"), "36.00000");
        assert_eq!(field(rows[2], "time"), "72.00000");
        assert_eq!(field(rows[0], "accepted_A"), "true");
        assert_eq!(field(rows[1], "prior_A"), "false");
        for side in ["A", "B"] {
            assert_eq!(
                field(rows[2], &format!("prior_{side}")),
                field(rows[0], &format!("accepted_{side}"))
            );
        }
        // All three sources have fired by the penultimate record.
        assert_eq!(field(rows[2], "input").parse::<f64>()?, 0.);
        let total = field(rows[2], "total_input").parse::<f64>()?;
        assert!((total - 3. * (WORK + PROBE_WORK)).abs() < 1e-12);
        assert!(field(rows[2], "residual_A").parse::<f64>()? > 0.);
        Ok(())
    }

    #[test]
    fn cooling_uses_the_live_field_and_restart_has_no_preselected_worker() -> Result<()> {
        let csv = run::<3>(
            "--drive B --slots 1 --rounds 1 --last-burst --idle 0.56 --sample 0.24 --restart 1",
        )?;
        let rows: Vec<_> = csv.lines().skip(1).collect();
        assert_eq!(rows.len(), 6);
        assert_eq!(field(rows[1], "phase"), "cut");
        assert_eq!(field(rows[1], "time"), field(rows[0], "time"));
        assert_eq!(field(rows[1], "input").parse::<f64>()?, WORK);
        assert_eq!(field(rows[1], "rise_B"), field(rows[0], "rise_B"));
        for row in &rows[2..5] {
            assert_eq!(field(row, "phase"), "idle");
            assert_eq!(field(row, "input").parse::<f64>()?, 0.);
            assert_eq!(field(row, "accepted_count"), "");
            assert!(field(row, "generated").parse::<f64>()? > 0.);
            assert!(field(row, "export").parse::<f64>()? > 0.);
        }
        assert!(
            field(rows[4], "rise_B").parse::<f64>()? > field(rows[1], "rise_B").parse::<f64>()?
        );
        assert_eq!(field(rows[4], "quiet_time"), "0.56000");
        assert_eq!(field(rows[5], "phase"), "restart");
        assert_eq!(field(rows[5], "prior_A"), "false");
        assert_eq!(field(rows[5], "prior_B"), "false");
        assert_eq!(field(rows[5], "input").parse::<f64>()?, PROBE_WORK);
        Ok(())
    }

    #[test]
    fn only_the_named_burst_changes_its_work() -> Result<()> {
        for work in [0., 0.48] {
            let p = parse(&format!("--rounds 3 --slots 1 --disturb 2 {work}"))?;
            let mut train = Train::<3>::new(p)?;
            for w in [WORK, work, WORK, WORK] {
                let old = train.input;
                let burst = train.launch(0, [true, false])?;
                assert_eq!(burst.prior, [w > 0., false]);
                assert!((train.input - old - w).abs() < 1e-12);
                assert!((train.sheet.balance().energy() - train.input).abs() < 1e-12);
            }
        }
        Ok(())
    }

    #[test]
    fn reject_overlapping_modes_and_inconsistent_protocols() {
        for s in [
            "--restart-with B",
            "--disturb 0 0.2",
            "--disturb 9 0.2",
            "--disturb 1 NaN",
            "--period 12 --slots 2",
            "--slots 0",
            "--period 18.01",
            "--threshold NaN",
            "--drive A --start both",
            "--drive both --switch 3",
            "--switch 1",
            "--drive B --switch 8",
            "--last-burst --idle 1.6",
            "--drive A --last-burst",
            "--drive A --period 24 --last-burst --idle 16",
            "--restart 1",
            "--work 0",
            "--idle -2",
        ] {
            assert!(parse(s).is_err(), "{s}");
        }
        for s in [
            "--surface NaN",
            "--conductivity -1",
            "--edge -0.5",
            "--radiation inf",
        ] {
            assert!(run::<3>(&format!("--slots 1 {s}")).is_err());
        }
    }
}
