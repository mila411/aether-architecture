//! Rotate an entire experiment on the *same* periodic square. Integer
//! wavevectors of the same norm have exactly the same physical wavelength.
//! A translating grid is equivalent to an opposite background drift in
//! this homogeneous, elastic weak-light control. The detector must move too.
use super::{elastic, hand, marks, num, periods, Check, Dials, AMPLITUDE, COLUMNS};
use aether_sea::{
    continuum::{Model, Pair, World},
    measure::Reading,
    prepare, Sea,
};
use std::f64::consts::TAU;

const WIDTH: f64 = 8.;
const AXIS: Pair = [5., 0.];
const TILTED: Pair = [4., 3.];

#[derive(Clone, Copy)]
struct Trial {
    n: usize,
    ticks: usize,
    wave: Pair,
    along: f64,
    across: f64,
    observer: f64,
    grid: f64,
    matched: bool,
}
impl Default for Trial {
    fn default() -> Self {
        Self {
            n: 32,
            ticks: 64,
            wave: AXIS,
            along: 0.4,
            across: 0.,
            observer: 0.,
            grid: 0.,
            matched: true,
        }
    }
}
impl Trial {
    fn heading(self) -> Pair {
        let [x, y] = self.wave;
        let length = x.hypot(y);
        [x / length, y / length]
    }

    fn flow(self) -> Pair {
        let [x, y] = self.heading();
        let w = self.along - self.grid;
        [w * x - self.across * y, w * y + self.across * x]
    }

    fn k(self) -> Pair {
        self.wave.map(|m| TAU * m / WIDTH)
    }

    // Symbol of the positive bond energy. Distinct from the centred
    // derivative used to transport light in continuum::World.
    fn spring(self) -> f64 {
        let h = WIDTH / self.n as f64;
        let [x, y] = self.k().map(|a| 2. * (0.5 * a * h).sin() / h);
        x.hypot(y)
    }

    fn prediction(self) -> f64 {
        let h = WIDTH / self.n as f64;
        let [x, y] = self.k();
        let [u, v] = self.flow();
        let doppler = (u * (x * h).sin() + v * (y * h).sin()) / h;
        let detector = (self.observer - self.grid) * x.hypot(y);
        (doppler - detector) / (elastic().light * self.spring())
    }

    fn launch(self, sign: f64) -> Check<Vec<Reading>> {
        self.inspect(sign, |_, _, _, _| {})
    }
    fn inspect(
        self,
        sign: f64,
        mut read: impl FnMut(usize, &Sea, f64, Reading),
    ) -> Check<Vec<Reading>> {
        let k = elastic();
        let (n, h) = (self.n, WIDTH / self.n as f64);
        let mut s = Sea::new([n; 2], h, k, |_, _| hand(k))?;
        let [x, y] = self.k();
        let omega = k.light
            * if self.matched {
                self.spring()
            } else {
                x.hypot(y)
            };
        prepare::excite(&mut s, |i, j| {
            let (sn, cs) = (h * (i as f64 * x + j as f64 * y)).sin_cos();
            (AMPLITUDE * cs, sign * omega * AMPLITUDE * sn)
        })?;
        let mut w = World::new(s, Model::default(), |_| ([0.; 2], self.flow()))?;
        let mut trace = Vec::new();
        let dt = 1. / self.ticks as f64;
        for j in 0..=2 * self.ticks {
            if j > 0 {
                w.step(dt)?;
            }
            let path = (self.observer - self.grid) * (j as f64 * dt) / h;
            let reading = sample(w.sea(), self.heading().map(|u| u * path));
            read(j, w.sea(), path, reading);
            trace.push(reading);
        }
        Ok(trace)
    }

    fn row(self, name: &str) -> Check {
        let d = Dials {
            a: self.launch(1.)?,
            b: self.launch(-1.)?,
        };
        let [x, y] = self.wave;
        let expected = (self.along - self.observer) / elastic().light;
        let delta = |target| num(periods(&d)[2].map(|v| v - target));
        println!(
            "{name},{},{},{},{},{x},{y},{},{},{},{},{},{},{:.10e},{expected:.10e},{},{}",
            self.n,
            WIDTH / self.n as f64,
            self.ticks,
            1. / self.ticks as f64,
            self.along,
            self.across,
            self.observer,
            self.grid,
            self.matched,
            marks(&d),
            self.prediction(),
            delta(self.prediction()),
            delta(expected)
        );
        Ok(())
    }
}

// A four-point cubic aperture along each axis. Local interpolation only,
// never a reconstruction from the known wavenumber or input phase.
fn sample(s: &Sea, p: Pair) -> Reading {
    let n = s.shape()[0];
    let stencil = |x: f64| {
        let t = x - x.floor();
        let i = (x.floor() as isize).rem_euclid(n as isize) as usize;
        [
            ((i + n - 1) % n, -t * (t - 1.) * (t - 2.) / 6.),
            (i, (t + 1.) * (t - 1.) * (t - 2.) / 2.),
            ((i + 1) % n, -(t + 1.) * t * (t - 2.) / 2.),
            ((i + 2) % n, (t + 1.) * t * (t - 1.) / 6.),
        ]
    };
    let mut a = Reading::default();
    for (y, b) in stencil(p[1]) {
        for (x, f) in stencil(p[0]) {
            let c = s.at(x, y).unwrap().n;
            a.clock[0] += b * f * c[0];
            a.clock[1] += b * f * c[1];
            a.tilt += b * f * c[2];
            a.light += b * f * c[3];
        }
    }
    a
}

