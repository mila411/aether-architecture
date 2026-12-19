//! A null test for a centred past. Swap X and Y while the entire ruler
//! lies on the Z axis. The late illumination is odd under that exchange.
use super::{
    encode, number, optical, planar, plane_peak, record,
    twins::{follow, Gaps, Twin},
    Instrument, Output, Preparation, LIMIT,
};
use crate::{
    apparatus::{Mesh, Ruler, MID},
    illumination::{pulse, Past},
    receiver::Receiver,
    record::rms,
    Result,
};
use aether_optics::matter::{Site, Volume};

#[path = "delay.rs"]
pub mod delay;

const WAIT: usize = 8;
const LAB: &str = concat!(
    "side,width,ticks,seed,g,past,amplitude,pre_optical,local_gap,clock_gap,length_gap,",
    "position_gap,current_gap,keep,strength,imbalance,",
    "column_change,intervention,asymmetry,launch,work,peak_rate,peak_tilt,",
    "excursion,fixed_m,unfinished"
);

#[derive(Clone, Copy)]
enum Keep {
    Live,
    Planar,
    Mean,
    Near,
    Far,
}

fn exchange(i: usize, n: usize) -> usize {
    i / (n * n) * n * n + i % n * n + i / n % n
}

fn internal(s: Site) -> [f64; 4] {
    [s.q[0], s.q[1], s.p[0], s.p[1]]
}

fn gap(a: Site, b: Site) -> f64 {
    internal(a)
        .into_iter()
        .zip(internal(b))
        .map(|(x, y)| (x - y).abs())
        .fold(0., f64::max)
}

impl Keep {
    fn name(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Planar => "planar",
            Self::Mean => "mean",
            Self::Near => "near",
            Self::Far => "far",
        }
    }

    // In a diagnostic copy, remove axial motion, then retain a fraction
    // of the part of (x,y,px,py) that changes under X <-> Y. The mean is
    // symmetric, and on the entire Z axis it is the original state.
    fn apply(self, v: &Volume) -> Result<Volume> {
        match self {
            Self::Live => return Ok(v.clone()),
            Self::Planar => return planar(v),
            _ => (),
        }
        let n = v.side();
        let mut i = 0;
        Volume::from_fn(n, v.spacing(), v.law(), |[x, y, _]| {
            let a = internal(v.sites()[i]);
            let b = internal(v.sites()[exchange(i, n)]);
            i += 1;
            let t = (x.hypot(y) - 2.).clamp(0., 1.);
            let outer = t * t * (3. - 2. * t);
            let fraction = match self {
                Self::Mean => 0.,
                Self::Near => 1. - outer,
                Self::Far => outer,
                _ => unreachable!(),
            };
            let [x, y, px, py] =
                std::array::from_fn(|j| 0.5 * (a[j] + b[j]) + 0.5 * fraction * (a[j] - b[j]));
            Site {
                q: [x, y, 0.],
                p: [px, py, 0.],
                ..Site::default()
            }
        })
    }
}

#[derive(Clone, Copy)]
struct Cross {
    strength: f64,
    imbalance: f64,
}

impl Cross {
    const BALANCED: Self = Self {
        strength: 0.01,
        imbalance: 0.,
    };

    fn send(self, v: &mut Volume) -> Result {
        v.kick(|[x, y, z], _| {
            let pair = |a: f64, b: f64| pulse(a - 4.5, b, z) + pulse(a + 4.5, b, z);
            let rate = self.strength * (pair(x, y) - (1. + self.imbalance) * pair(y, x));
            [0., 0., 0., rate]
        })
    }
}

struct Trial<'a> {
    tag: &'a str,
    field: &'a Volume,
    eye: Instrument,
    mesh: Mesh,
    delay: usize,
    output: Output,
}

