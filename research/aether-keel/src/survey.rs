//! Retrospective bound for a second, post-seat blow. This module has no
//! callers in the evolution. It uses the free excursion before any second hit.
use crate::bench::Voyage;

#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub peak_time: f64,
    pub reach: f64,
    pub margin: f64,
    pub critical_time: f64,
}

/// Hold the incident momentum and the post-seat drift fixed. When the
/// die is faster even than the newly kicked center, there is a unique
/// maximum relative advance. Tangency delivers no useful energy.
pub fn reach(v: &Voyage) -> Option<Reach> {
    let r = v.before.rig;
    let k = r.kick(v.arrival?.impulse);
    if !(r.seated() && r.drift < k.drift && k.drift < r.die.v && k.hammer().v > r.die.v) {
        return None;
    }
    let m = r.law;
    let z = m.impedance();
    let mu = m.reduced();
    let sum = z + (z * z - 4. * mu * m.spring).sqrt();
    let slow = 2. * m.spring / sum;
    let fast = sum / (2. * mu);
    let a = (-m.preload / mu - slow * k.speed) / (fast - slow);
    let b = k.speed - a;
    let target = (r.die.v - k.drift) / m.beta();
    let mut lo = 0.;
    let mut hi = (-b / a).ln() / (fast - slow);
    for _ in 0..64 {
        let t = (lo + hi) / 2.;
        if a * (-slow * t).exp() + b * (-fast * t).exp() > target {
            lo = t
        } else {
            hi = t
        }
    }
    let q = -a * (-slow * hi).exp_m1() / slow - b * (-fast * hi).exp_m1() / fast;
    let reach = m.beta() * q + (k.drift - r.die.v) * hi;
    let margin = reach - r.gap();
    let critical_time = v.outbound + v.inbound + margin / (r.die.v - r.drift);
    Some(Reach {
        peak_time: hi,
        reach,
        margin,
        critical_time,
    })
}
