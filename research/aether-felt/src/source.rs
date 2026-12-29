//! The optical preparation ends at the first paid impact. Reuse
//! Reprise's shaft and flight up to that contact. Start a fresh
//! mechanical world with the *one* velocity delivered right there.
use aether_harp::{Lamp, Reading, Result};
use aether_reprise::{Apparatus, Event, Material, Port};
use aether_witness::bench::{nominal, History, Road};

#[derive(Clone, Copy, Debug, Default)]
pub struct Strike {
    pub tick: usize,
    pub speed: f64,
}
pub fn prepare(
    start: Lamp,
    n: usize,
    q: usize,
    mut next: impl FnMut(usize) -> Result<Reading>,
) -> Result<Strike> {
    if !(8..=384).contains(&n) || !matches!(q, 2 | 4 | 8 | 16 | 32) {
        return Err("unknown optical mesh");
    }
    let mut a = Apparatus::new(start, Material::default(), Port::Open)?;
    for k in 1..=48 * n {
        a.absorb(&next(k)?, n)?;
        for t in 1..=q {
            let mut hit = None;
            a.advance(1. / (n * q) as f64, false, |_, event| {
                if let Event::Strike { speed, received } = event {
                    hit = Some((speed, received))
                }
            })?;
            if let Some((speed, received)) = hit {
                if received != 0.5 * speed * speed {
                    return Err("unpaid contact");
                }
                return Ok(Strike {
                    tick: (k - 1) * q + t,
                    speed,
                });
            }
        }
    }
    Ok(Strike::default())
}

/// The light and the moving optical parts are regenerated, never read
/// from the measurements. The press date is a bench diagnostic only.
pub fn fresh(history: History) -> Result<(Strike, Option<usize>)> {
    let mut road = Road::new(nominal(64), history)?;
    let strike = prepare(road.lab.world().lamp(), 64, 4, |_| road.step())?;
    road.lab.audit();
    Ok((strike, road.first))
}
