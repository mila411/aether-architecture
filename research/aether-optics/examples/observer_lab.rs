//! Emit a blind count table, a separate experimenter's key, or a two-mode
//! control. The optical bench never calls the monochromatic estimator.

use aether_optics::{
    observer::{Bench, Ruler},
    Material, Wind, C,
};
use std::{
    error::Error,
    io::{self, Write},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LIGHT: Material = Material::REFERENCE;
const TICKS: u16 = 4095;

#[derive(Clone, Copy)]
enum Support {
    Rigid,
    Relax(f64),
    Held, // Clamp the shape prepared during an earlier transverse motion.
}
use Support::{Held, Relax, Rigid};

struct Case {
    name: &'static str,
    velocity: [f64; 2],
    drift: [f64; 2],
    angle: f64,
    support: Support,
    ticks: u16,
}

impl Case {
    fn new(name: &'static str, v: f64, support: Support) -> Self {
        Self {
            name,
            velocity: [v, 0.],
            drift: [0.; 2],
            angle: 0.,
            support,
            ticks: TICKS,
        }
    }

    fn bench(&self) -> Result<Bench> {
        Ok(Bench::new(
            LIGHT,
            Wind::new(self.drift[0], self.drift[1])?,
            self.velocity,
            self.angle.to_radians(),
            1.,
        )?)
    }

    fn write(&self, out: &mut impl Write, key: bool, mode: Option<Material>) -> Result<()> {
        let lab = self.bench()?;
        let (label, b, prepared) = match self.support {
            Rigid => ("rigid", 0., None),
            Relax(b) => ("relax", b, Some(lab.relax(Material::new(1., b * b)?)?)),
            Held => {
                let prior = Bench::new(LIGHT, Wind::STILL, [0., 0.6], 0., 1.)?;
                ("held", 1., Some(prior.relax(LIGHT)?))
            }
        };
        let ruler = prepared.map_or(Ruler::RIGID, |p| p.ruler);
        let probe = lab.light(ruler)?;
        if key {
            let [vx, vy] = self.velocity;
            let [wx, wy] = self.drift;
            let [xx, xy] = ruler.mark([1., 0.]);
            let [yx, yy] = ruler.mark([0., 1.]);
            let [[go, back], _, [up, down], _] = probe.legs_seconds();
            let (steps, energy, residual) =
                prepared.map_or((0, 0., 0.), |p| (p.steps, p.initial_energy, p.residual));
            writeln!(
                out,
                concat!(
                    "{},{},{},{},{},{},{},{},{},",
                    "{:.10},{:.10},{:.10},{:.10},{},{:.8e},{:.8e},",
                    "{:.10},{:.10},{:.10},{:.10},{:.10}"
                ),
                self.name,
                self.ticks,
                vx,
                vy,
                wx,
                wy,
                self.angle,
                label,
                b,
                xx,
                xy,
                yx,
                yy,
                steps,
                energy,
                residual,
                probe.clock_seconds() * C,
                go * C,
                back * C,
                up * C,
                down * C
            )?;
        } else {
            let mut expose = |optics: aether_optics::observer::Optics| -> Result<()> {
                let log = optics.expose(self.ticks)?;
                let [x, d, y, a] = log.returns;
                writeln!(out, "{},{x},{d},{y},{a}", log.ticks)?;
                Ok(())
            };
            expose(probe)?;
            if let Some(b) = mode {
                expose(lab.exchange(ruler, LIGHT, b)?)?;
                expose(lab.exchange(ruler, b, LIGHT)?)?;
                expose(lab.exchange(ruler, b, b)?)?;
            }
        }
        Ok(())
    }
}

fn cases() -> Vec<Case> {
    let mut trials = vec![
        Case::new("rest", 0., Rigid),
        Case::new("forward", 0.6, Rigid),
        Case::new("reverse", -0.6, Rigid),
        Case::new("matched", 0.6, Relax(1.)),
        Case::new("matched_reverse", -0.6, Relax(1.)),
        Case {
            velocity: [0.3, -0.1],
            drift: [0.3, -0.1],
            ..Case::new("comoving", 0., Rigid)
        },
        Case {
            velocity: [0.7, -0.1],
            drift: [0.1, -0.1],
            ..Case::new("boost", 0., Rigid)
        },
        Case::new("held_at_rest", 0., Held),
        Case::new("faster_bonds", 0.6, Relax(1.25)),
        Case::new("slower_bonds", 0.6, Relax(0.8)),
        Case {
            angle: 45.,
            ..Case::new("blind_pair", 0.6, Rigid)
        },
        Case {
            angle: -31.,
            ..Case::new("oblique", 0.6, Rigid)
        },
        Case {
            angle: -31.,
            ..Case::new("oblique_matched", 0.6, Relax(1.))
        },
        Case::new("small", 1e-4, Rigid),
        Case {
            ticks: 65535,
            ..Case::new("small_long", 1e-4, Rigid)
        },
        Case {
            velocity: [0.48, 0.36],
            ..Case::new("slant", 0., Relax(1.))
        },
        Case {
            velocity: [-0.48, -0.36],
            ..Case::new("slant_reverse", 0., Relax(1.))
        },
    ];
    for ticks in [31, 255, 4095, 65535] {
        for (name, v, angle) in [("resolution", 0.02, 0.), ("oblique_resolution", 0.6, -31.)] {
            trials.push(Case {
                ticks,
                angle,
                ..Case::new(name, v, Rigid)
            });
        }
    }
    trials
}

// The observer has no access to the coordinates used here to build the
// paths. Compare two pairs of marked edges and two reversible polygons.
fn paths(out: &mut impl Write) -> Result<()> {
    writeln!(out,"case,vx,mask,ticks,x_near,x_far,y_near,y_far,triangle,reversed_triangle,loop,reversed_loop")?;
    for (name, v) in [("rest", 0.), ("forward", 0.6), ("reverse", -0.6)] {
        let bench = Bench::new(LIGHT, Wind::STILL, [v, 0.], 0., 1.)?;
        let body = bench.relax(LIGHT)?.ruler;
        let x = body.mark([1., 0.]);
        let y = body.mark([0., 1.]);
        let [p, q, r] = [[0.5, 0.125], [0.9, 1.], [0.1, 1.2]].map(|e| body.mark(e));
        let polygons =
            bench.circuits(body, [&[x, y][..], &[y, x], &[p, q, r], &[r, q, p]], TICKS)?;
        for (mask, rim) in [("follows", body), ("fixed", Ruler::RIGID)] {
            let edge = |centre: [f64; 2], e| {
                let delta = rim.mark(e);
                [centre[0] + delta[0], centre[1] + delta[1]]
            };
            let edges = bench.circuits(
                body,
                [
                    &[edge(x, [-0.1, 0.])],
                    &[edge(x, [0.1, 0.])],
                    &[edge(y, [0., -0.1])],
                    &[edge(y, [0., 0.1])],
                ],
                TICKS,
            )?;
            write!(out, "{name},{v},{mask},{TICKS}")?;
            for n in edges.returns.into_iter().chain(polygons.returns) {
                write!(out, ",{n}")?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}

fn propagation(arg: &str) -> Result<Material> {
    let v: f64 = arg.parse()?;
    if v <= 0. {
        return Err("expected positive speed".into());
    }
    Ok(Material::new(1., v * v)?)
}

fn main() -> Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--paths"] {
        paths(&mut out)?;
        out.flush()?;
        return Ok(());
    }
    let (mode, rest) = match args.as_slice() {
        [f, v, rest @ ..] if f == "--second" => (Some(propagation(v)?), rest),
        rest => (None, rest),
    };
    let (key, trials) = match rest {
        [] => (false, cases()),
        [f] if f == "--key" && mode.is_none() => (true, cases()),
        [f, x, y, angle, support, ticks] if f == "--trial" => {
            let support = if support == "rigid" {
                Rigid
            } else {
                Relax(propagation(support)?.speed())
            };
            let trial = Case {
                velocity: [x.parse()?, y.parse()?],
                angle: angle.parse()?,
                ticks: ticks.parse()?,
                ..Case::new("custom", 0., support)
            };
            (false, vec![trial])
        }
        _ => {
            return Err(concat!(
                "observer_lab [--second speed] [--trial vx vy bearing_deg ",
                "rigid|binding_speed ticks] or observer_lab --key | --paths"
            )
            .into())
        }
    };
    if key {
        writeln!(
            out,
            concat!(
                "case,ticks,vx,vy,wind_x,wind_y,bearing_deg,support,binding_speed,",
                "xx,xy,yx,yy,updates,initial_energy,residual,clock_period,x_go,x_back,y_go,y_back"
            )
        )?;
    } else {
        let header = if mode.is_some() {
            "ticks_aa_ab_ba_bb"
        } else {
            "ticks"
        };
        writeln!(out, "{header},x,diagonal,y,anti")?;
    }
    for case in trials {
        case.write(&mut out, key, mode)?;
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_records_replay_without_the_experimenters_key() -> Result<()> {
        let fixtures = [
            (
                None,
                include_str!("../../../docs/records/observer_counts.csv"),
            ),
            (
                Some(Material::new(1., 0.64)?),
                include_str!("../../../docs/records/observer_colours.csv"),
            ),
        ];
        for (mode, fixture) in fixtures {
            let mut data = Vec::new();
            for case in cases() {
                case.write(&mut data, false, mode)?;
            }
            let actual = std::str::from_utf8(&data)?;
            assert!(actual.lines().eq(fixture.lines().skip(1)));
        }
        Ok(())
    }
}