impl Trial<'_> {
    fn expose(&self, keep: Keep, cross: Cross) -> Result {
        let mut v = keep.apply(self.field)?;
        let mut eye = self.eye;
        let mut change = 0_f64;
        let mut asymmetry = 0_f64;
        for (i, &s) in v.sites().iter().enumerate() {
            let j = exchange(i, v.side());
            asymmetry = asymmetry.max(gap(s, v.sites()[j]));
            if i % v.side() == v.side() / 2 && i / v.side() % v.side() == v.side() / 2 {
                change = change.max(gap(s, self.field.sites()[i])).max(optical(s));
            }
        }
        if change != 0. {
            return Err("the intervention altered the column");
        }
        let before = v.balance().energy();
        let intervention = before - self.field.balance().energy();
        cross.send(&mut v)?;
        let launch = eye
            .ruler
            .sample(&v)?
            .into_iter()
            .map(|r| optical(r.site))
            .fold(0., f64::max);
        if launch != 0. {
            return Err("source overlaps the observer");
        }
        let work = v.balance().energy() - before;
        let mut rate = 0_f64;
        let mut excursion = 0_f64;
        let dt = self.mesh.dt();
        for i in 1..=LIMIT * self.mesh.ticks {
            eye.ruler.step(&mut v, dt)?;
            eye.observe(&v, self.delay as f64 + i as f64 * dt)?;
            rate = rate.max(v.sites()[v.sites().len() / 2].rate.abs());
            let [x, y, z] = eye.ruler.0[MID];
            excursion = excursion.max(x.hypot(y).hypot(z));
        }
        let fixed = eye.fixed[MID]
            .trace()
            .map_or(String::new(), |s| number(rms(s)));
        let unfinished = eye.eyes.iter().filter(|e| e.incomplete()).count();
        let data = [
            change,
            intervention,
            asymmetry,
            launch,
            work,
            rate,
            eye.middle,
            excursion,
        ]
        .map(number)
        .join(",");
        let tag = format!(
            "{},{},{},{}",
            self.tag,
            keep.name(),
            cross.strength,
            cross.imbalance
        );
        self.output.write(
            &encode(eye.eyes.map(Receiver::trace)),
            &format!("{tag},{data},{fixed},{unfinished}"),
        );
        Ok(())
    }
}

// Early time histories are compared only by the experimenter. The
// optical records contain no field, clock or ruler differences.
pub fn run(prep: Preparation, output: Output, suite: &str) -> Result {
    let mesh = prep.setup.mesh;
    let seed = prep.setup.seed;
    let g = prep.setup.coupling;
    let design = format!("{},{},{},{seed},{g}", mesh.n, mesh.width, mesh.ticks);
    let ruler = Ruler::form(&prep.v)?;
    let origin = Twin::attach(prep.v, ruler)?;
    let balanced = Cross::BALANCED;
    if suite != "axes-scale" {
        let mut blank = origin.clone();
        for i in 1..=WAIT * mesh.ticks {
            blank.body.ruler.step(&mut blank.world, mesh.dt())?;
            blank.body.observe(&blank.world, i as f64 * mesh.dt())?;
        }
        let tag = format!("{design},none,0,{},,,,,", blank.body.peak);
        let control = Trial {
            tag: &tag,
            field: &blank.world,
            eye: blank.body,
            delay: WAIT,
            mesh,
            output,
        };
        control.expose(Keep::Live, balanced)?;
        if suite == "axes" || suite == "axes-coarse" {
            control.expose(
                Keep::Live,
                Cross {
                    imbalance: 0.0001,
                    ..balanced
                },
            )?;
        }
    }
    let amplitudes: &[f64] = if suite == "axes-scale" {
        &[0.5, 1., 2.]
    } else {
        &[1.]
    };
    for &amplitude in amplitudes {
        let mut pair = [origin.clone(), origin.clone()];
        pair[1].exchange_xy = true;
        for t in &mut pair {
            Past {
                amplitude,
                offset: 0.,
                delay: WAIT,
            }
            .across(&mut t.world, t.exchange_xy)?;
            if plane_peak(&t.world, t.exchange_xy) != 0. {
                return Err("early source on the dark plane");
            }
        }
        let Gaps {
            local,
            clock,
            length,
            position,
            flux,
            ..
        } = follow(&mut pair, mesh.ticks, 0, WAIT)?;
        let gaps = [local, clock, length, position, flux].map(number).join(",");
        for (past, twin) in ["x", "y"].into_iter().zip(&pair) {
            if twin.body.peak != 0. {
                return Err("received early light");
            }
            let tag = format!("{design},{past},{amplitude},0,{gaps}");
            let trial = Trial {
                tag: &tag,
                field: &twin.world,
                eye: twin.body,
                delay: WAIT,
                mesh,
                output,
            };
            trial.expose(Keep::Live, balanced)?;
            if past == "y" {
                continue;
            }
            match suite {
                "axes-scale" => {
                    for strength in [0.005, 0.02] {
                        trial.expose(
                            Keep::Live,
                            Cross {
                                strength,
                                ..balanced
                            },
                        )?;
                    }
                }
                "axes-coarse" | "axes" | "axes-fine" => {
                    for keep in [Keep::Planar, Keep::Mean, Keep::Near, Keep::Far] {
                        trial.expose(keep, balanced)?;
                    }
                    trial.expose(
                        Keep::Live,
                        Cross {
                            strength: 0.,
                            ..balanced
                        },
                    )?;
                }
                "axes-verify" | "axes-wide" | "axes-time" => {
                    trial.expose(Keep::Planar, balanced)?;
                    trial.expose(Keep::Mean, balanced)?;
                }
                _ => (),
            }
        }
    }
    Ok(())
}

