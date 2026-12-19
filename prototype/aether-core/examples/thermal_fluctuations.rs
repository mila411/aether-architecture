//! Do the first and subsequent probes reach one receiver without a primer?
//! See ../docs/notes/THERMAL_FLUCTUATIONS.md. Heavy ensembles belong on a CPU runner.
//! Only the Rust standard library and aether-optics are needed for this lab.
#[path = "thermal/medium.rs"]
mod medium;

use aether_optics::{ElasticSheet, HeatBath, ThermalFeedback, ThermalFluctuations};
use medium::{ACTIVE, EDGE, GAIN, PROBE_WORK, WORK, Y};
use std::io::{self, Write};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "thermal_fluctuations [--k K] [--seed S] [--trials N] [--rounds N] \
[--right] [--passive] [--warmup TIME] [--threshold L] [--refine] [--grid] [--two-stage] \
[--work W] [--blank | --omit ROUND | --fresh ROUND] [--invert ROUND] [--primed] [--pause AFTER TIME]";
const SLOTS: usize = 8;
const PERIOD: f64 = 36.;
const DELAY: f64 = 4.;

#[derive(Debug, Clone, Copy)]
struct Experiment {
    k: f64,
    work: f64,
    seed: u64,
    trials: usize,
    rounds: usize,
    right: bool,
    passive: bool,
    two_stage: bool,
    warmup: f64,
    threshold: f64,
    scale: usize,
    dt: f64,
    blank: bool,
    omit: Option<usize>,
    fresh: Option<usize>,
    invert: Option<usize>,
    primed: bool,
    pause: Option<(usize, f64)>,
}

impl Experiment {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut p = Self {
            k: 0.0001,
            work: WORK,
            seed: 1,
            trials: 1,
            rounds: 1,
            right: false,
            passive: false,
            two_stage: false,
            warmup: 0.,
            threshold: 0.18,
            scale: 1,
            dt: 0.08,
            blank: false,
            omit: None,
            fresh: None,
            invert: None,
            primed: false,
            pause: None,
        };
        let mut threshold = None;
        while let Some(name) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("missing value for {name}"))
            };
            match name.as_str() {
                "--work" => p.work = value()?.parse()?,
                "--k" => p.k = value()?.parse()?,
                "--seed" => p.seed = value()?.parse()?,
                "--trials" => p.trials = value()?.parse()?,
                "--rounds" => p.rounds = value()?.parse()?,
                "--right" => p.right = true,
                "--two-stage" => p.two_stage = true,
                "--passive" => p.passive = true,
                "--warmup" => p.warmup = value()?.parse()?,
                "--threshold" => threshold = Some(value()?.parse()?),
                "--grid" => p.scale = 2,
                "--refine" => p.dt *= 0.5,
                "--blank" => p.blank = true,
                "--omit" => p.omit = Some(value()?.parse()?),
                "--fresh" => p.fresh = Some(value()?.parse()?),
                "--invert" => p.invert = Some(value()?.parse()?),
                "--primed" => p.primed = true,
                "--pause" => p.pause = Some((value()?.parse()?, value()?.parse()?)),
                _ => return Err(USAGE.into()),
            }
        }
        p.dt /= p.scale as f64;
        p.threshold = threshold.unwrap_or(if p.scale == 1 { 0.18 } else { 0.16815162 });
        if !(1..=4096).contains(&p.trials)
            || !(1..=4096).contains(&p.rounds)
            || p.seed.checked_add((p.trials - 1) as u64).is_none()
            || !p.k.is_finite()
            || p.k < 0.
            || !p.threshold.is_finite()
            || p.threshold < 0.01
            || p.dt < 0.01 / p.scale as f64
        {
            return Err("bad trial count, seed range, k, threshold or time resolution".into());
        }
        if !p.work.is_finite() || p.work < 0. || (p.primed && p.work == 0.) {
            return Err("response work must be nonnegative and positive for a primer".into());
        }
        if (p.blank && (p.primed || p.omit.is_some() || p.pause.is_some()))
            || p.omit.is_some_and(|i| !(1..=p.rounds).contains(&i))
        {
            return Err("--blank needs a dark sheet, --omit needs an existing round".into());
        }
        if p.fresh
            .is_some_and(|i| p.blank || p.omit.is_some() || !(1..=p.rounds).contains(&i))
        {
            return Err("--fresh needs a sent probe in a complete train".into());
        }
        if p.invert
            .is_some_and(|i| p.blank || p.omit == Some(i) || !(1..=p.rounds).contains(&i))
        {
            return Err("--invert requires an emitted probe".into());
        }
        let elapsed =
            |t: f64| (0.0..=36000.).contains(&t) && (p.ticks(t) as f64 * p.dt - t).abs() < 1e-9;
        if !elapsed(p.warmup)
            || p.pause
                .is_some_and(|(i, t)| !(1..p.rounds).contains(&i) || t <= 0. || !elapsed(t))
        {
            return Err("use whole steps for warmup or a positive pause between rounds".into());
        }
        Ok(p)
    }

    fn ticks(self, time: f64) -> usize {
        (time / self.dt).round() as usize
    }

    fn x(self, x: f64) -> f64 {
        if self.right {
            24. - x
        } else {
            x
        }
    }

    fn polarity(self, round: usize) -> f64 {
        if self.invert == Some(round) {
            -1.
        } else {
            1.
        }
    }

    fn probe_mode(self, round: usize) -> usize {
        // An extra, initially dark component is used exactly once.
        // The old field still evolves and couples to this same sheet.
        if self.fresh == Some(round) {
            3 * SLOTS
        } else {
            3 * ((round - 1) % SLOTS) + 2
        }
    }

    fn run(self, out: &mut dyn Write) -> Result<()> {
        writeln!(out, "{HEADER}")?;
        for trial in 0..self.trials {
            let seed = self.seed + trial as u64;
            // A lone probe and its paired dark control need only one field.
            if self.fresh.is_some() {
                self.trajectory::<{ 3 * SLOTS + 1 }>(seed, out)?;
            } else if (self.rounds == 1 && !self.primed) || self.blank {
                self.trajectory::<1>(seed, out)?;
            } else {
                self.trajectory::<{ 3 * SLOTS }>(seed, out)?;
            }
        }
        Ok(())
    }
}

