//! A calorimeter with just one cell. A pulsed heater compensates a
//! known bath before each reaction. No direct edits to the phase.
use aether_optics::{BondExchange, Dissipation, ElasticSheet, HeatBath, Material, PhaseTransition};
use std::io::{self, Write};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
type Cell = ElasticSheet<1>;
const HELP: &str = "phase_cell [--mix B/A] [--hold time | --relax] [--refine]\nphase_cell --nucleus 0..4 [--temperature T] [--peak T] [--no-interface] [--refine]";
const LAW: PhaseTransition = PhaseTransition {
    quartic: 0.0003,
    mixing: 0.,
    entropy: 0.0025,
    reference_temperature: 1.08,
    interface: 0.00015,
    mobility: 400.,
};
const HEADER:&str="mix,dt,leg,target,time,hold,entry_t,exit_t,disorder,stiffness,phase_free,phase_entropy,generated,latent,injected,bath,energy_error";

struct Trial {
    mix: f64,
    dt: f64,
    hold: usize,
    relax: bool,
}

impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let (mut mix, mut dt, mut hold, mut relax) = (0., 0.08, None, false);
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--mix" => mix = args.next().ok_or(HELP)?.parse::<f64>()?,
                "--refine" => dt = 0.04,
                "--hold" => hold = Some(args.next().ok_or(HELP)?.parse::<f64>()?),
                "--relax" => relax = true,
                _ => return Err(HELP.into()),
            }
        }
        if relax && hold.is_some() {
            return Err(HELP.into());
        }
        let time = hold.unwrap_or(8.);
        let hold = (time / dt).round() as usize;
        if !(0.0..=1.3).contains(&mix)
            || !(dt..=512.).contains(&time)
            || (time - dt * hold as f64).abs() > 1e-10
        {
            return Err(HELP.into());
        }
        Ok(Self {
            mix,
            dt,
            hold,
            relax,
        })
    }

    fn sheet(&self) -> Result<Cell> {
        chamber(
            [2, 2],
            self.dt,
            PhaseTransition {
                mixing: self.mix * LAW.quartic,
                ..LAW
            },
        )
    }

    fn schedule(&self) -> Vec<(&'static str, f64, usize)> {
        if self.relax {
            let mut previous = 0;
            return (0..=12)
                .map(|k| {
                    let end = ((1 << k) as f64 * 1.28 / self.dt).round() as usize;
                    let n = end - previous;
                    previous = end;
                    ("rest", LAW.reference_temperature, n)
                })
                .collect();
        }
        let level = |i| 1.02 + 0.002 * i as f64;
        (0..=60)
            .map(|i| ("up", level(i), self.hold))
            .chain((0..60).rev().map(|i| ("down", level(i), self.hold)))
            .collect()
    }
}

// Before the first reaction and after the second, undoing only the known bath step.
fn temperature(s: &Cell, factor: f64) -> f64 {
    let mut inv = 0.;
    for x in 0..2 {
        for y in 0..2 {
            inv += 0.25 / (1. + factor * s.thermal_node(x, y).unwrap().temperature_rise());
        }
    }
    1. / inv
}

fn tick(s: &mut Cell, target: f64, energy: &mut f64) -> Result {
    *energy += s.deposit_heat(|_, n| (2. * (target - 1.) * n.capacity - n.energy).max(0.))?;
    if (temperature(s, 0.5) - target).abs() > 1e-12 {
        return Err("set point unreachable by heater".into());
    }
    s.advance()?;
    Ok(())
}

fn run(t: &Trial, out: &mut impl Write) -> Result {
    let mut s = t.sheet()?;
    let mut input = 0.;
    writeln!(out, "{HEADER}")?;
    for (leg, target, n) in t.schedule() {
        for _ in 0..n {
            tick(&mut s, target, &mut input)?;
        }
        let b = s.balance();
        let p = s.phase_cells().next().unwrap().disorder;
        let k = s.bond_cells().next().unwrap().optical_tensor[0][0];
        let error = b.accounted_energy() - input;
        writeln!(out,"{},{},{leg},{target:.3},{:.5},{:.5},{target},{},{p},{k},{},{},{},{},{input},{},{error}",
            t.mix,t.dt,s.tick() as f64*t.dt,n as f64*t.dt,temperature(&s,2.),
            b.phase_storage,b.phase_entropy,b.generated.phase,b.generated.latent,b.exchange.net())?;
    }
    Ok(())
}

// The optical load is identically zero. A half step of bath
// contact halves the temperature excess independently at each node.
fn chamber([w, h]: [usize; 2], dt: f64, law: PhaseTransition) -> Result<Cell> {
    Ok(Cell::uniform(w, h, Material::REFERENCE, dt)?
        .with_dissipation(Dissipation::default())?
        .with_heat_bath(HeatBath {
            surface: 2. * std::f64::consts::LN_2 / dt,
            ..Default::default()
        })?
        .with_bond_exchange(BondExchange {
            mechanical: 0.1,
            optical: 0.8,
            cohesion: 0.0003,
            rate: 0.,
            activation: 0.,
        })?
        .with_phase_transition(law)?)
}