fn header() {
    println!("case,n,h,ticks,dt,mx,my,along,across,observer,grid,matched,{COLUMNS},symbol,limit,minus_symbol,minus_limit");
}

pub(super) fn grid() -> Check {
    header();
    let base = Trial::default();
    for n in [16, 32, 64] {
        for wave in [AXIS, TILTED] {
            let t = Trial { n, wave, ..base };
            for u in [0.4, -0.4] {
                Trial { along: u, ..t }.row("parallel")?;
                Trial {
                    along: 0.,
                    across: u,
                    ..t
                }
                .row("normal")?;
            }
        }
    }
    for wave in [AXIS, TILTED, [4., -3.], [0., 5.]] {
        let t = Trial { wave, ..base };
        Trial { along: 0., ..t }.row("still")?;
        if wave[1] < 0. || wave[0] == 0. {
            t.row("rotate")?;
            Trial {
                along: 0.,
                across: 0.4,
                ..t
            }
            .row("rotate")?;
        }
    }
    for ticks in [32, 64, 128] {
        let t = Trial {
            wave: TILTED,
            ticks,
            ..base
        };
        t.row("time")?;
        Trial {
            along: 0.,
            across: 0.4,
            ..t
        }
        .row("time")?;
    }
    for n in [16, 32, 64] {
        Trial {
            n,
            wave: TILTED,
            matched: false,
            ..base
        }
        .row("same_launch")?;
    }
    Ok(())
}

pub(super) fn slide() -> Check {
    header();
    for n in [16, 32, 64] {
        let t = Trial {
            n,
            ..Trial::default()
        };
        for grid in [-0.4, 0., 0.4] {
            Trial { grid, ..t }.row("wind")?;
            Trial {
                grid,
                along: 0.,
                ..t
            }
            .row("still")?;
        }
        // Change only the external coordinate labels of a moving grid
        // trial. The two relative velocities entering the solver agree.
        Trial {
            grid: 0.,
            along: 0.,
            observer: -0.4,
            ..t
        }
        .row("relabel")?;
        Trial {
            grid: 0.,
            observer: 0.4,
            ..t
        }
        .row("riding")?;
    }
    Ok(())
}

// A space-time section through the actual World. Centre the aperture
// by a cyclic permutation. No estimate of velocity is taken from this image.
pub(super) fn strips() -> Check {
    use std::fmt::Write;
    println!("n,wind,grid,sign,step,turn,probe_cell,reading,strip");
    for n in [16, 32, 64] {
        for along in [0., 0.4] {
            for grid in [-0.4, 0., 0.4] {
                let t = Trial {
                    n,
                    along,
                    grid,
                    ..Trial::default()
                };
                for sign in [1., -1.] {
                    t.inspect(sign, |step, s, path, r| {
                        let mut hex = String::with_capacity(2 * n);
                        for i in 0..n {
                            let z = s.at((i + n / 2) % n, 0).unwrap().n[3] / AMPLITUDE;
                            let code = (128. + 127. * z.clamp(-1., 1.)).round() as u8;
                            write!(&mut hex, "{code:02x}").unwrap();
                        }
                        let turn = r.clock[1].atan2(r.clock[0]) / TAU;
                        println!(
                            "{n},{along},{grid},{sign},{step},{turn:.10e},{:.10e},{:.10e},{hex}",
                            path + 0.5 * n as f64,
                            r.light
                        );
                    })?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_live_square_can_report_a_crosswind_as_an_along_wind() -> Check {
        let tilted = Trial {
            n: 16,
            ticks: 32,
            wave: TILTED,
            along: 0.,
            across: 0.4,
            ..Trial::default()
        };
        let measured = |r: Trial| -> Check<f64> {
            let d = Dials {
                a: r.launch(1.)?,
                b: r.launch(-1.)?,
            };
            periods(&d)[2].ok_or_else(|| "missing interval".into())
        };
        let signal = measured(tilted)?;
        assert!(signal > 0.015);
        assert!((signal - tilted.prediction()).abs() < 0.0005);
        assert!(
            (signal
                + measured(Trial {
                    wave: [4., -3.],
                    ..tilted
                })?)
            .abs()
                < 1e-12
        );
        assert!(
            measured(Trial {
                wave: AXIS,
                ..tilted
            })?
            .abs()
                < 1e-12
        );
        Ok(())
    }

    #[test]
    fn the_grid_motion_changes_both_the_background_and_the_aperture() -> Check {
        let a = Trial {
            n: 16,
            ticks: 32,
            grid: 0.4,
            ..Trial::default()
        };
        let b = Trial {
            along: 0.,
            observer: -0.4,
            grid: 0.,
            ..a
        };
        let c = Trial { grid: -0.4, ..a };
        for sign in [-1., 1.] {
            assert_eq!(a.launch(sign)?, b.launch(sign)?);
        }
        let d = Dials {
            a: c.launch(1.)?,
            b: c.launch(-1.)?,
        };
        assert!(periods(&d)[2].unwrap() < 0.);
        Ok(())
    }
}