pub fn header(output: Output) {
    output.write(&record::header(), LAB);
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_optics::matter::Law;

    #[test]
    fn the_far_copy_matches_the_mean_throughout_the_cylinder() {
        let v = Volume::from_fn(11, 0.9, Law::default(), |[x, y, z]| Site {
            q: [1. + 0.1 * x, 0.1 * z, 0.02 * x],
            p: [0.01 * x * y, 0.4 + 0.03 * y, 0.01 * x],
            w: 0.02 * x,
            rate: x,
        })
        .unwrap();
        let mean = Keep::Mean.apply(&v).unwrap();
        let far = Keep::Far.apply(&v).unwrap();
        let near = Keep::Near.apply(&v).unwrap();
        let mut changed = false;
        for (i, ([x, y, _], s)) in v.samples().enumerate() {
            let j = exchange(i, v.side());
            assert_eq!(exchange(j, v.side()), i);
            assert_eq!(mean.sites()[i], mean.sites()[j]);
            if x.hypot(y) <= 2. {
                assert_eq!(mean.sites()[i], far.sites()[i]);
            } else if x.hypot(y) >= 3. {
                assert_eq!(mean.sites()[i], near.sites()[i]);
                changed |= gap(mean.sites()[i], far.sites()[i]) > 1e-6;
            }
            if x == 0. && y == 0. {
                assert_eq!(s, far.sites()[i]);
                assert_eq!(s, near.sites()[i]);
            }
        }
        assert!(changed);
    }

    #[test]
    fn equal_local_histories_and_currents_reveal_the_axis_only_after_illumination() {
        let v = Volume::from_fn(15, 1., Law::default(), |_| Site {
            q: [1., 0., 0.],
            p: [0., 0.5_f64.sqrt(), 0.],
            ..Site::default()
        })
        .unwrap();
        // Tags in a uniform sample isolate the symmetry from formation.
        let ruler = Ruler([[0., 0., -2.], [0.; 3], [0., 0., 2.]]);
        let one = Twin::attach(v, ruler).unwrap();
        let mut pair = [one.clone(), one];
        pair[1].exchange_xy = true;
        for t in &mut pair {
            Past {
                amplitude: 1.,
                offset: 0.,
                delay: 4,
            }
            .across(&mut t.world, t.exchange_xy)
            .unwrap();
        }
        let g = follow(&mut pair, 5, 0, 4).unwrap();
        for d in [g.local, g.clock, g.length, g.position, g.flux] {
            assert_eq!(d, 0.);
        }
        let mut control = Keep::Mean.apply(&pair[0].world).unwrap();
        Cross::BALANCED.send(&mut control).unwrap();
        for t in &mut pair {
            assert_eq!(t.body.peak, 0.);
            Cross::BALANCED.send(&mut t.world).unwrap();
        }
        follow(&mut pair, 5, 4, 6).unwrap();
        for _ in 0..30 {
            control.step(0.2).unwrap();
            assert_eq!(optical(control.sites()[control.sites().len() / 2]), 0.);
        }
        let [a, b] = pair
            .each_ref()
            .map(|t| t.body.ruler.sample(&t.world).unwrap());
        assert!(pair[0].body.middle > 1e-9);
        for (u, v) in a.into_iter().zip(b) {
            assert!((u.site.q[2] + v.site.q[2]).abs() < 1e-13);
        }
    }
}
