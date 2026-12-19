//! Measure actual transverse pulses between the transported marks.
//! Independent small-signal channels separate replies from the initial
//! flash. The mechanical background and labels are shared to zeroth order.
use super::{
    instrument::{at, launch, trace, Frame, Point, Seed},
    Lattice, Law, Mesh, Result,
};

#[derive(Clone, Copy)]
struct Probe {
    epsilon: f64,
    threshold: f64,
    radius: f64,
    fixed: bool,
}

impl Probe {
    fn tip(self, space: &mut Lattice, at: Point) -> Result {
        space.kick(|x, y, s| {
            let r2 = (x - at[0]).powi(2) + (y - at[1]).powi(2);
            let aperture = (1. - r2 / self.radius.powi(2)).max(0.).powi(2);
            [0., 0., self.epsilon * aperture * s.amplitude2(), 0.]
        })
    }
}

struct Bench<'a> {
    mesh: Mesh,
    path: &'a [Frame],
    anchor: usize,
    dark: &'a Lattice,
    probe: Probe,
}

impl Bench<'_> {
    // A fresh channel has the unperturbed field at the actual emission
    // event. Neither the time of reception nor a signal speed is supplied.
    fn send<const N: usize>(
        &self,
        start: f64,
        source: Point,
        receivers: impl Fn(Frame) -> [Point; N],
    ) -> Result<[Option<f64>; N]> {
        self.send_signed(start, source, receivers, 1.)
    }

    fn send_signed<const N: usize>(
        &self,
        start: f64,
        source: Point,
        receivers: impl Fn(Frame) -> [Point; N],
        sense: f64,
    ) -> Result<[Option<f64>; N]> {
        let mut signal = self.dark.clone();
        self.mesh
            .integrate(&mut signal, start as usize - self.anchor)?;
        let dt = self.mesh.dt();
        if start.fract() > 0. {
            signal.step(dt * start.fract())?;
        }
        self.probe.tip(&mut signal, source)?;
        let mut result = [None; N];
        let mut previous = [0.; N]; // no initial velocity in the transverse channel
        let mut last = start;
        let limit = self.probe.epsilon * self.probe.threshold;
        for i in (start as usize + 1)..self.path.len() {
            signal.step(dt * (i as f64 - last))?;
            for (j, p) in receivers(self.path[i]).into_iter().enumerate() {
                if result[j].is_some() {
                    continue;
                }
                let reading = signal.read(p).ok_or("receiver outside field")?;
                if reading.spin * sense <= 0.01 {
                    return Err("receiver lost its material support");
                }
                let v = reading.signal;
                if v.abs() >= limit {
                    let f = (limit.copysign(v) - previous[j]) / (v - previous[j]);
                    result[j] = Some(last + f * (i as f64 - last));
                }
                previous[j] = v;
            }
            if result.iter().all(Option::is_some) {
                break;
            }
            last = i as f64;
        }
        Ok(result)
    }

    fn expose(&self, start: f64) -> Result<[Option<f64>; 6]> {
        let origin = at(self.path, start);
        let outbound = self.send(start, origin.centre, |f| f.ends)?;
        let mut book = [None; 6];
        for (i, hit) in outbound.into_iter().enumerate() {
            if let Some(flash) = hit {
                let position = at(self.path, flash).ends[i];
                let [back] = self.send(flash, position, |f| [f.centre])?;
                book[i] = back;
                // As in observer_sheet, the first local X+ or Y+ return
                // immediately starts the next flash on that same arm.
                if let (0 | 2, Some(t)) = (i, back) {
                    let [reply] = self.send(t, at(self.path, t).centre, |f| [f.ends[i]])?;
                    if let Some(u) = reply {
                        [book[4 + i / 2]] =
                            self.send(u, at(self.path, u).ends[i], |f| [f.centre])?;
                    }
                }
            }
        }
        Ok(book.map(|r| r.map(|t| at(self.path, t).turns - origin.turns)))
    }
}

