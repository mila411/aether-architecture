//! A persistent desktop experiment. The square physical frame and law
//! are conventions of this instrument, not entries in the state file.
use aether_sea::{prepare, Sea, BYTES};
use std::fs::File;
use std::io::{Read, Write};

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;
const MAX: usize = 512;
const LIMIT: usize = MAX * MAX * BYTES;

pub(super) fn load(path: &str, pair: bool) -> Check<Sea> {
    let mut buf = Vec::new();
    File::open(path)?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut buf)?;
    let n = (buf.len() / BYTES).isqrt();
    if !(12..=MAX).contains(&n) {
        return Err("unrecognised tank size".into());
    }
    let (width, law) = if pair {
        if n != 128 {
            return Err("pair tanks have 128 by 128 samples".into());
        }
        (64., prepare::clear())
    } else {
        (15., prepare::luminous())
    };
    Ok(Sea::thaw([n, n], width / n as f64, law, &buf)?)
}

fn show(sea: &Sea) {
    let b = sea.budget();
    let patches = sea.patches();
    println!(
        "side={}  holes={}  energy={:.9e}  wave={:.9e}  spin={:.9e}",
        sea.shape()[0],
        patches.len(),
        b.energy,
        b.wave,
        b.spin
    );
    for p in patches {
        println!(
            "centre=({:.6},{:.6})  area={:.6}  depletion={:.8}  hand=({:.6},{:.6})  tilt={:+.8e}",
            p.centre[0],
            p.centre[1],
            p.area,
            p.peak,
            p.reading.clock[0],
            p.reading.clock[1],
            p.reading.tilt
        );
    }
}

pub(super) fn save(sea: &Sea, path: &str) -> Check {
    // Every continuation has a fresh name. In particular, a failed
    // computation or an existing output never destroys the input.
    let mut f = File::create_new(path)?;
    f.write_all(&sea.freeze())?;
    f.sync_all()?;
    Ok(())
}

pub(super) fn publish(sea: &Sea, path: &str) -> Check {
    save(sea, path)?;
    show(sea);
    Ok(())
}

pub fn make(path: &str, n: usize, ramp: f64) -> Check {
    if !(12..=MAX).contains(&n) || !ramp.is_finite() {
        return Err("expected a side of 12 to 512 and finite ramp".into());
    }
    publish(&prepare::cloud(n, prepare::luminous(), ramp, 0.85)?, path)
}

pub fn inspect(path: &str, raw: bool, pair: bool) -> Check {
    let w = load(path, pair)?;
    if !raw {
        show(&w);
        return Ok(());
    }
    let n = w.shape()[0];
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(out, "i,j,x,y,z,w,u,px,py,pz,pw,pu,depletion,spin")?;
    for (i, a) in w.samples().iter().enumerate() {
        write!(out, "{},{}", i % n, i / n)?;
        for v in a.n.into_iter().chain(a.p).chain([a.hollow(), a.spin()]) {
            write!(out, ",{v:.17e}")?;
        }
        writeln!(out)?;
    }
    out.flush()?;
    Ok(())
}

#[cfg(unix)]
pub fn coast(path: &str, dest: &str, span: f64, processes: usize, seed: u64) -> Check {
    use aether_sea::tide;
    let w = load(path, false)?;
    let step = (w.spacing() / 3.).min(0.2);
    let plan = tide::Plan {
        seed,
        ..tide::Plan::new(processes, span, step)
    };
    let outcome = tide::distributed(&w, plan, &std::env::current_exe()?)?;
    println!(
        "local impulses {:?}",
        outcome.logs.iter().map(|l| l.bulk).collect::<Vec<_>>()
    );
    publish(&outcome.sea, dest)
}

pub fn mist(path: &str, n: usize, epsilon: f64, seed: u64) -> Check {
    if !(12..=MAX).contains(&n) {
        return Err("expected a side of 12 to 512".into());
    }
    publish(
        &prepare::mist(n, prepare::luminous(), 0.5, epsilon, seed)?,
        path,
    )
}
