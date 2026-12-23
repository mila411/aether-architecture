//! Four transient rotations. No component of the input is a site.

/// Speed squared for one half turn during the overlap, and energy
/// surrendered to a one-stroke load at the first crest.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    barrier: f64,
    load: f64,
    finish: f64,
}

pub const NORMAL: Material = Material {
    barrier: 17.0 / 16.0,
    load: 17.0 / 16.0,
    finish: 0.,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    /// Signed velocity at condensation.
    pub speed: f64,
    /// Signed velocity released when the overlap ends.
    pub light: f64,
    /// Signed excursion in turns, visible to the laboratory.
    pub turns: f64,
    /// Work removed at the first half turn.
    pub work: f64,
    /// Work removed at one full turn by the optional second load.
    pub report: f64,
}

impl Mode {
    /// The one signed act a new client can receive.
    pub fn stroke(self) -> i8 {
        if self.work == 0.0 {
            0
        } else if self.speed > 0.0 {
            1
        } else {
            -1
        }
    }

    pub fn completion(self) -> i8 {
        if self.report == 0.0 {
            0
        } else {
            self.speed.signum() as i8
        }
    }

    pub fn revolved(self) -> bool {
        self.turns.abs() >= 1.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Encounter(pub [Mode; 4]);

impl Encounter {
    pub fn light(self) -> [f64; 4] {
        self.0.map(|v| v.light)
    }
    pub fn work(self) -> f64 {
        self.0.iter().map(|v| v.work + v.report).sum()
    }
    pub fn acts(self) -> usize {
        self.0.iter().filter(|v| v.work > 0.0).count()
    }
    pub fn bodies(self) -> usize {
        self.0.iter().filter(|v| v.revolved()).count()
    }
    pub fn strokes(self) -> [i8; 4] {
        self.0.map(Mode::stroke)
    }
}

pub fn energy(light: &[f64]) -> f64 {
    light.iter().map(|x| x * x).sum()
}

pub(crate) fn clean(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x
    }
}

impl Material {
    pub fn new(barrier: f64, load: f64) -> Self {
        assert!(barrier.is_finite() && barrier > 0.0 && (0.0..=barrier).contains(&load));
        Self {
            barrier,
            load,
            finish: 0.,
        }
    }

    /// At a full turn the speed left by the first crest is at least
    /// one half turn per overlap. A second draw up to the barrier fits.
    pub fn with_report(self, price: f64) -> Self {
        assert!((0.0..=self.barrier).contains(&price));
        Self {
            finish: price,
            ..self
        }
    }

    pub fn price(self) -> f64 {
        self.load
    }
    pub fn threshold(self) -> f64 {
        self.barrier.sqrt()
    }

    fn resolve(self, speed: f64) -> Mode {
        let v = speed.abs();
        let k = v * v;
        let g = self.threshold();
        // Unit overlap, d(half turns)/dt = speed / g. At the first
        // crest a single load leaves. Everything still moving radiates.
        if k < self.barrier {
            return Mode {
                speed,
                light: speed,
                turns: speed / (2.0 * g),
                work: 0.0,
                report: 0.0,
            };
        }
        let light = clean((k - self.load).sqrt().copysign(speed));
        let after = (1.0 - g / v).max(0.0);
        let turns = 0.5 * (speed.signum() + after * light / g);
        if self.finish > 0. && turns.abs() >= 1. {
            let rest = (after - g / light.abs()).max(0.);
            let light = clean((k - self.load - self.finish).sqrt().copysign(speed));
            return Mode {
                speed,
                light,
                turns: speed.signum() + 0.5 * rest * light / g,
                work: self.load,
                report: self.finish,
            };
        }
        Mode {
            speed,
            light,
            turns,
            work: self.load,
            report: 0.,
        }
    }

    /// Equal-impedance scattering followed by local absorption and release.
    /// Pair the extrema in sorted order so port permutations and global
    /// sign reversal have no leverage through the order of addition.
    pub fn meet(self, x: [f64; 4]) -> Encounter {
        assert!(energy(&x).is_finite());
        let mut s = x;
        s.sort_unstable_by(f64::total_cmp);
        let mean_twice = ((s[0] + s[3]) + (s[1] + s[2])) * 0.5;
        Encounter(x.map(|a| self.resolve(clean(mean_twice - a))))
    }
}
