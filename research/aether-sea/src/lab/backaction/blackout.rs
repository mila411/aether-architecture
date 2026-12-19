//! Destructive counterfactual. Remove every excitation, then admit the
//! same new light from an independent source. A flat detector excludes
//! contrast carried by the shutter's dependence on local activity.
use super::*;

fn extinguish(start: &Run, clear_strain: bool, clear_history: bool) -> Result<Run> {
    let mut sea = start.sea.clone();
    let n = sea.law().cells;
    sea.absorb(&vec![1.; n])?;
    let mut state = sea.state();
    if clear_strain {
        for cell in &mut state.cells {
            cell.q = 0.;
            cell.p = 0.;
        }
    }
    if clear_history {
        for row in &mut state.history {
            row.fill(0.);
        }
    }
    Ok(Run::bare(Medium::restore(sea.law(), state)?, READ))
}

struct Test {
    paid: Pair,
    energy: f64,
    residual: f64,
    work_error: f64,
    peak: f64,
}

// Supply light equally to the + and - streams. Releasing the old
// deposit here would write the history back into the test pattern.
fn illuminate(dark: &Run, amount: f64, modulation: f64) -> Result<Test> {
    let law = dark.sea.law();
    let mut state = dark.sea.state();
    for (i, c) in state.cells.iter_mut().enumerate() {
        if c.light != [0.; 2] {
            return Err("surviving light before the new source");
        }
        let phase = angle(i, law.cells);
        c.light = [0.5 * amount * (1. + modulation * (2. * phase).cos()); 2];
    }
    let mut copy = Medium::restore(law, state)?;
    let mut work = copy.budget().mechanical;
    let mut residual: f64 = 0.;
    let mut work_error: f64 = 0.;
    for _ in 0..law.rate {
        let x = copy.step(&[])?;
        work += x.work - x.heat;
        let b = copy.budget();
        work_error = work_error.max((b.mechanical - work).abs());
        residual = residual
            .max((b.activity - 1.).abs())
            .max((b.light - amount).abs())
            .max((b.stored - 1.).abs());
    }
    let peak = copy
        .cells()
        .iter()
        .map(|c| c.intensity())
        .fold(0., f64::max);
    let deposited = copy.absorb(&vec![0.25; law.cells])?;
    let energy = deposited.iter().sum::<f64>() / law.cells as f64;
    let b = copy.budget();
    residual = residual
        .max((b.light + b.stored - 1. - amount).abs())
        .max((energy - 0.25 * amount).abs());
    if work_error.max(residual) > 1e-9 {
        return Err("blackout balance failed");
    }
    Ok(Test {
        paid: receipts(&deposited),
        energy,
        residual,
        work_error,
        peak,
    })
}

pub(super) fn run() -> Result {
    println!("law,code,cut,wait,pattern,source,dark_light,spring,port,inner,middle,outer,paid_total,peak,err_budget,err_spring");
    for name in ["instant", "wave"] {
        for code in ALL {
            let start = Prep::new(law(name)?).start(code)?;
            for (cut, clear_strain, clear_history) in [
                ("keep", false, false),
                ("strain", true, false),
                ("rays", false, true),
                ("both", true, true),
            ] {
                let mut r = extinguish(&start, clear_strain, clear_history)?;
                for lag in [0, 5, 10, 20, 80, 160, 320, 640, 1280] {
                    r.to(READ + lag)?;
                    let b = r.sea.budget();
                    for (kind, amount, modulation) in [
                        ("none", 0., 0.),
                        ("flat", PROBE, 0.),
                        ("striped", PROBE, 0.5),
                    ] {
                        let test = illuminate(&r, amount, modulation)?;
                        for (i, [a, m, z]) in test.paid.into_iter().enumerate() {
                            println!("{name},{code},{cut},{},{kind},{amount},{},{:.14e},{},{a:.16e},{m:.16e},{z:.16e},{:.14},{:.12},{:.4e},{:.4e}",
                                time(lag),b.light,b.mechanical,["a","b"][i],test.energy,test.peak,test.residual,test.work_error);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

// Keep the incident energy, delay speed and phase windows fixed. The
// optical contrasts can be much smaller than the value of a single band.
pub(super) fn refinement() -> Result {
    println!("n,rate,lag,code,wait,pattern,inner,middle,outer,err_budget,err_spring");
    for (n, lag) in [(160, 1), (240, 1), (240, 2), (480, 1), (960, 1)] {
        let law = Law {
            cells: n,
            radius: n / 2,
            lag,
            rate: n * lag,
            ..Law::default()
        };
        for code in ALL {
            let start = Prep::new(law).start(code)?;
            let mut r = extinguish(&start, false, false)?;
            for dt in [10, 20, 160, 640, 1280] {
                r.to(READ + dt)?;
                for (kind, depth) in [("flat", 0.), ("striped", 0.5)] {
                    let x = illuminate(&r, PROBE, depth)?;
                    let [a, b, c] = x.paid[0];
                    println!(
                        "{n},{},{lag},{code},{},{kind},{a:.16e},{b:.16e},{c:.16e},{:.4e},{:.4e}",
                        law.rate,
                        time(dt),
                        x.residual,
                        x.work_error
                    );
                }
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dark_field_can_retain_strain_without_a_visible_trace() -> Result {
        let law = Law {
            cells: 120,
            rate: 120,
            radius: 60,
            ..Law::default()
        };
        let field = Medium::new(law, |x| {
            let light = 0.5 + 0.2 * x.sin();
            Cell {
                activity: [light; 2],
                light: [light; 2],
                q: 0.4 + 0.15 * x.sin(),
                ..Cell::default()
            }
        })?;
        let start = Run::bare(field, READ);
        let mut charged = extinguish(&start, false, true)?;
        let mut blank = extinguish(&start, true, true)?;
        for run in [&mut charged, &mut blank] {
            run.to(READ + 20)?;
        }
        assert!(charged.sea.budget().mechanical > 0.);
        assert_eq!(illuminate(&charged, 0., 0.)?.paid, Pair::default());
        let response =
            |run: &Run, m: f64| -> Result<f64> { Ok(illuminate(run, PROBE, m)?.paid[0][0]) };
        assert!((response(&charged, 0.)? - response(&blank, 0.)?).abs() < 1e-14);
        assert!((response(&charged, 0.5)? - response(&blank, 0.5)?).abs() > 1e-8);
        Ok(())
    }
}
