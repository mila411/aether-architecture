//! Does the loss of a readable curve erase the state of the medium?
//! Compare exact reversal with reversing all angular momenta but leaving
//! the radial velocity unreflected in a chosen part of space.
use super::{
    birth::packet,
    math::*,
    medium::{prepare, Mesh},
    snapshot::consensus,
    Result,
};
use aether_optics::matter::{Law, Site, Volume};

#[derive(Clone, Copy)]
pub(super) enum Turn {
    All,
    Inside(f64),
    Outside(f64),
    Angular,
    Continue,
}

impl Turn {
    pub(super) fn label(self) -> (&'static str, f64) {
        match self {
            Self::All => ("all", 0.),
            Self::Inside(r) => ("inside", r),
            Self::Outside(r) => ("outside", r),
            Self::Angular => ("angular", 0.),
            Self::Continue => ("continue", 0.),
        }
    }
    pub(super) fn impulse(self, r: f64, s: Site) -> [f64; 4] {
        let reflect = match self {
            Self::All => true,
            Self::Inside(d) => r <= d,
            Self::Outside(d) => r > d,
            Self::Angular => false,
            Self::Continue => return [0.; 4],
        };
        // At q = 0 the radial axis is undefined. Use full reversal.
        let radial = if !reflect && s.amplitude2() > 0. {
            mul(s.q, dot(s.q, s.p) / s.amplitude2())
        } else {
            [0.; 3]
        };
        let [x, y, z] = mul(sub(radial, s.p), 2.);
        [x, y, z, -2. * s.rate]
    }
}

fn distances(v: &Volume, reference: &[Site]) -> [f64; 2] {
    let mut dq = 0.;
    let mut dp = 0.;
    for (a, b) in v.sites().iter().zip(reference) {
        let x = sub(a.q, b.q);
        let y = add(a.p, b.p);
        dq += dot(x, x) + (a.w - b.w).powi(2);
        dp += dot(y, y) + (a.rate + b.rate).powi(2);
    }
    [dq, dp].map(|v| (v / reference.len() as f64).sqrt())
}

fn trial(mesh: Mesh, case: &str, at: usize) -> Result {
    let mut current = match case {
        "packet" => packet(mesh, 0.5, 0, 1.)?,
        "trefoil" => prepare(mesh, Law::default(), case, 2.5)?,
        _ => prepare(mesh, Law::default(), case, 3.)?,
    };
    let initial = current.sites().to_vec();
    for _ in 0..at * mesh.ticks {
        current.step(mesh.dt())?;
    }
    let b = current.balance();
    let mut changes = vec![Turn::All, Turn::Angular, Turn::Continue];
    if case != "packet" {
        for r in [3., 6., 9.] {
            changes.push(Turn::Inside(r));
            changes.push(Turn::Outside(r));
        }
    }
    for turn in changes {
        let mut v = current.clone();
        let (change, radius) = turn.label();
        v.kick(|p, s| turn.impulse(norm(sub(p, mesh.offset)), s))?;
        let post = v.balance();
        let perturbation = distances(&v, current.sites())[1];
        for tick in 0..=at * mesh.ticks {
            if tick > 0 {
                v.step(mesh.dt())?;
            }
            if tick % (mesh.ticks / 2) != 0 {
                continue;
            }
            let [dq, dp] = distances(&v, &initial);
            let t = tick as f64 * mesh.dt();
            let info = consensus(&v);
            println!("{case},{},{},{at},{change},{radius},{t:.4},{:.8e},{:.8e},{perturbation:.10e},{dq:.10e},{dp:.10e},{info}",
                mesh.side,mesh.ticks,post.energy()-b.energy(),post.spin+b.spin);
        }
    }
    Ok(())
}

pub fn experiment(name: Option<&str>) -> Result {
    println!("case,side,ticks,turn,change,radius,elapsed,delta_energy,spin_sum,velocity_change,q_error,p_error,agreement,loops,link,fox3");
    let mesh = match name {
        None | Some("check") => Mesh::new(24),
        Some("coarse") => Mesh::new(48),
        Some("fine") => Mesh::new(72),
        Some("verify") => Mesh::new(96),
        _ => return Err("choose check, coarse, fine or verify"),
    };
    trial(mesh, "packet", 2)?;
    trial(mesh, "linked", 10)?;
    if mesh.side > 24 {
        trial(mesh, "trefoil", 10)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn radial_freedom_remains_at_equal_local_energy_and_spin() {
        let v = packet(Mesh::new(24), 0.5, 3, 1.).unwrap();
        let mut copy = v.clone();
        copy.kick(|_, s| Turn::Angular.impulse(0., s)).unwrap();
        assert!(distances(&copy, v.sites())[1] > 0.1);
        for (a, b) in v.sites().iter().zip(copy.sites()) {
            assert_eq!(a.q, b.q);
            assert!((a.spin() + b.spin()).abs() < 1e-13);
            assert!((dot(a.p, a.p) - dot(b.p, b.p)).abs() < 1e-13);
        }
    }
}
