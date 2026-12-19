//! Hold the optical impulse fixed while removing either or both material
//! cores. The initial perturbation is never applied a second time.
use super::{law, material, num, Check, COLUMNS, FLOW};
use aether_sea::{chronometer, measure::Reading, prepare, Axes, Sea, Shear, Turn};

#[derive(Clone, Copy)]
pub(super) struct Pair {
    pub material: Shear,
    pub n: usize,
    pub ticks: usize,
    pub ramp: f64,
    pub a: bool,
    pub b: bool,
    pub amplitude: f64,
    pub coupling: f64,
    pub tilt: bool,
}

impl Default for Pair {
    fn default() -> Self {
        Self {
            material: FLOW,
            n: 72,
            ticks: 28,
            ramp: 0.25,
            a: true,
            b: true,
            amplitude: 1e-5,
            coupling: 0.4,
            tilt: false,
        }
    }
}

impl Pair {
    pub fn sea(self) -> Check<Sea> {
        let mut k = law(self.material);
        k.coupling = self.coupling;
        let h = 36. / self.n as f64;
        let base = prepare::pair([self.n; 2], h, k, [0., 16.], [self.ramp, 0.], 0., true)?;
        Ok(Sea::new(base.shape(), h, k, |i, j| {
            let (x, y) = (
                (i as f64 - self.n as f64 / 2.) * h,
                (j as f64 - self.n as f64 / 2.) * h,
            );
            let present = if y < 0. { self.a } else { self.b };
            let mut t = if present {
                *base.at(i, j).unwrap()
            } else {
                Turn::default()
            };
            let weight = (1. - (x * x + (y + 8.).powi(2)) / 4.).max(0.).powi(3);
            // Initially both w and z are zero throughout. Either velocity
            // is tangent, with identical extra kinetic energy in all trials.
            t.p[if self.tilt { 2 } else { 3 }] = self.amplitude * weight;
            t
        })?)
    }
}

#[derive(Default)]
struct Trace {
    first: Vec<Reading>,
    second: Vec<Reading>,
    mid: f64,
    far: f64,
    heat: f64,
    error: f64,
}

fn peak(a: f64, b: f64) -> f64 {
    if b.abs() > a.abs() {
        b
    } else {
        a
    }
}

pub(super) fn levels(r: &[Reading]) -> [Option<f64>; 3] {
    if r.is_empty() {
        return [None; 3];
    }
    let turns = chronometer::turns(r).ok().map(|t| t.last().unwrap() - t[0]);
    [
        Some(r.iter().map(|v| v.light).fold(0., peak)),
        Some(r.iter().map(|v| v.tilt).fold(0., peak)),
        turns,
    ]
}

fn measure(c: Pair, until: usize) -> Check<Trace> {
    let mut t = Trace::default();
    let mut w = c.sea()?;
    let e = w.budget().energy;
    let mut lost = false;
    for _ in 0..c.ticks * until {
        t.heat += w.step(1. / c.ticks as f64)?;
        t.mid = peak(t.mid, w.at(c.n / 2, c.n / 2).unwrap().n[3]);
        t.far = peak(t.far, w.at(c.n / 2, c.n / 2 + 8 * c.n / 36).unwrap().n[3]);
        if !lost && (c.a || c.b) {
            let mut parts = w.patches();
            parts.sort_by(|a, b| a.centre[1].total_cmp(&b.centre[1]));
            if parts.len() != usize::from(c.a) + usize::from(c.b) {
                lost = true;
                t.first.clear();
                t.second.clear();
                continue;
            }
            if c.a {
                t.first.push(parts[0].reading);
            }
            if c.b {
                t.second.push(parts.last().unwrap().reading);
            }
        }
    }
    t.error = (w.budget().energy + t.heat - e) / e;
    Ok(t)
}

fn report(case: &str, c: Pair, until: usize) -> Check {
    let t = measure(c, until)?;
    let a = levels(&t.first).map(num).join(",");
    let b = levels(&t.second).map(num).join(",");
    let init = if c.tilt { "tilt" } else { "light" };
    println!(
        "{case},{},{},{},{},{},{},{init},{:.6e},{},{until},{a},{:.9e},{:.9e},{b},{:.9e},{:.9e}",
        material(c.material),
        c.n,
        c.ticks,
        c.a,
        c.b,
        c.ramp,
        c.amplitude,
        c.coupling,
        t.mid,
        t.far,
        t.heat,
        t.error
    );
    Ok(())
}

pub(super) fn windows() -> Check {
    println!(
        "case,{COLUMNS},n,ticks,a,b,ramp,drive,amplitude,coupling,span,light_a,\
         tilt_a,turns_a,mid,far,light_b,tilt_b,turns_b,heat,error"
    );
    let base = Pair::default();
    let split = Pair {
        material: Shear {
            axes: Axes::Split,
            ..FLOW
        },
        ..base
    };
    report("split", split, 16)?;
    report(
        "split_fine",
        Pair {
            n: 108,
            ticks: 42,
            ..split
        },
        16,
    )?;
    report(
        "split_dark",
        Pair {
            amplitude: 0.,
            ..split
        },
        16,
    )?;
    report(
        "split_uncoupled",
        Pair {
            coupling: 0.,
            ..split
        },
        16,
    )?;
    for axes in [Axes::Light, Axes::Surface, Axes::All] {
        for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
            report(
                "windows",
                Pair {
                    a,
                    b,
                    material: Shear { axes, ..FLOW },
                    ..base
                },
                16,
            )?;
        }
    }
    for (label, p) in [
        (
            "opposite",
            Pair {
                amplitude: -base.amplitude,
                ..base
            },
        ),
        (
            "no_flash",
            Pair {
                amplitude: 0.,
                ..base
            },
        ),
        (
            "no_conversion",
            Pair {
                coupling: 0.,
                ..base
            },
        ),
        ("no_ramp", Pair { ramp: 0., ..base }),
        (
            "strong",
            Pair {
                amplitude: 1e-3,
                ..base
            },
        ),
        ("tilted", Pair { tilt: true, ..base }),
        (
            "tilted_no_conversion",
            Pair {
                tilt: true,
                coupling: 0.,
                ..base
            },
        ),
        ("half_step", Pair { ticks: 56, ..base }),
        (
            "fine",
            Pair {
                n: 108,
                ticks: 42,
                ..base
            },
        ),
    ] {
        report(label, p, 16)?;
    }
    report("late", base, 64)?;
    Ok(())
}
