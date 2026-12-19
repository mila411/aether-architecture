//! A separate Kelvin control. Vorticity is prescribed only at t=0.
//! The flux tubes have finite thickness. The solver evolves Fourier
//! coefficients of velocity, with no filament forces or curve constraints.
use super::{math::*, Result};
use std::f64::consts::TAU;
#[path = "classic/fourier.rs"]
mod fourier;
use fourier::{Field, Transform};

const MARKS: usize = 128;

#[derive(Clone, Copy)]
struct Mode {
    slot: usize,
    k: V,
    k2: f64,
}

impl Mode {
    fn curl(self, u: Field) -> Field {
        Field {
            re: cross(u.im, self.k),
            im: cross(self.k, u.re),
        }
    }
    fn solenoidal(self, f: Field) -> Field {
        let remove = |v| sub(v, mul(self.k, dot(self.k, v) / self.k2));
        Field {
            re: remove(f.re),
            im: remove(f.im),
        }
    }
}

// Only retain |m_j| < n/3, so products cannot alias onto retained modes.
// Fix the mean velocity to zero. No imposed motion of a centre.
struct Cube {
    n: usize,
    width: f64,
    modes: Vec<Mode>,
    fft: Transform,
    grid: Vec<Field>,
}

#[derive(Clone)]
struct State {
    u: Vec<Field>,
    paths: Vec<Vec<V>>,
}

impl State {
    fn plus(&self, f: &Self, scale: f64) -> Self {
        let mut next = self.clone();
        next.add_scaled(f, scale);
        next
    }
    fn add_scaled(&mut self, f: &Self, scale: f64) {
        for (a, b) in self.u.iter_mut().zip(&f.u) {
            *a = a.scaled_add(*b, scale);
        }
        for (path, rhs) in self.paths.iter_mut().zip(&f.paths) {
            for (x, v) in path.iter_mut().zip(rhs) {
                *x = add(*x, mul(*v, scale));
            }
        }
    }
}

impl Cube {
    fn new(n: usize, width: f64) -> Self {
        let mut modes = Vec::new();
        for i in 0..n * n * n {
            let freq = [i % n, i / n % n, i / n / n].map(|j| {
                if j <= n / 2 {
                    j as isize
                } else {
                    j as isize - n as isize
                }
            });
            if i == 0 || freq.iter().any(|j| 3 * j.unsigned_abs() >= n) {
                continue;
            }
            let k = freq.map(|m| TAU * m as f64 / width);
            modes.push(Mode {
                slot: i,
                k,
                k2: dot(k, k),
            });
        }
        Self {
            n,
            width,
            modes,
            grid: vec![Field::default(); n * n * n],
            fft: Transform::new(n),
        }
    }

    fn seed(&mut self, tubes: &[Ring], core: f64) -> State {
        let n = self.n;
        let h = self.width / n as f64;
        // Unit flux through a disk normal to the centreline. The profile
        // has integral pi*core^2/3 and vanishes with its first derivative.
        let scale = 6. / (TAU * core * core);
        for (i, p) in self.grid.iter_mut().enumerate() {
            let x = [i % n, i / n % n, i / n / n].map(|j| h * (j as f64 - 0.5 * n as f64));
            let mut curl = [0.; 3];
            for tube in tubes {
                let rel = sub(x, tube.centre);
                let z = dot(rel, tube.normal);
                let tangent = cross(tube.normal, rel);
                let r = norm(tangent);
                let d2 = z * z + (r - tube.radius).powi(2);
                if d2 < core * core {
                    let profile = (1. - d2 / (core * core)).powi(2);
                    curl = add(curl, mul(tangent, scale * profile / r));
                }
            }
            *p = Field {
                re: curl,
                im: [0.; 3],
            };
        }
        self.fft.apply(&mut self.grid, false);
        let u = self
            .modes
            .iter()
            .map(|m| {
                let w = m.curl(self.grid[m.slot]);
                Field {
                    re: mul(w.re, 1. / m.k2),
                    im: mul(w.im, 1. / m.k2),
                }
            })
            .collect();
        // Passive closed paths sample circulation, and never enter the
        // fluid right-hand side. They need not stay on vortex lines.
        let paths = tubes
            .iter()
            .map(|tube| {
                (0..MARKS)
                    .map(|j| tube.point(TAU * j as f64 / MARKS as f64))
                    .collect()
            })
            .collect();
        State { u, paths }
    }

    fn recover(&mut self, s: &State) {
        self.grid.fill(Field::default());
        for (&m, &u) in self.modes.iter().zip(&s.u) {
            // Both u and curl(u) are real in space. Pack them into one
            // complex transform by linearity.
            let w = m.curl(u);
            self.grid[m.slot] = Field {
                re: sub(u.re, w.im),
                im: add(u.im, w.re),
            };
        }
        self.fft.apply(&mut self.grid, true);
    }

