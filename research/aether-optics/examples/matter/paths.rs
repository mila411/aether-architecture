//! A zero-strength, dispersion-free light probe on the measured trajectory.
//! The separate wave experiment integrates the actual transverse springs.
use super::{
    instrument::{at, distance, launch, trace, Frame, Point, Seed},
    readout::{Summary, COLUMNS, HEADER},
    Law, Mesh, Result,
};

// Intersect each linearly interpolated moving target with the expanding
// circle of a flash. Subluminal segments give at most one crossing.
fn hit(
    frames: &[Frame],
    start: f64,
    source: Point,
    travel: f64,
    target: impl Fn(Frame) -> Point,
) -> Result<f64> {
    let gap = |t: f64| distance(source, target(at(frames, t))) - travel * (t - start);
    let mut low = start;
    for j in (start as usize + 1)..frames.len() {
        if distance(target(frames[j - 1]), target(frames[j])) >= travel {
            return Err("mark outran the optical probe");
        }
        let mut high = j as f64;
        if gap(high) <= 0. {
            for _ in 0..44 {
                let mid = (low + high) / 2.;
                if gap(mid) > 0. {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            return Ok(high);
        }
        low = high;
    }
    Err("echo missing at the end of the run")
}

pub(super) fn flight(frames: &[Frame], start: f64, travel: f64) -> Result<[f64; 4]> {
    let mut record = [0.; 4];
    for (i, port) in record.iter_mut().enumerate() {
        *port = round_trip(frames, start, travel, i)?;
    }
    Ok(record)
}

pub(super) fn round_trip(frames: &[Frame], start: f64, travel: f64, arm: usize) -> Result<f64> {
    let source = at(frames, start);
    let reflection = hit(frames, start, source.centre, travel, |f| f.ends[arm])?;
    let end = hit(
        frames,
        reflection,
        at(frames, reflection).ends[arm],
        travel,
        |f| f.centre,
    )?;
    Ok(at(frames, end).turns - source.turns)
}

#[derive(Clone, Copy)]
struct Trial {
    mesh: Mesh,
    twist: f64,
    centred: bool,
    fraction: f64,
    seed: Seed,
    cohesion: f64,
}

const FLASHES: usize = 32;

impl Trial {
    fn measure(self, id: &mut usize, log: bool, speeds: &[f64]) -> Result {
        let Self {
            mesh,
            twist,
            centred,
            fraction,
            seed,
            cohesion,
        } = self;
        let space = seed.prepare(
            mesh,
            Law {
                cohesion,
                ..Law::default()
            },
            twist,
        )?;
        let frames = trace(mesh, space, fraction, centred, 7.5)?;
        let t0 = launch(&frames, 2.)?;
        let t1 = launch(&frames, 6.)?;
        let span = (t1 - t0) * mesh.dt();
        let speed = (at(&frames, t1).centre[0] - at(&frames, t0).centre[0]) / span;
        let period = span / 4.;
        let radius = frames[0].radii().iter().sum::<f64>() / 4.;
        let fixed: Vec<_> = frames.iter().map(|f| f.rigid(radius)).collect();
        for &c in speeds {
            for (support, path) in [("fixed", &fixed), ("carried", &frames)] {
                *id += 1;
                let mut s = Summary::default();
                let (mut rx, mut ry) = (0., 0.);
                for k in 0..FLASHES {
                    let turn = 2. + 4. * k as f64 / FLASHES as f64;
                    let start = launch(path, turn)?;
                    let [a, b, d, e] = at(path, start).radii();
                    rx += (a + b) * 0.5;
                    ry += (d + e) * 0.5;
                    let record = flight(path, start, c * mesh.dt())?;
                    s.add(record);
                    if log {
                        let [xp, xm, yp, ym] = record;
                        println!("{id},{turn},{xp:.12},{xm:.12},{yp:.12},{ym:.12}");
                    }
                }
                if !log {
                    let n = FLASHES as f64;
                    let placement = if centred { "centroid" } else { "imprint" };
                    println!("{id},{seed:?},{cohesion},{},{},{},{twist},{placement},{fraction},{c},{support},{speed:.7},{period:.7},{:.7},{:.7},{}",
                        mesh.cells,mesh.steps,mesh.width,rx/n,ry/n,s.csv());
                }
            }
        }
        Ok(())
    }
}

pub(super) fn experiment(log: bool) -> Result {
    if log {
        println!("{HEADER}");
    } else {
        println!("run,seed,cohesion,cells_per_unit,steps_per_unit,span,twist,placement,initial_fraction,c,support,speed,period,x_radius,y_radius,{COLUMNS}");
    }
    let baseline = Trial {
        mesh: Mesh::new(2, 8, 80),
        twist: 0.35,
        centred: true,
        fraction: 0.5,
        cohesion: 0.,
        seed: Seed::Packet,
    };
    let mut id = 0;
    for twist in [0., 0.15, -0.35, 0.55] {
        Trial { twist, ..baseline }.measure(&mut id, log, &[1.])?;
    }
    baseline.measure(&mut id, log, &[1., 0.8, 1.25])?;
    Trial {
        centred: false,
        ..baseline
    }
    .measure(&mut id, log, &[1.])?;
    for fraction in [0.3, 0.7] {
        Trial {
            fraction,
            ..baseline
        }
        .measure(&mut id, log, &[1.])?;
    }
    for mesh in [
        Mesh::new(2, 16, 80),
        Mesh::new(3, 12, 80),
        Mesh::new(4, 16, 80),
    ] {
        Trial { mesh, ..baseline }.measure(&mut id, log, &[1.])?;
    }
    for cohesion in [0.125, 0.25] {
        Trial {
            cohesion,
            ..baseline
        }
        .measure(&mut id, log, &[1.])?;
    }
    for (seed, twist) in [(Seed::PairX, 0.), (Seed::PairY, 0.), (Seed::PairX, 0.15)] {
        Trial {
            seed,
            twist,
            mesh: Mesh::new(2, 8, 152),
            ..baseline
        }
        .measure(&mut id, log, &[1.])?;
    }
    Trial {
        seed: Seed::PairX,
        twist: 0.,
        mesh: Mesh::new(3, 12, 136),
        ..baseline
    }
    .measure(&mut id, log, &[1.])?;
    for mesh in [Mesh::new(2, 8, 80), Mesh::new(3, 12, 80)] {
        Trial {
            twist: 0.6,
            mesh,
            ..baseline
        }
        .measure(&mut id, log, &[1.])?;
    }
    // Same age and total spin. A twist during formation versus a single
    // push applied after twelve units of undriven evolution.
    for mesh in [Mesh::new(2, 8, 80), Mesh::new(3, 12, 80)] {
        for (twist, push) in [(0., 0.), (0.15, 0.), (0., 0.55), (0., -0.55)] {
            Trial {
                mesh,
                seed: Seed::After12(push),
                twist,
                ..baseline
            }
            .measure(&mut id, log, &[1.])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_crossings_follow_a_moving_receiver() -> Result {
        // A synthetic trajectory checks just the optics and the dial.
        let frames: Vec<_> = (0..=12)
            .map(|i| {
                let s = i as f64;
                Frame {
                    centre: [s * 0.25, 0.],
                    ends: [[0.; 2]; 4],
                    turns: s * 0.5,
                }
                .rigid(2.)
            })
            .collect();
        let start = launch(&frames, 0.15)?;
        let [a, b, c, d] = flight(&frames, start, 1.)?;
        assert!((a - (1. / 0.75 + 1. / 1.25)).abs() < 1e-12);
        assert!((a - b).abs() < 1e-12);
        assert!((c - d).abs() < 1e-12);
        assert!(a > c);
        assert!(flight(&frames, start, 0.2).is_err());
        assert!(flight(&frames, 11., 1.).is_err());
        Ok(())
    }

    #[test]
    fn reversing_the_drive_interchanges_the_ends_without_fixing_a_speed() -> Result {
        let mesh = Mesh::new(1, 6, 32);
        let trial = |k| -> Result<_> {
            let l = Seed::Packet.prepare(mesh, Law::default(), k)?;
            let f = trace(mesh, l, 0.5, true, 2.)?;
            let t = launch(&f, 1.)?;
            Ok((at(&f, t).centre[0], flight(&f, t, mesh.dt())?))
        };
        let (right, [a, b, c, d]) = trial(0.28)?;
        let (left, [aa, bb, cc, dd]) = trial(-0.28)?;
        assert!(right > 0.5 && left < -0.5);
        for (x, y) in [(right, -left), (a, bb), (b, aa), (c, cc), (d, dd)] {
            assert!((x - y).abs() < 1e-10);
        }
        Ok(())
    }
}
