//! A stroke paid exclusively by local excess power. The spring unloads
//! at loss of pressure or coalescence. Nothing is stored at a phase.
use crate::{flux::root, mill::validate, Field, Flux, Result, Turn};

#[derive(Clone, Copy, Debug, Default)]
pub struct Output {
    pub strokes: usize,
    pub work: f64,
    /// Heat includes every partial stroke lost on release.
    pub heat: f64,
    pub released: f64,
}

impl Turn {
    // The caller has verified that this payment fits. The inverse
    // returns a laboratory date. No clock runs inside the device.
    fn due(self, front: Flux, g: f64, need: f64) -> Result<f64> {
        if need == self.amount {
            return Ok(self.end);
        }
        if !(need > 0. && need < self.amount) {
            return Err("unresolved local price");
        }
        let span = self.end - self.start;
        let residual = self.amount - need;
        let near_end = need > residual && front.gap(self.end) <= g;
        let dt = root(Some(span), |t| {
            if t == span {
                return true;
            }
            if near_end {
                if let Some(left) = front.rest(self.start + t, g) {
                    return left <= residual;
                }
            }
            front.excess(self.start, t, g) >= need
        })?;
        Ok(self.start + dt)
    }
}

fn release(held: &mut f64, out: &mut Output) {
    out.released += *held;
    *held = 0.;
}

/// Run a separate press at every shock. A surviving shock can cross
/// many drawing corners while completing one stroke. The callback gives
/// the laboratory a date. Forward only the stroke to the client.
pub fn press(
    mut u: Field,
    g: f64,
    price: f64,
    mut strike: impl FnMut(f64) -> Result<()>,
) -> Result<Output> {
    validate(g)?;
    if !(price > 0. && price.is_finite()) {
        return Err("positive finite price required");
    }
    let initial = u.energy();
    let steady = 0.5 * u.momentum().powi(2) / u.period();
    let mut held = vec![0.; u.parts().len()];
    let mut result = Output::default();
    let (mut now, mut earned, mut lost) = (0., 0., 0.);
    loop {
        let f = u.flight()?;
        let mut due = vec![];
        for (i, &front) in f.fluxes().iter().enumerate() {
            let cap = f.capacity(i);
            lost += cap;
            if front.jump() <= g {
                release(&mut held[i], &mut result);
            }
            if front.jump() == 0. {
                continue;
            }
            let mut turns = vec![];
            front.above(f.duration(), g, |turn| turns.push(turn))?;
            let mut local = 0.;
            for turn in turns {
                if turn.start > 0. {
                    release(&mut held[i], &mut result);
                }
                local += turn.amount;
                let mut n = 0;
                loop {
                    let need = price.mul_add((n + 1) as f64, -held[i]);
                    if need > turn.amount {
                        break;
                    }
                    if due.len() >= 1_000_000 {
                        return Err("stroke list outside range");
                    }
                    due.push(turn.due(front, g, need)?);
                    n += 1;
                }
                held[i] = if n == 0 {
                    held[i] + turn.amount
                } else {
                    turn.amount - price.mul_add(n as f64, -held[i])
                };
                if !(0. ..price).contains(&held[i]) {
                    return Err("unresolved spring balance");
                }
            }
            if local > cap * (1. + 1e-10) {
                return Err("stroke exceeds dissipation");
            }
            earned += local;
            if f.duration().is_none_or(|s| front.gap(s) <= g) {
                release(&mut held[i], &mut result);
            }
        }
        let next = f.next()?;
        if next.is_some() {
            let mut moved = vec![];
            for slot in 0..f.kept().len() {
                let mut inputs = f.incident(slot);
                let mut h = inputs.next().map_or(0., |i| held[i]);
                for j in inputs {
                    release(&mut h, &mut result);
                    release(&mut held[j], &mut result);
                }
                moved.push(h);
            }
            held = moved;
        }
        due.sort_by(f64::total_cmp);
        for t in due {
            if !(now + t).is_finite() {
                return Err("stroke outside time range");
            }
            strike(now + t)?;
            result.strokes += 1;
        }
        let Some(v) = next else { break };
        now += f.duration().unwrap();
        u = v;
    }
    result.work = price * result.strokes as f64;
    result.heat = (lost - earned).max(0.) + result.released;
    let total = steady + result.heat + result.work;
    if !total.is_finite()
        || !earned.is_finite()
        || (total - initial).abs() > 1e-8 * initial
        || (earned - result.work - result.released).abs() > 1e-8 * earned
    {
        return Err("unresolved press account");
    }
    Ok(result)
}