const HEADER: &str = concat!(
    "seed,k,right,passive,scale,dt,threshold,warmup,primed,round,time,pause,prior_A,prior_B,probe,",
    "residual_A,residual_B,level_A,level_B,first_A,first_B,accepted_A,accepted_B,",
    "input,kinetic,strain,optical,thermal,thermoelastic,to_bath,from_bath,generated,to_motion,",
    "proposals,rejected,exhausted,min_T,max_T,energy_error,two_stage,response_work,fresh_round,invert_round,probe_gain"
);

#[derive(Default)]
struct Detector {
    residual: f64,
    peak: f64,
    first: Option<f64>,
}

impl Detector {
    fn observe(&mut self, level: f64, time: f64, threshold: f64) {
        self.peak = self.peak.max(level);
        if level > threshold && self.first.is_none() {
            self.first = Some(time);
        }
    }
}

impl Experiment {
    fn trajectory<const N: usize>(self, seed: u64, out: &mut dyn Write) -> Result<()> {
        let s = self.scale as f64;
        let units = s * s;
        let law = if self.passive {
            ThermalFeedback::default()
        } else {
            ACTIVE
        };
        let bath = HeatBath {
            surface: 0.002,
            ..Default::default()
        };
        let mut sheet = medium::sheet::<N>(law, self.scale, self.dt, 0.05, bath, self.right)?
            .with_thermal_fluctuations(ThermalFluctuations {
                boltzmann: self.k,
                seed,
            })?;
        if self.two_stage {
            sheet = sheet.with_two_stage_integrator()?;
        }
        let mut input = 0.;
        let mut prior = [false, self.primed];
        for _ in 0..self.ticks(self.warmup) {
            sheet.advance()?;
        }
        for round in 1..=self.rounds {
            // Cease communication during a pause. Keep geometry, heat,
            // optical residues, mode rotation and RNG on the same trajectory.
            let pause = self
                .pause
                .filter(|(i, _)| *i == round - 1)
                .map_or(0., |(_, t)| t);
            if pause > 0. {
                prior = [false; 2];
                for _ in 0..self.ticks(pause) {
                    sheet.advance()?;
                }
            }
            let base = 3 * ((round - 1) % SLOTS);
            let mode = if N == 1 { 0 } else { self.probe_mode(round) };
            for (side, &active) in prior.iter().enumerate() {
                if active {
                    sheet.kick_with_work(base + side, self.work * units, |[x, y]| {
                        medium::traffic(side, self.x(x as f64 / s), y as f64 / s)
                    })?;
                    input += self.work;
                }
            }
            for _ in 0..self.ticks(DELAY) {
                sheet.advance()?;
            }
            let level = |sheet: &ElasticSheet<N>, j: usize| {
                let state = sheet
                    .at([self.x(EDGE as f64) * s, Y[j] * s])
                    .ok_or("receiver outside material")?;
                Ok::<_, &'static str>(state.light_rate[mode].abs() / GAIN)
            };
            let mut stations = [Detector::default(), Detector::default()];
            for (j, st) in stations.iter_mut().enumerate() {
                st.residual = level(&sheet, j)?;
            }
            let send = !self.blank && self.omit != Some(round);
            // Fixed work, so the pre-existing optical velocity can change
            // the required magnitude as well as the received field.
            let mut probe_gain = 0.;
            if send {
                let sign = self.polarity(round);
                probe_gain = sign
                    * sheet.kick_with_work(mode, PROBE_WORK * units, |[x, _]| {
                        sign * medium::probe(self.x(x as f64 / s))
                    })?;
                input += PROBE_WORK;
            }
            for i in 1..=self.ticks(PERIOD - DELAY) {
                sheet.advance()?;
                for (j, st) in stations.iter_mut().enumerate() {
                    st.observe(level(&sheet, j)?, i as f64 * self.dt, self.threshold);
                }
            }
            let b = sheet.balance();
            let f = b.fluctuations;
            let mut low = f64::INFINITY;
            let mut high = f64::NEG_INFINITY;
            let [w, h] = sheet.dimensions();
            for y in 0..h {
                for x in 0..w {
                    let t = 1.
                        + sheet
                            .thermal_node(x, y)
                            .ok_or("missing heat")?
                            .temperature_rise();
                    low = low.min(t);
                    high = high.max(t);
                }
            }
            let received = stations.each_ref().map(|st| st.first.is_some());
            let [a, b_rx] = stations;
            let crossing = |t: Option<f64>| t.map(|v| v.to_string()).unwrap_or_default();
            writeln!(
                out,
                concat!(
                    "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},",
                    "{},{},{},{},{},{},{},{},",
                    "{},{},{},{},{},{},{},{},{},{},",
                    "{},{},{},{},{},{},{},{},{},{},{}"
                ),
                seed,
                self.k,
                self.right as u8,
                self.passive as u8,
                self.scale,
                self.dt,
                self.threshold,
                self.warmup,
                self.primed as u8,
                round,
                sheet.tick() as f64 * self.dt,
                pause,
                prior[0] as u8,
                prior[1] as u8,
                send as u8,
                a.residual,
                b_rx.residual,
                a.peak,
                b_rx.peak,
                crossing(a.first),
                crossing(b_rx.first),
                received[0] as u8,
                received[1] as u8,
                input,
                b.kinetic / units,
                b.strain / units,
                b.optical / units,
                b.thermal / units,
                b.thermoelastic / units,
                b.exchange.to_bath / units,
                b.exchange.from_bath / units,
                b.generated.total() / units,
                f.to_motion / units,
                f.proposals,
                f.rejected,
                f.exhausted,
                low,
                high,
                b.accounted_energy() / units - input,
                self.two_stage as u8,
                self.work,
                self.fresh.unwrap_or(0),
                self.invert.unwrap_or(0),
                probe_gain
            )?;
            // Zero work leaves the detector live but suppresses any
            // response. It cannot change a preceding observation.
            prior = if self.work == 0. {
                [false; 2]
            } else {
                received
            };
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let p = Experiment::parse(std::env::args().skip(1))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    p.run(&mut out)?;
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Result<Experiment> {
        Experiment::parse(args.split_whitespace().map(String::from))
    }

    #[test]
    fn bounds_and_counterfactuals_are_explicit() {
        for bad in [
            "--seed 18446744073709551615 --trials 2",
            "--trials 0",
            "--work 0 --primed",
            "--work -1",
            "--k -1",
            "--k NaN",
            "--threshold inf",
            "--blank --primed",
            "--blank --omit 1",
            "--omit 2",
            "--fresh 0",
            "--fresh 2",
            "--fresh 1 --blank",
            "--fresh 1 --omit 1",
            "--invert 1 --blank",
            "--invert 1 --omit 1",
            "--invert 0",
            "--invert 2",
            "--pause 1 1",
            "--rounds 2 --pause 1 0",
            "--warmup 1.01",
            "--refine --refine --refine --refine",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        let p = parse(
            "--right --grid --refine --trials 2 --rounds 4 --pause 2 72 --omit 3 --two-stage",
        )
        .unwrap();
        assert_eq!(p.dt, 0.02);
        assert_eq!(p.x(3.), 21.);
        assert_eq!(p.x(19.), 5.);
        assert_eq!(p.ticks(PERIOD), 1800);
        assert!(p.two_stage);
    }

    #[test]
    fn only_one_probe_leaves_the_reused_band() {
        let reference = parse("--rounds 32").unwrap();
        let changed = parse("--rounds 32 --fresh 29").unwrap();
        for i in 1..=32 {
            if i == 29 {
                assert_eq!(reference.probe_mode(i), reference.probe_mode(i - SLOTS));
                assert_eq!(changed.probe_mode(i), 3 * SLOTS);
            } else {
                assert_eq!(changed.probe_mode(i), reference.probe_mode(i));
                assert!(changed.probe_mode(i) < 3 * SLOTS);
            }
        }
    }

    #[test]
    fn reversing_a_fresh_pulse_keeps_work_and_abs_level_but_reverses_velocity() {
        let p = parse("--rounds 32 --fresh 29 --invert 29").unwrap();
        assert_eq!(
            [p.polarity(28), p.polarity(29), p.polarity(30)],
            [1., -1., 1.]
        );
        let mut plus =
            ElasticSheet::<1>::uniform(5, 4, aether_optics::Material::REFERENCE, 0.04).unwrap();
        let mut minus = plus.clone();
        let gain = |sheet: &mut ElasticSheet<1>, sign: f64| {
            sign * sheet
                .kick_with_work(0, PROBE_WORK, |[x, _]| sign * medium::probe(x as f64))
                .unwrap()
        };
        let g = gain(&mut plus, 1.);
        assert_eq!(-g, gain(&mut minus, p.polarity(29)));
        for _ in 0..3 {
            plus.advance().unwrap();
            minus.advance().unwrap();
            assert_eq!(plus.balance(), minus.balance());
            let v = plus.at([2., 1.]).unwrap().light_rate[0];
            assert!(v.abs() > 0.);
            assert_eq!(-v, minus.at([2., 1.]).unwrap().light_rate[0]);
        }
    }

    #[test]
    fn a_station_latches_only_its_own_first_strict_crossing() {
        let mut d = Detector::default();
        d.observe(0.18, 1., 0.18);
        assert_eq!(d.first, None);
        d.observe(0.182, 2., 0.18);
        d.observe(0.2, 3., 0.18);
        d.observe(0.1, 4., 0.18);
        assert_eq!(d.first, Some(2.));
        assert_eq!(d.peak, 0.2);
    }
}