// By default the exterior is between coexistence and the upper
// spinodal. After time 24 no site receives special treatment.
fn nucleus(mut args: impl Iterator<Item = String>, out: &mut impl Write) -> Result {
    let mut peak = 1.14;
    let (mut radius, mut exterior, mut law, mut dt) = (None, 1.09, LAW, 0.08);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--nucleus" => radius = Some(args.next().ok_or(HELP)?.parse::<usize>()?),
            "--peak" => peak = args.next().ok_or(HELP)?.parse::<f64>()?,
            "--temperature" => exterior = args.next().ok_or(HELP)?.parse::<f64>()?,
            "--no-interface" => law.interface = 0.,
            "--refine" => dt = 0.04,
            _ => return Err(HELP.into()),
        }
    }
    let r = radius.ok_or(HELP)?;
    if r > 4
        || !(1.05..=1.13).contains(&exterior)
        || !(exterior..=1. + 3.8 * (exterior - 1.)).contains(&peak)
    {
        return Err(HELP.into());
    }
    let mut s = chamber([17, 13], dt, law)?;
    let mut input = 0.;
    writeln!(out,"radius,interface,dt,exterior,peak,time,mean_p,disordered_cells,center,corner,phase_free,latent,injected,bath,energy_error")?;
    let interval = (4. / dt).round() as usize;
    for tick in 1..=128 * interval {
        input += s.deposit_heat(|[x, y], n| {
            let hot = r > 0 && tick <= 6 * interval && x.abs_diff(8) <= r && y.abs_diff(6) <= r;
            let target = if hot { peak } else { exterior };
            (2. * (target - 1.) * n.capacity - n.energy).max(0.)
        })?;
        s.advance()?;
        if tick % interval == 0 {
            let mut area = 0;
            let mut total = 0.;
            let mut center = 0.;
            let mut corner = 0.;
            for c in s.phase_cells() {
                total += c.disorder;
                area += usize::from(c.disorder >= 0.5);
                if c.cell == [8, 6] {
                    center = c.disorder;
                }
                if c.cell == [0, 0] {
                    corner = c.disorder;
                }
            }
            let b = s.balance();
            writeln!(
                out,
                "{r},{},{dt},{exterior},{peak},{},{},{area},{center},{corner},{},{},{input},{},{}",
                law.interface,
                tick as f64 * dt,
                total / 192.,
                b.phase_storage,
                b.generated.latent,
                b.exchange.net(),
                b.accounted_energy() - input
            )?;
        }
    }
    Ok(())
}

fn main() -> Result {
    if std::env::args().any(|s| s == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    if std::env::args().any(|s| s == "--nucleus") {
        nucleus(std::env::args().skip(1), &mut out)?;
    } else {
        run(&Trial::parse(std::env::args().skip(1))?, &mut out)?;
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_relaxation_has_an_algebraic_tail() -> Result {
        // Latent heat slightly lowers T between heater pulses. Test
        // convergence to the isothermal solution at fixed physical time.
        let exact = -1. / (4. + 8. * LAW.mobility * LAW.quartic * 80.).sqrt();
        let mut errors = Vec::new();
        for n in [1000, 2000] {
            let t = Trial {
                mix: 1.,
                dt: 80. / n as f64,
                hold: 0,
                relax: true,
            };
            let mut s = t.sheet()?;
            let mut energy = 0.;
            for _ in 0..n {
                tick(&mut s, 1.08, &mut energy)?;
            }
            let x = s.phase_cells().next().unwrap().disorder - 0.5;
            errors.push(exact - x);
        }
        assert!(errors[1] > 0. && errors[1] < 0.55 * errors[0]);
        assert!((2. * errors[1] - errors[0]).abs() < 1e-7);
        Ok(())
    }

    #[test]
    fn one_temperature_supports_two_long_lived_states() -> Result {
        let t = Trial::parse(std::iter::empty())?;
        let mut cold = t.sheet()?;
        let mut hot = t.sheet()?;
        let mut energy = 0.;
        for _ in 0..300 {
            tick(&mut hot, 1.14, &mut energy)?;
        }
        for _ in 0..500 {
            tick(&mut cold, 1.08, &mut energy)?;
            tick(&mut hot, 1.08, &mut energy)?;
        }
        assert!(cold.phase_cells().next().unwrap().disorder < 1e-10);
        assert!(hot.phase_cells().next().unwrap().disorder > 1. - 1e-10);
        Ok(())
    }
}
