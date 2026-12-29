//! Exact slices for the observer and coarser, labelled bins for the replay.
//! All motion shown in the room comes from the same solver.
use super::{setup, Result};
use aether_coil::{lab::Bench, Sum, C};
use std::{fmt::Write, fs, path::Path};

pub fn collect(out: &Path) -> Result<()> {
    let mut frames=String::from("case,tick,light,faces,bends,arms,span_light,motion,steering,work,escape,width,closed,visits,in_a,in_b,pressed,energy_error,p_error\n");
    let mut bands = String::from("case,tick");
    let mut detail = String::from("case,tick,site,impulse,work\n");
    let mut budgets=String::from("case,n,tick,light,caught,work,front,back,guide_a,guide_b,slip_a,slip_b,axial,px_a,pz_a,px_b,pz_b,emitted_a,emitted_b,miss_a,miss_b,energy_error,p_error,x_error,route_error\n");
    let n = 64;
    for i in 0..128 {
        write!(bands, ",x{i}")?;
    }
    bands.push('\n');
    for (name, cut) in [
        ("pair", 40),
        ("loop", 35),
        ("far", 11),
        ("off", 11),
        ("edge", 35),
    ] {
        let mut s = setup(if name == "off" { "far" } else { name }, n, false)?;
        if name == "off" {
            s.arms[1] += C / n as f64;
        }
        let mut a = Bench::new(s)?;
        let mut totals = [Sum::default(); 3];
        for tick in 0..=cut * n {
            if tick != 0 {
                let r = a.step()?;
                totals[0].add(r.incoming[0]);
                totals[1].add(r.incoming[1]);
                for (i, (j, w)) in r.band.iter().copied().enumerate() {
                    totals[2].add(w);
                    if w > 0. && name == "pair" {
                        writeln!(detail, "{name},{},{i},{j:.16e},{w:.16e}", tick - 1)?;
                    }
                }
            }
            let v = a.audit()?;
            if tick % n == 0 || [641, 784, 799, 1296, 1311].contains(&tick) {
                write!(budgets, "{name},{n},{tick}")?;
                let b = &a.balance;
                for q in [
                    v.light(),
                    b.caught,
                    b.work.get(),
                    v.front,
                    v.back,
                    v.kinetic[0],
                    v.kinetic[1],
                    v.slip[0],
                    v.slip[1],
                    v.axial,
                    v.steering[0].x,
                    v.steering[0].z,
                    v.steering[1].x,
                    v.steering[1].z,
                    b.emitted[0].get(),
                    b.emitted[1].get(),
                    b.miss[0].get(),
                    b.miss[1].get(),
                    b.de,
                    b.dp,
                    b.dx,
                    b.route_error,
                ] {
                    write!(budgets, ",{q:.16e}")?;
                }
                budgets.push('\n');
            }
            if tick % 8 != 0 {
                continue;
            }
            write!(frames, "{name},{tick}")?;
            for v in [
                v.light(),
                v.in_faces,
                v.in_bends,
                v.in_arms,
                v.in_span,
                v.skin(),
                v.guides(),
                a.balance.work.get(),
                a.balance.escape(),
                v.width,
            ] {
                write!(frames, ",{v:.12e}")?;
            }
            writeln!(
                frames,
                ",{},{},{:.12e},{:.12e},{:.12e},{:.6e},{:.6e}",
                a.count(),
                a.visits(),
                totals[0].get(),
                totals[1].get(),
                totals[2].get(),
                a.balance.de,
                a.balance.dp
            )?;
            totals = [Sum::default(); 3];
            write!(bands, "{name},{tick}")?;
            let [front, back] = a.world().skins();
            for i in 0..128 {
                let mut sum = Sum::default();
                for k in i * 8..(i + 1) * 8 {
                    sum.add(front.speed(k) - back.speed(k));
                }
                write!(bands, ",{}", (sum.get() * 12500.).round() as i32)?;
            }
            bands.push('\n');
        }
    }
    for (name, rows) in [
        ("sections", frames),
        ("field", bands),
        ("pixels", detail),
        ("budgets", budgets),
    ] {
        fs::write(out.join(format!("{name}.csv")), rows)?;
    }
    Ok(())
}