    fn sample(&self, x: V) -> Field {
        let n = self.n;
        // Tensor product cubic interpolation on the periodic mesh.
        let axes = x.map(|p| {
            let u = (p / self.width + 0.5) * n as f64;
            let t = u - u.floor();
            let a = u.floor() as isize;
            let w = cubic(t);
            std::array::from_fn::<_, 4, _>(|j| {
                (((a + j as isize - 1).rem_euclid(n as isize)) as usize, w[j])
            })
        });
        let mut val = Field::default();
        for (k, z) in axes[2] {
            for (j, y) in axes[1] {
                for (i, w) in axes[0] {
                    val = val.scaled_add(self.grid[(k * n + j) * n + i], z * y * w);
                }
            }
        }
        val
    }

    fn rates(&mut self, s: &State, viscosity: f64) -> State {
        self.recover(s);
        let paths = s
            .paths
            .iter()
            .map(|p| p.iter().map(|&x| self.sample(x).re).collect())
            .collect();
        for x in &mut self.grid {
            *x = Field {
                re: cross(x.re, x.im),
                im: [0.; 3],
            };
        }
        self.fft.apply(&mut self.grid, false);
        let u = self
            .modes
            .iter()
            .zip(&s.u)
            .map(|(&m, &u)| {
                m.solenoidal(self.grid[m.slot])
                    .scaled_add(u, -viscosity * m.k2)
            })
            .collect();
        State { u, paths }
    }

    fn step(&mut self, s: &mut State, dt: f64, viscosity: f64) {
        let mut sum = self.rates(s, viscosity);
        let b = self.rates(&s.plus(&sum, dt / 2.), viscosity);
        sum.add_scaled(&b, 2.);
        let c = self.rates(&s.plus(&b, dt / 2.), viscosity);
        sum.add_scaled(&c, 2.);
        let d = self.rates(&s.plus(&c, dt), viscosity);
        sum.add_scaled(&d, 1.);
        s.add_scaled(&sum, dt / 6.);
    }

    fn integrals(&self) -> [f64; 4] {
        let (mut e, mut h, mut w2, mut peak) = (0., 0., 0., 0_f64);
        for f in &self.grid {
            let v2 = dot(f.re, f.re);
            e += v2;
            h += dot(f.re, f.im);
            w2 += dot(f.im, f.im);
            peak = peak.max(v2);
        }
        let dv = (self.width / self.n as f64).powi(3);
        [0.5 * e * dv, h * dv, w2 * dv, peak.sqrt()]
    }

    fn circulation(&self, p: &[V]) -> f64 {
        let mut gamma = 0.;
        for j in 0..p.len() {
            let delta = sub(p[(j + 1) % p.len()], p[(j + p.len() - 1) % p.len()]);
            gamma += 0.5 * dot(self.sample(p[j]).re, delta);
        }
        gamma
    }
}

fn display(x: Option<f64>) -> String {
    x.map(|n| format!("{n:.10}")).unwrap_or_default()
}

#[derive(Clone, Copy)]
struct Run {
    n: usize,
    steps: usize,
    span: f64,
    radius: f64,
    viscosity: f64,
    end: usize,
}

fn trial(cfg: Run, case: &str) -> Result {
    let Run {
        n,
        steps,
        span,
        radius: r,
        viscosity: nu,
        end,
    } = cfg;
    let mut cube = Cube::new(n, span * r);
    let tubes = rings(case, r);
    let mut s = cube.seed(&tubes, 0.45 * r);
    let dt = r * r / steps as f64;
    for j in 0..=end * steps {
        if j != 0 {
            cube.step(&mut s, dt, nu);
        }
        if j % (steps / 4) != 0 {
            continue;
        }
        cube.recover(&s);
        let [e, h, w2, speed] = cube.integrals();
        if !e.is_finite() || !h.is_finite() {
            return Err("non-finite fluid state");
        }
        let link = match &s.paths[..] {
            [a, b] => super::diagram::link(a, b)
                .map(|x| x.to_string())
                .unwrap_or_else(|| "unresolved".into()),
            _ => String::new(),
        };
        let geometry: Vec<_> = s.paths.iter().map(|p| geometry(p)).collect();
        let gap = match &geometry[..] {
            [(_, a), (_, b)] => Some(norm(sub(*a, *b))),
            _ => None,
        };
        let mut info = Vec::new();
        for (p, (len, [x, y, z])) in s.paths.iter().zip(geometry) {
            info.extend([cube.circulation(p), len, x, y, z].map(|v| display(Some(v))));
        }
        info.resize(10, String::new());
        let tau = j as f64 / steps as f64;
        println!("{case},{n},{steps},{span},{r},{nu},{tau},{:.7},{e:.10},{h:.10},{w2:.10},{speed:.9},{link},{},{}",
            j as f64*dt,display(gap),info.join(","));
    }
    Ok(())
}

