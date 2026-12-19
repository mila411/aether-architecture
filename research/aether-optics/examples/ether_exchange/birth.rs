//! Does anything radiate with no shutter, trigger or later action?
//! Only the initial in-plane rotation speed varies across space. The
//! initial axial velocity is the same number at *every* site.
use super::medium::{Mesh, A, B};
use super::Result;
use aether_optics::matter::Site;

fn observe(m: Mesh, case: &str, seed: f64, pz: f64) -> Result {
    let mut f = m
        .start(&[(A, seed), (B, 1.03 * seed)])?
        .copy_with(m, |_, mut s| {
            s.p[2] = pz;
            s
        })?;
    let initial = f.balance();
    let mut flux = [0.; 2];
    let mut peaks = [0_f64; 2];
    let n = m.n;
    let h = m.h();
    let half = (2. / h).round() as usize;
    let a = n / 2 - (4.5 / h).round() as usize;
    let u = |v: Site| v.w - m.law.coupling * v.q[2] * (v.q[0].powi(2) + v.q[1].powi(2));
    let dv = m.h().powi(2);
    for step in 0..=40 * m.ticks {
        if step != 0 {
            f.step(m.dt())?;
        }
        let sites = f.sites();
        for (i, y) in [a, n - 1 - a].into_iter().enumerate() {
            let c = y * n + n / 2;
            peaks[i] = peaks[i].max(sites[c].rate.abs());
            let mut power = 0.;
            for j in 0..=2 * half {
                let left = c - half * n - half + j * n;
                let right = left + 2 * half;
                let lower = c - half * n - half + j;
                let upper = lower + 2 * half * n;
                for (inside, outside) in [
                    (left, left - 1),
                    (right, right + 1),
                    (lower, lower - n),
                    (upper, upper + n),
                ] {
                    let (x, y) = (sites[inside], sites[outside]);
                    power -= 0.5 * (x.rate + y.rate) * (u(y) - u(x)) * m.law.light_speed.powi(2);
                }
            }
            flux[i] += power * m.dt();
        }
        if step % (4 * m.ticks) == 0 {
            let kin = 0.5 * dv * sites.iter().map(|s| s.rate.powi(2)).sum::<f64>();
            let b = f.balance();
            println!("{case},{},{},{},{},{},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                n,m.ticks,step/m.ticks,seed,pz,m.law.binding,m.law.coupling,f.read(A)?.spin,f.read(B)?.spin,b.light,kin,
                peaks[0],peaks[1],flux[0],flux[1],(b.energy-initial.energy)/initial.energy,(b.spin-initial.spin)/initial.spin);
        }
    }
    Ok(())
}
pub fn run(small: bool) -> Result {
    println!("case,n,ticks,t,seed,pz,binding,g,spin_a,spin_b,light,kinetic,peak_a,peak_b,flux_a,flux_b,energy_error,spin_error");
    let m = if small {
        Mesh::sheet(97, 8)
    } else {
        Mesh::sheet(193, 12)
    };
    observe(m, "free", 0.01, 0.008)?;
    observe(m, "flat", 0., 0.008)?;
    observe(m, "level", 0.01, 0.)?;
    if small {
        return Ok(());
    }
    observe(m, "half", 0.01, 0.004)?;
    let mut control = m;
    control.law.coupling = 0.;
    observe(control, "uncoupled", 0.01, 0.008)?;
    control = m;
    control.law.binding = 0.;
    observe(control, "linear", 0.01, 0.008)?;
    observe(Mesh::sheet(241, 16), "fine", 0.01, 0.008)
}