// One bidirectional exchange between *oppositely* rotating ends. The
// unlit copy is supplied at floor(start), in the local window's indexing.
// Each leg has a fresh transverse channel as in the four-arm experiment.
pub(super) fn between(
    mesh: Mesh,
    path: &[Frame],
    dark: &Lattice,
    start: f64,
    sense: f64,
    epsilon: f64,
    threshold: f64,
) -> Result<[Option<f64>; 2]> {
    let bench = Bench {
        mesh,
        path,
        anchor: start as usize,
        dark,
        probe: Probe {
            epsilon,
            threshold,
            radius: 1.25,
            fixed: false,
        },
    };
    let origin = at(path, start);
    let [out] = bench.send_signed(start, origin.centre, |f| [f.ends[0]], -sense)?;
    let back = if let Some(t) = out {
        let [hit] = bench.send_signed(t, at(path, t).ends[0], |f| [f.centre], sense)?;
        hit
    } else {
        None
    };
    Ok([out, back].map(|r| r.map(|t| at(path, t).turns - origin.turns)))
}

// Only two flashes are sent on each arm. Do not infer a zero count
// from a missing return at the end of the observation.
fn counts(arm: [Option<f64>; 2], ticks: [Option<f64>; 2]) -> [String; 2] {
    ticks.map(|tick| {
        if let (Some(end), [Some(first), Some(second)]) = (tick, arm) {
            [first, second]
                .into_iter()
                .filter(|t| *t <= end + 1e-10)
                .count()
                .to_string()
        } else {
            String::new()
        }
    })
}

fn record(mesh: Mesh, twist: f64, coupling: f64, turn: f64, probes: &[Probe]) -> Result {
    from_seed(mesh, Seed::Packet, twist, coupling, turn, probes)
}

fn from_seed(
    mesh: Mesh,
    seed: Seed,
    twist: f64,
    coupling: f64,
    turn: f64,
    probes: &[Probe],
) -> Result {
    let law = Law {
        coupling,
        ..Law::default()
    };
    let mut dark = seed.prepare(mesh, law, twist)?;
    let path = trace(mesh, dark.clone(), 0.5, true, turn + 2.)?;
    let start = launch(&path, turn)?;
    let anchor = start as usize;
    mesh.integrate(&mut dark, anchor)?;
    let finish = launch(&path, turn + 2.)?;
    let velocity =
        (at(&path, finish).centre[0] - at(&path, start).centre[0]) / ((finish - start) * mesh.dt());
    let radius = path[0].radii().iter().sum::<f64>() / 4.;
    let fixed: Vec<_> = path.iter().map(|f| f.rigid(radius)).collect();
    for &probe in probes {
        let (support, frames) = if probe.fixed {
            ("fixed", &fixed)
        } else {
            ("carried", &path)
        };
        let bench = Bench {
            mesh,
            path: frames,
            anchor,
            dark: &dark,
            probe,
        };
        let book = bench.expose(start)?;
        let contrast = if let [Some(a), Some(b), Some(c), Some(d), ..] = book {
            format!("{:.8}", 2. * (a + b - c - d) / (a + b + c + d))
        } else {
            String::new()
        };
        let [x1, x2] = counts([book[0], book[4]], [book[2], book[5]]);
        let [y1, y2] = counts([book[2], book[5]], [book[0], book[4]]);
        let [xp, xm, yp, ym, xp2, yp2] =
            book.map(|r| r.map(|v| format!("{v:.8}")).unwrap_or_default());
        println!(
            "{seed:?},{},{},{},{twist},{velocity:.7},{support},{coupling},{turn},{},{},{},{xp},{xm},{yp},{ym},{contrast},{xp2},{yp2},{x1},{x2},{y1},{y2}",
            mesh.cells, mesh.steps, mesh.width, probe.epsilon, probe.radius, probe.threshold
        );
    }
    Ok(())
}