pub(super) fn experiment(name: Option<&str>) -> Result {
    let base = Run {
        n: 32,
        steps: 32,
        span: 6.,
        radius: 1.,
        viscosity: 0.,
        end: 2,
    };
    let cases = &["ring", "parallel", "linked", "reversed"];
    println!("case,side,steps_per_tau,span_over_radius,radius,viscosity,tau,time,energy,helicity,curl2,max_speed,marker_link,marker_gap,circ_a,length_a,ax,ay,az,circ_b,length_b,bx,by,bz");
    match name {
        None | Some("check") => trial(base, "linked"),
        Some("initial") => {
            for n in [32, 64, 128] {
                for case in cases {
                    trial(Run { n, end: 0, ..base }, case)?;
                }
            }
            Ok(())
        }
        Some("resolve") => trial(
            Run {
                n: 128,
                steps: 64,
                ..base
            },
            "linked",
        ),
        Some("coarse" | "fine") => {
            let cfg = if name == Some("fine") {
                Run { n: 64, ..base }
            } else {
                base
            };
            trial(Run { end: 0, ..cfg }, "empty")?;
            for case in cases {
                trial(cfg, case)?;
            }
            trial(Run { radius: 2., ..cfg }, "linked")?;
            trial(
                Run {
                    viscosity: 0.04,
                    ..cfg
                },
                "linked",
            )?;
            trial(Run { steps: 64, ..cfg }, "linked")?;
            trial(Run { span: 8., ..cfg }, "linked")
        }
        _ => Err("choose check, initial, coarse, fine or resolve"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circulation_and_helicity_reverse_on_a_single_reversal() {
        let mut c = Cube::new(32, 6.);
        for (case, l) in [("linked", 1.), ("reversed", -1.), ("parallel", 0.)] {
            let s = c.seed(&rings(case, 1.), 0.45);
            c.recover(&s);
            let [_, h, _, _] = c.integrals();
            assert!((h - 2. * l).abs() < 0.2, "{h}");
            for p in s.paths {
                assert!((c.circulation(&p) - l).abs() < 0.09);
            }
        }
    }

    #[test]
    fn projected_ideal_rates_conserve_both_quadratic_integrals() {
        let mut c = Cube::new(16, 6.);
        let s = c.seed(&rings("linked", 1.), 0.45);
        c.recover(&s);
        let square = c.integrals()[2];
        for nu in [0., 0.04] {
            let rhs = c.rates(&s, nu);
            let (mut power, mut helicity) = (0., 0.);
            for ((m, &u), f) in c.modes.iter().zip(&s.u).zip(&rhs.u) {
                let w = m.curl(u);
                assert!(dot(m.k, f.re).abs() + dot(m.k, f.im).abs() < 1e-10);
                power += dot(u.re, f.re) + dot(u.im, f.im);
                helicity += dot(w.re, f.re) + dot(w.im, f.im);
            }
            let scale = c.width.powi(3) / (c.n as f64).powi(6);
            assert!((power * scale + nu * square).abs() < 1e-10);
            if nu == 0. {
                assert!((helicity * scale).abs() < 1e-10);
            }
        }
    }

    #[test]
    fn a_helical_mode_keeps_its_shape_and_decays_at_the_viscous_rate() {
        let mut c = Cube::new(8, TAU);
        let mut s = c.seed(&[], 0.5);
        // u = (sin Z, cos Z, 0) has curl u = u. The projected nonlinear
        // term vanishes. Viscosity multiplies both fields by exp(-nu*t).
        for (i, p) in c.grid.iter_mut().enumerate() {
            let z = TAU * (i / 64) as f64 / 8.;
            p.re = [z.sin(), z.cos(), 0.];
            p.im = [0.; 3];
        }
        c.fft.apply(&mut c.grid, false);
        for (m, u) in c.modes.iter().zip(&mut s.u) {
            *u = c.grid[m.slot];
        }
        for _ in 0..10 {
            c.step(&mut s, 0.05, 0.04);
        }
        c.recover(&s);
        let amp = (-0.02_f64).exp();
        for (i, p) in c.grid.iter().enumerate() {
            let z = TAU * (i / 64) as f64 / 8.;
            let expected = mul([z.sin(), z.cos(), 0.], amp);
            assert!(norm(sub(p.re, expected)) < 2e-13);
            assert!(norm(sub(p.im, expected)) < 2e-13);
        }
    }

    #[test]
    fn a_still_liquid_never_seeds_a_vortex() {
        let mut c = Cube::new(8, 6.);
        let mut s = c.seed(&[], 0.45);
        for _ in 0..4 {
            c.step(&mut s, 0.1, 0.);
        }
        c.recover(&s);
        assert_eq!(c.integrals(), [0.; 4]);
    }

    #[test]
    fn the_marks_do_not_source_the_flow() {
        let mut c = Cube::new(16, 6.);
        let mut s = c.seed(&rings("linked", 1.), 0.45);
        let mut other = s.clone();
        other.paths.clear();
        c.step(&mut s, 0.02, 0.);
        c.step(&mut other, 0.02, 0.);
        for (u, v) in s.u.iter().zip(other.u) {
            assert_eq!(u.re, v.re);
            assert_eq!(u.im, v.im);
        }
    }
}
