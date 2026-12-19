//! Only a Witness crosses into the cold experiment. The continuous
//! comparison keeps the original sea and adds a passive optical audit.
use super::*;
use aether_sea::continuity::local::afterlight::{Response, Trace, Witness};

pub(super) const BINS: usize = 8;
pub(super) type Tape = [f64; BINS];

pub(super) fn written(prep: Prep, code: &str) -> Result<Medium> {
    let run = prep.start(code)?;
    if !optics::active_pair(&run, Cell::intensity) {
        return Err("missing pair at capture");
    }
    Ok(run.sea)
}

/// Prepare a second apparatus independently, using no stroke. Its
/// activity survives, but it has no light, charge, strain or old rays.
pub(super) fn cold(law: Law) -> Result<Medium> {
    background(&written(Prep::new(law), "00")?, false, false)
}

pub(super) fn background(world: &Medium, strain: bool, rays: bool) -> Result<Medium> {
    let mut state = world.state();
    for c in &mut state.cells {
        c.light = [0.; 2];
        c.stored = 0.;
        if !strain {
            c.q = 0.;
            c.p = 0.;
        }
    }
    if !rays {
        for row in &mut state.history {
            row.fill(0.);
        }
    }
    Medium::restore(world.law(), state)
}

pub(super) fn capture(source: &Medium, reverse: bool) -> Result<(Witness, Medium)> {
    let mut state = source.state();
    if reverse {
        for cell in &mut state.cells {
            cell.light.swap(0, 1);
        }
    }
    let mut old = Medium::restore(source.law(), state)?;
    let modes = capture_in_place(&mut old)?;
    Ok((modes, background(&old, true, true)?))
}

/// Start from exactly the same aperture in both experiments.
pub(super) fn capture_in_place(old: &mut Medium) -> Result<Witness> {
    let fractions = mask(
        old.cells(),
        Action {
            side: "a",
            ..Action::both(0.25)
        },
        None,
    );
    let modes = Witness::capture(old, &fractions)?;
    let b = old.budget();
    if (b.light + modes.energy() - 1.).abs() > 1e-10 || b.stored != 0. {
        return Err("incorrect debit at capture");
    }
    Ok(modes)
}

