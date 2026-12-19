//! Identical microscopic laws at every site. See docs/notes/MATTER.md.
//! The drive ends after the second strike. All later interventions are
//! explicit in the named experiment.
#[path = "matter/formation.rs"]
mod formation;
#[path = "matter/inertia.rs"]
mod inertia;
#[path = "matter/instrument.rs"]
mod instrument;
#[path = "pair/mod.rs"]
mod pair;
#[path = "matter/paths.rs"]
mod paths;
#[path = "matter/pattern.rs"]
mod pattern;
#[path = "matter/radiation.rs"]
mod radiation;
#[path = "matter/readout.rs"]
mod readout;
#[path = "matter/receiver.rs"]
mod receiver;
#[path = "matter/waves.rs"]
mod waves;

use aether_optics::matter::{Lattice, Law};

type Result<T = ()> = std::result::Result<T, &'static str>;

#[derive(Clone, Copy)]
struct Mesh {
    cells: usize,
    steps: usize,
    width: usize,
}

impl Mesh {
    const fn new(cells: usize, steps: usize, width: usize) -> Self {
        Self {
            cells,
            steps,
            width,
        }
    }

    fn rest(self, law: Law) -> Result<Lattice> {
        Lattice::new(self.cells * self.width + 1, 1. / self.cells as f64, law)
    }

    fn dt(self) -> f64 {
        1. / self.steps as f64
    }

    fn advance(self, space: &mut Lattice, duration: usize) -> Result {
        self.integrate(space, duration * self.steps)
    }

    fn integrate(self, space: &mut Lattice, steps: usize) -> Result {
        for _ in 0..steps {
            space.step(self.dt())?;
        }
        Ok(())
    }

    // The second tap is perpendicular to the first. An optional calibration
    // sets total internal spin by changing only the second tap's amplitude.
    fn strikes(
        self,
        law: Law,
        drive: impl Fn(f64, f64) -> [f64; 2],
        target_spin: Option<f64>,
    ) -> Result<Lattice> {
        self.excite(self.rest(law)?, drive, target_spin)
    }

    fn excite(
        self,
        mut space: Lattice,
        drive: impl Fn(f64, f64) -> [f64; 2],
        target_spin: Option<f64>,
    ) -> Result<Lattice> {
        space.kick(|x, y, _| {
            let [a, b] = drive(x, y);
            [a, b, 0., 0.]
        })?;
        self.integrate(&mut space, self.steps * 3 / 2)?;
        let gain = if let Some(target) = target_spin {
            let response = space
                .samples()
                .map(|(x, y, s)| {
                    let [a, b] = drive(x, y);
                    s.q[0] * a + s.q[1] * b
                })
                .sum::<f64>()
                * space.spacing().powi(2);
            (target - space.balance().spin) / response
        } else {
            1.
        };
        space.kick(|x, y, _| {
            let [a, b] = drive(x, y);
            [-gain * b, gain * a, 0., 0.]
        })?;
        Ok(space)
    }

    fn packet(self, law: Law, width: f64, twist: f64, target_spin: Option<f64>) -> Result<Lattice> {
        self.strikes(
            law,
            |x, y| {
                let a = 0.85 * (-(x * x + y * y) / (2. * width * width)).exp();
                let (sin, cos) = (-twist * x).sin_cos();
                [a * cos, a * sin]
            },
            target_spin,
        )
    }
}

fn main() -> Result {
    match std::env::args().nth(1).as_deref() {
        Some("formation") => formation::experiment(),
        Some("inertia") => inertia::experiment(),
        Some("radiation") => radiation::experiment(),
        Some("receiver") => receiver::experiment(),
        Some("overlap") => radiation::overlap(),
        Some("pair") => pair::experiment(std::env::args().nth(2).as_deref()),
        Some("paths") => paths::experiment(false),
        Some("returns") => paths::experiment(true),
        Some("waves") => waves::experiment(),
        Some("pattern") => pattern::experiment(),
        Some("cohort") => pattern::cohort(),
        _ => Err("choose formation, inertia, radiation, receiver, overlap, pair, paths, returns, waves, pattern or cohort"),
    }
}
