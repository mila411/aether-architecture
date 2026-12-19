//! Matched receiver observations. The driven fields, geometry, temperature
//! and random stress draws are shared by all three weak test fields.
use super::flow::{Result, Sheet, Train, MODES};
use super::medium::{self, EDGE, GAIN, PROBE_WORK, Y};
use aether_optics::{ElasticSheet, LightDrag, LightProbes, ProbeReading};
use std::io::Write;

const DELAY: f64 = 4.;
const WINDOW: f64 = 32.;
const LAWS: [&str; 3] = ["none", "half", "full"];

fn observe<const N: usize>(
    train: Train,
    sheet: &mut ElasticSheet<N>,
    native: bool,
    mut record: impl FnMut(f64, usize, ProbeReading<3>, Option<f64>) -> Result<()>,
) -> Result<()> {
    let s = train.scale as f64;
    let profile = |[x, _]: [usize; 2]| medium::probe(train.x(x as f64 / s));
    let work = PROBE_WORK * s * s;
    let mut probes = LightProbes::launch(
        sheet,
        [LightDrag::NONE, LightDrag::new(0.5)?, LightDrag::FULL],
        work,
        profile,
    )?;
    // This optional real emission changes the common background slightly.
    // Slot MODES is fresh. Never compare a new pulse with a reused mode.
    if native {
        sheet.kick_with_work(MODES, work, profile)?;
    }
    for i in 1..=train.ticks(WINDOW)? {
        probes.advance(sheet)?;
        for (side, y) in Y.into_iter().enumerate() {
            let at = [train.x(EDGE as f64) * s, y * s];
            let reading = probes.at(sheet, at).ok_or("station outside material")?;
            let actual = if native {
                Some(sheet.at(at).ok_or("missing native station")?.light_rate[MODES] / GAIN)
            } else {
                None
            };
            record(i as f64 * train.dt, side, reading, actual)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub enum Test {
    Pulse { native: bool },
    Exchange { attached: bool },
}

// Matched transmitting and receiving profiles at the same two apertures.
// The rate inner product uses the same nodal masses as launch_profiles.
// Each port has unit mass norm, independently of local density and grid.
fn apertures<const N: usize>(
    train: Train,
    sheet: &ElasticSheet<N>,
    node: [usize; 2],
    attached: bool,
) -> [f64; 2] {
    let p = if attached {
        node.map(|i| i as f64)
    } else {
        sheet.node_position(node[0], node[1]).expect("mesh node")
    };
    let [x, y] = p.map(|z| z / train.scale as f64);
    let dx = train.x(x) - 10.;
    Y.map(|center| {
        (1. - 0.25 * (dx * dx + (y - center).powi(2)))
            .max(0.)
            .powi(2)
    })
}

fn exchange<const N: usize>(
    train: Train,
    sheet: &mut ElasticSheet<N>,
    delay: f64,
    attached: bool,
    out: &mut dyn Write,
) -> Result<()> {
    let mut light = LightProbes::launch_profiles(
        sheet,
        [
            LightDrag::NONE,
            LightDrag::NONE,
            LightDrag::FULL,
            LightDrag::FULL,
        ],
        0.5,
        |node| {
            let [a, b] = apertures(train, sheet, node, attached);
            [a, b, a, b]
        },
    )?;
    let [width, height] = sheet.dimensions();
    for i in 1..=train.ticks(12.)? {
        light.advance(sheet)?;
        let mut norm = [0.; 2];
        let mut response = [0.; 4];
        for y in 0..height {
            for x in 0..width {
                let [a, b] = apertures(train, sheet, [x, y], attached);
                if a == 0. && b == 0. {
                    continue;
                }
                let mass = sheet.node_mass(x, y).ok_or("missing nodal mass")?;
                let r = light
                    .node_rate(sheet, x, y)
                    .ok_or("missing receiver field")?;
                for (j, weight) in [b, a].into_iter().enumerate() {
                    norm[j] += mass * weight * weight;
                    for m in [j, j + 2] {
                        response[m] += mass * weight * r[m];
                    }
                }
            }
        }
        if norm.contains(&0.) {
            return Err("empty receiving aperture".into());
        }
        write!(out, "{delay:.8},{:.8}", i as f64 * train.dt)?;
        for (m, r) in response.into_iter().enumerate() {
            write!(out, ",{}", r / norm[m % 2].sqrt())?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// Branch only for reading. A request at one delay cannot affect the next.
pub fn delays(train: Train, waits: &[usize], kind: Test, out: &mut dyn Write) -> Result<()> {
    let mut sheet = train.sheet::<{ MODES + 1 }>()?;
    let period = train.ticks(train.period)?;
    for index in 0..train.shots {
        if index > 0 {
            for _ in 0..period {
                sheet.advance()?;
            }
        }
        train.emit(&mut sheet, index)?;
    }
    match kind {
        Test::Pulse { .. } => writeln!(
            out,
            "wait,time,station,vx,vy,none,half,full,lab_none,lab_half,lab_full,native"
        )?,
        Test::Exchange { .. } => writeln!(out, "wait,time,ab_none,ba_none,ab_full,ba_full")?,
    }
    let mut time = 0;
    for &wait in waits {
        for _ in time..wait {
            sheet.advance()?;
        }
        time = wait;
        let delay = wait as f64 * train.dt;
        match kind {
            Test::Exchange { attached } => {
                exchange(train, &mut sheet.clone(), delay, attached, out)?
            }
            Test::Pulse { native } => {
                observe(train, &mut sheet.clone(), native, |t, side, r, actual| {
                    let station = ["A", "B"][side];
                    let [vx, vy] = r.velocity;
                    write!(out, "{delay:.8},{t:.8},{station},{vx},{vy}")?;
                    for signed in r.rate.into_iter().chain(r.laboratory_rate) {
                        write!(out, ",{}", signed / GAIN)?;
                    }
                    write!(out, ",")?;
                    if let Some(value) = actual {
                        write!(out, "{value}")?;
                    }
                    Ok(writeln!(out)?)
                })?
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub rounds: usize,
    pub control: usize,
    pub threshold: f64,
    pub cold: bool,
}

#[derive(Clone, Copy, Default)]
struct Detector {
    peak: f64,
    first: Option<f64>,
}

impl Detector {
    fn read(&mut self, level: f64, t: f64, threshold: f64) {
        self.peak = self.peak.max(level);
        if level > threshold && self.first.is_none() {
            self.first = Some(t);
        }
    }
}

impl Local {
    pub fn new(rounds: usize, control: &str, threshold: f64, cold: bool) -> Result<Self> {
        if !((1..=512).contains(&rounds) && threshold > 0. && threshold.is_finite()) {
            return Err("expected 1..512 rounds and a finite positive threshold".into());
        }
        let control = LAWS
            .iter()
            .position(|&law| law == control)
            .ok_or("expected none, half or full")?;
        Ok(Self {
            rounds,
            control,
            threshold,
            cold,
        })
    }

    /// Only one law drives the next round. Neither receiver sees the other's
    /// result. Both can respond, or neither. The response energy is external.
    pub fn run(self, train: Train, out: &mut dyn Write) -> Result<()> {
        let mut sheet: Sheet = train.sheet()?;
        let s = train.scale as f64;
        let mut input = 0.;
        let mut prior = [false, !self.cold && train.work > 0.];
        write!(
            out,
            "round,time,control,threshold,prior_A,prior_B,input,rms_speed,error,min_j"
        )?;
        for law in LAWS {
            for station in ["A", "B"] {
                write!(out, ",peak_{law}_{station},first_{law}_{station}")?;
            }
        }
        writeln!(out)?;
        for i in 0..self.rounds {
            for (side, active) in prior.into_iter().enumerate() {
                if active {
                    sheet.kick_with_work(2 * (i % 8) + side, train.work * s * s, |node| {
                        train.profile(side, node)
                    })?;
                    input += train.work;
                }
            }
            for _ in 0..train.ticks(DELAY)? {
                sheet.advance()?;
            }
            let mut detector = [[Detector::default(); 2]; 3];
            observe(train, &mut sheet, false, |t, side, r, _| {
                for (pair, rate) in detector.iter_mut().zip(r.rate) {
                    pair[side].read(rate.abs() / GAIN, t, self.threshold);
                }
                Ok(())
            })?;
            let b = sheet.balance();
            write!(
                out,
                "{},{:.8},{},{},{},{},{input},{},{},{}",
                i + 1,
                (i + 1) as f64 * (DELAY + WINDOW),
                LAWS[self.control],
                self.threshold,
                prior[0] as u8,
                prior[1] as u8,
                (2. * b.kinetic / b.mass).sqrt(),
                b.accounted_energy() / (s * s) - input,
                b.min_area_ratio
            )?;
            for d in detector.into_iter().flatten() {
                write!(out, ",{},", d.peak)?;
                if let Some(t) = d.first {
                    write!(out, "{t:.8}")?;
                }
            }
            writeln!(out)?;
            prior = detector[self.control].map(|d| train.work > 0. && d.first.is_some());
        }
        Ok(())
    }
}