#[derive(Default, Clone, Copy, PartialEq)]
pub(super) enum Cut {
    #[default]
    Free,
    Reset,
    Quench,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Plan {
    pub response: Response,
    pub wait: f64,
    pub cut: Cut,
    pub eye: bool,
    pub extended: bool,
    pub hold_loss: Option<f64>,
    pub every_tick: bool,
    pub trace: bool,
    pub old_light: bool,
}

/// Cover the arc pi/6 to pi/2. Count fractional boundary cells by
/// angular overlap so changes in grid do not shift the receiver edges.
fn arc(i: usize, n: usize) -> f64 {
    let x = i as f64;
    let n = n as f64;
    ((x + 0.5).min(n / 4.) - (x - 0.5).max(n / 12.)).max(0.)
}

/// Conservative earliest possible visit to the detector, in steps.
/// No optical energy can travel more than one cell per solver tick.
fn gap(modes: &Witness, aperture: &[f64]) -> usize {
    let n = aperture.len();
    let mut nearest = n;
    for (i, m) in modes.modes().iter().enumerate() {
        if m.energy() == 0. {
            continue;
        }
        for (j, &x) in aperture.iter().enumerate() {
            if x > 0. {
                let d = i.abs_diff(j);
                nearest = nearest.min(d.min(n - d));
            }
        }
    }
    nearest
}

#[derive(Clone, Copy, Default)]
pub(super) struct Sample {
    pub step: usize,
    pub bound: f64,
    pub kinetic: f64,
    pub cross: f64,
    pub heat: f64,
    pub emitted: f64,
    pub flying: f64,
    pub received: f64,
    pub aperture: f64,
}

#[derive(Default, Clone)]
pub(super) struct Record {
    pub captured: f64,
    pub background: f64,
    pub returned: Tape,
    pub new_first: Option<usize>,
    pub new_flying: f64,
    pub gap: usize,
    pub first: Option<usize>,
    pub detectable: Option<usize>,
    pub last_open: Option<usize>,
    pub tape: Tape,
    pub tail: f64,
    pub peak: f64,
    pub end: Sample,
    pub removed: f64,
    pub initial_spring: f64,
    pub work: f64,
    pub dissipated: f64,
    pub spring: f64,
    pub error: f64,
    pub spring_error: f64,
    pub limited: usize,
    pub open: usize,
    pub exposure: f64,
    pub gaps: usize,
    pub reopen: usize,
    pub longest: usize,
}

impl Record {
    fn check(&mut self, sea: &Medium, body: &Witness) -> Result {
        let b = sea.budget();
        let a = &mut self.end;
        a.bound = body.energy();
        a.flying = b.light;
        self.spring = b.mechanical;
        for residual in [
            1. - b.activity,
            self.captured - a.bound - a.heat - a.emitted,
            self.background + a.emitted - b.light - b.stored,
            b.stored - a.received,
            self.tape.iter().sum::<f64>() + self.tail - b.stored,
        ] {
            self.error = self.error.max(residual.abs());
        }
        self.spring_error = self
            .spring_error
            .max((b.mechanical - self.initial_spring + self.dissipated - self.work).abs());
        if self.error.max(self.spring_error) > 1e-9 {
            return Err("afterlight account failed");
        }
        if self.background == 0. && a.step < self.gap && b.stored != 0. {
            return Err("receipt before possible arrival");
        }
        Ok(())
    }
}

fn diagnostics(sample: &mut Sample, body: &Witness) {
    let n = body.modes().len() as f64;
    sample.kinetic = body.modes().iter().map(|m| m.velocity.powi(2)).sum::<f64>() / n;
    sample.cross = body
        .modes()
        .iter()
        .map(|m| m.displacement * m.velocity)
        .sum::<f64>()
        / n;
}

/// Fixed bins start at coupling. No code, direction flag or source ledger
/// enters the receiving sea. The callback is a read-only laboratory instrument.
pub(super) fn listen(
    body: Witness,
    sea: Medium,
    plan: Plan,
    record: impl FnMut(Sample),
) -> Result<Record> {
    listen_at(body, sea, plan, Schedule::Live, record)
}

/// A paired intervention on the aperture only. The light field and
/// the actual payment are never copied from the reference world.
pub(super) struct Opening {
    aperture: f64,
    fractions: Box<[f64]>,
}

pub(super) enum Schedule<'a> {
    Live,
    Save(&'a mut Vec<Opening>),
    Prescribe(&'a [Opening]),
}

pub(super) fn listen_at(
    mut body: Witness,
    mut sea: Medium,
    plan: Plan,
    mut schedule: Schedule<'_>,
    mut record: impl FnMut(Sample),
) -> Result<Record> {
    let law = sea.law();
    let n = law.cells;
    let arc: Vec<_> = (0..n).map(|i| arc(i, n)).collect();
    let mut fractions = vec![0.; n];
    let mut out = Record {
        captured: body.energy(),
        background: sea.budget().light,
        gap: gap(&body, &arc),
        initial_spring: sea.budget().mechanical,
        ..Record::default()
    };
    if out.gap == 0 || out.gap == n || !law.rate.is_multiple_of(20) {
        return Err("empty excitation, overlapping arcs or off-cadence clock");
    }
    if plan.extended && plan.trace {
        return Err("audit requires exactly eight bins");
    }
    if (out.background > 0.) != plan.old_light {
        return Err("unexpected light at the start of exposure");
    }
    let mut trace = plan.trace.then(|| Trace::start(&sea)).transpose()?;
    out.removed = 1. - out.captured - out.background;
    match plan.cut {
        Cut::Free => (),
        Cut::Reset => body.reset_phase(),
        Cut::Quench => out.end.heat = body.quench(),
    }
    let isolated = Response {
        loss: plan.hold_loss.unwrap_or(plan.response.loss),
        ..plan.response
    };
    out.end.heat += body.hold(isolated, plan.wait)?;
    out.check(&sea, &body)?;
    let shutter = |sea: &Medium, fractions: &mut [f64]| -> f64 {
        let mut width = 0.;
        for ((cell, &w), f) in sea.cells().iter().zip(&arc).zip(fractions) {
            if w == 0. {
                continue;
            }
            let weight = if plan.eye {
                w * gate(cell.density())
            } else {
                w
            };
            *f = -(-4. * law.dt() * weight).exp_m1();
            width += weight;
        }
        width / n as f64
    };
    out.end.aperture = shutter(&sea, &mut fractions);
    diagnostics(&mut out.end, &body);
    record(out.end);
    let mut closed = 0;
    let per_bin = law.rate / 2;
    let stop = if plan.extended {
        20 * law.rate
    } else {
        BINS * per_bin
    };
    match &schedule {
        Schedule::Save(steps) if !steps.is_empty() => return Err("nonempty gate recorder"),
        Schedule::Prescribe(steps)
            if steps.len() != stop || steps.iter().any(|s| s.fractions.len() != n) =>
        {
            return Err("aperture schedule does not match this run");
        }
        _ => (),
    }
    for k in 1..=stop {
        let flow = body.radiate(&mut sea, plan.response)?;
        if let Some(audit) = &mut trace {
            audit.advance(&sea)?;
        }
        let exchange = sea.step(&[])?;
        out.work += exchange.work;
        out.dissipated += exchange.heat;
        out.limited += exchange.limited;
        let a = &mut out.end;
        a.step = k;
        a.heat += flow.heat;
        a.emitted += flow.emitted;
        a.aperture = if let Schedule::Prescribe(steps) = &schedule {
            let frame = &steps[k - 1];
            fractions.copy_from_slice(&frame.fractions);
            frame.aperture
        } else {
            let aperture = shutter(&sea, &mut fractions);
            if let Schedule::Save(steps) = &mut schedule {
                steps.push(Opening {
                    aperture,
                    fractions: fractions.as_slice().into(),
                });
            }
            aperture
        };
        if !matches!(schedule, Schedule::Live) {
            out.exposure += fractions.iter().sum::<f64>() / n as f64;
        }
        if a.aperture > 0. {
            out.last_open = Some(k);
            out.open += 1;
            out.reopen += usize::from(closed > 0);
            closed = 0;
        } else {
            out.gaps += usize::from(closed == 0);
            closed += 1;
            out.longest = out.longest.max(closed);
        }
        if let Some(audit) = &mut trace {
            let (here, flying) = audit.partition(&sea, &fractions)?;
            if here > 0. {
                if k < out.gap {
                    return Err("new light arrived before its front");
                }
                out.new_first.get_or_insert(k);
            }
            out.returned[(k - 1) / per_bin] += here;
            out.new_flying = flying;
            let residual = a.emitted - flying - out.returned.iter().sum::<f64>();
            out.error = out.error.max(residual.abs());
        }
        let taken = sea.absorb(&fractions)?.iter().sum::<f64>() / n as f64;
        *out.tape.get_mut((k - 1) / per_bin).unwrap_or(&mut out.tail) += taken;
        a.received += taken;
        if taken > 0. {
            out.first.get_or_insert(k);
        }
        if a.received >= 1e-12 {
            out.detectable.get_or_insert(k);
        }
        out.check(&sea, &body)?;
        if plan.every_tick || k.is_multiple_of(law.rate / 20) {
            diagnostics(&mut out.end, &body);
            record(out.end);
        }
    }
    out.peak = body.modes().iter().map(|m| m.energy()).fold(0., f64::max);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_motion_can_cross_into_a_settled_eye() -> Result {
        let law = Law {
            cells: 120,
            rate: 120,
            radius: 60,
            ..Law::default()
        };
        let start = written(Prep::new(law), "+-")?;
        let (x, _) = capture(&start, false)?;
        let (y, _) = capture(&start, true)?;
        let empty = cold(law)?;
        assert!(empty
            .cells()
            .iter()
            .all(|c| c.intensity() == 0. && c.mechanical() == 0.));
        let eye = hosts::settled(&written(Prep::new(law), "00")?)?;
        assert!(eye.budget().mechanical > 0.);
        assert_eq!(eye.budget().light, 0.);
        assert_eq!(eye.budget().stored, 0.);
        assert!(eye.state().history.iter().flatten().all(|&e| e == 0.));
        let read =
            |body: &Witness, name: &str| listen(body.clone(), eye.clone(), setting(name)?, |_| {});
        let a = read(&x, "settled")?;
        let b = read(&y, "settled")?;
        assert_eq!(a.captured, b.captured);
        assert!(a.gap > 1 && a.first.is_some_and(|k| k >= a.gap));
        assert!(a.end.received > 1e-6);
        assert!(a
            .tape
            .iter()
            .zip(b.tape)
            .any(|(&x, y)| (x - y).abs() > 1e-10));
        assert_eq!(read(&x, "erase")?.tape, read(&y, "erase")?.tape);
        assert_eq!(read(&x, "off")?.tape, [0.; BINS]);
        Ok(())
    }
}