pub(super) fn experiment() -> Result {
    println!("seed,cells_per_unit,steps_per_unit,span,twist,speed,support,coupling,launch_turn,tip,radius,threshold,x_plus,x_minus,y_plus,y_minus,contrast,x_second,y_second,x_at_y1,x_at_y2,y_at_x1,y_at_x2");
    let mesh = Mesh::new(3, 12, 56);
    let reference = Probe {
        epsilon: 0.01,
        threshold: 0.005,
        radius: 1.25,
        fixed: false,
    };
    let thresholds = [0.0025, 0.005, 0.01, 0.02, 0.04].map(|threshold| Probe {
        threshold,
        ..reference
    });
    for twist in [0., 0.35] {
        record(mesh, twist, 0.45, 2., &thresholds)?;
    }
    record(mesh, -0.35, 0.45, 2., &[reference])?;
    record(mesh, 0.35, 0., 2., &[reference])?;
    record(
        mesh,
        0.35,
        0.45,
        2.,
        &[
            Probe {
                epsilon: 0.005,
                ..reference
            },
            Probe {
                epsilon: 0.001,
                ..reference
            },
            Probe {
                radius: 1.,
                ..reference
            },
            Probe {
                radius: 0.75,
                ..reference
            },
        ],
    )?;
    for turn in [2.25, 2.5, 2.75, 3.] {
        record(mesh, 0.35, 0.45, turn, &[reference])?;
    }
    for test in [
        Mesh::new(2, 8, 56),
        Mesh::new(3, 24, 56),
        Mesh::new(4, 16, 56),
        Mesh::new(5, 20, 56),
    ] {
        record(
            test,
            0.35,
            0.45,
            2.,
            &[
                reference,
                Probe {
                    radius: 0.75,
                    ..reference
                },
            ],
        )?;
    }
    for twist in [0.6, -0.6] {
        record(
            mesh,
            twist,
            0.45,
            2.,
            &[
                reference,
                Probe {
                    threshold: 0.0025,
                    ..reference
                },
                Probe {
                    radius: 0.75,
                    ..reference
                },
            ],
        )?;
    }
    for twist in [0.35, 0.6] {
        record(
            mesh,
            twist,
            0.45,
            2.,
            &[Probe {
                fixed: true,
                ..reference
            }],
        )?;
    }
    for test in [Mesh::new(2, 8, 56), Mesh::new(4, 16, 56)] {
        record(
            test,
            0.6,
            0.45,
            2.,
            &[
                reference,
                Probe {
                    threshold: 0.0025,
                    ..reference
                },
            ],
        )?;
    }
    from_seed(
        Mesh::new(3, 12, 128),
        Seed::PairY,
        0.,
        0.45,
        2.,
        &[reference],
    )?;
    for seed in [Seed::PairX, Seed::PairY] {
        from_seed(
            Mesh::new(2, 8, 128),
            seed,
            0.,
            0.45,
            2.,
            &[
                reference,
                Probe {
                    radius: 0.75,
                    ..reference
                },
            ],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_returns(g: f64) -> Result<[Option<f64>; 6]> {
        let mesh = Mesh::new(1, 6, 28);
        let dark = mesh.packet(
            Law {
                coupling: g,
                ..Law::default()
            },
            2.6,
            0.,
            Some(16.),
        )?;
        let path = trace(mesh, dark.clone(), 0.5, true, 1.25)?;
        let bench = Bench {
            mesh,
            path: &path,
            dark: &dark,
            anchor: 0,
            probe: Probe {
                epsilon: 0.01,
                threshold: 0.005,
                radius: 1.25,
                fixed: false,
            },
        };
        bench.expose(0.)
    }

    #[test]
    fn the_echo_requires_conversion_and_restarts_only_after_a_return() -> Result {
        assert_eq!(first_returns(0.)?, [None; 6]);
        let echoes = first_returns(0.45)?;
        let [x, back, y, down, xx, yy] = echoes.map(Option::unwrap);
        assert!(x > 0. && xx > x);
        for other in [back, y, down] {
            assert!((other - x).abs() < 1e-10);
        }
        assert!((xx - yy).abs() < 1e-10);
        assert_eq!(counts([Some(x), Some(xx)], [Some(y), Some(yy)]), ["1", "2"]);
        Ok(())
    }
}
