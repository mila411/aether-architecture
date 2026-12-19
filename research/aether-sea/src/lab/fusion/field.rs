use super::*;

#[derive(Clone)]
pub(super) enum Medium {
    Spring(Inertial),
    Plain(Motion),
}

impl Medium {
    pub(super) fn new(cfg: Setup, field: Motion, qp: [f64; 2]) -> Result<Self> {
        Ok(match cfg.law.response {
            Response::Constant => Self::Spring(Inertial::new(field, cfg.response, qp)?),
            _ => Self::Plain(field),
        })
    }
    pub(super) fn field(&self) -> &Motion {
        match self {
            Self::Spring(x) => x.field(),
            Self::Plain(x) => x,
        }
    }
    pub(super) fn state(&self) -> [f64; 2] {
        match self {
            Self::Spring(x) => x.state(),
            Self::Plain(x) => [x.strain().unwrap_or(x.coherence().powi(2)), 0.],
        }
    }
    pub(super) fn step(&mut self, dt: f64) -> Result<Passage> {
        match self {
            Self::Spring(x) => x.step(dt),
            Self::Plain(x) => x.step(dt, Drive::default()),
        }
    }
}

// A beam is a smooth window in the externally prepared phase frame.
// Both tails count. No measurement of the number or positions of peaks
// can redirect the beams. There is no forcing from t > LAST.
pub(super) fn beam(x: f64) -> f64 {
    (0.5 + 0.5 * x.cos()).powi(12)
}
pub(super) fn displacement(x: f64, kick: [f64; 2]) -> f64 {
    kick[1] * beam(x - AIM) - kick[0] * beam(x + AIM)
}

#[derive(Clone)]
pub(super) struct Run {
    pub cfg: Setup,
    pub system: Medium,
    pub tick: usize,
    pub write: [f64; 2],
}

impl Run {
    pub fn field(&self) -> &Motion {
        self.system.field()
    }
    pub fn time(&self) -> f64 {
        self.tick as f64 / self.cfg.rate as f64
    }
    pub fn axis(&self) -> f64 {
        self.cfg.phase + self.cfg.law.spin * self.time()
    }
    pub fn replace(&mut self, z: &[[f64; 2]], qp: [f64; 2]) -> Result {
        let cfg = self.cfg;
        let field = Motion::from_moments(cfg.law, z, self.field().strain())?;
        self.system = Medium::new(cfg, field, qp)?;
        Ok(())
    }
    /// Push the current measure through phi -> phi + kick(phi).
    /// The derivative of each unit beam has magnitude less than 1.6.
    fn expose(&mut self, polarity: f64, audits: &mut [Portion]) -> Result<f64> {
        if self.write == [0., 0.] {
            return Ok(0.);
        }
        if !(0. ..=0.20).contains(&self.cfg.pulse) {
            return Err("pulse could fold phase");
        }
        let kick = self.write.map(|v| v * self.cfg.pulse * polarity);
        let shift = |x| displacement(x, kick);
        let mut density = self.field().whole();
        let moved = density.remap(self.axis(), shift)?;
        self.replace(&density.moments(), self.system.state())?;
        for a in audits {
            a.remap(self.axis(), shift)?;
        }
        Ok(moved)
    }
    pub fn advance(&mut self, t: f64, audits: &mut [Portion]) -> Result<f64> {
        let steps = t * self.cfg.rate as f64;
        if !(self.time()..=64.).contains(&t) || (steps.round() - steps).abs() > 1e-8 {
            return Err("invalid fusion sample time");
        }
        let mut moved = 0.;
        while self.tick < steps.round() as usize {
            let passage = self.system.step(1. / self.cfg.rate as f64)?;
            for piece in audits.iter_mut() {
                piece.follow(passage)?;
            }
            self.tick += 1;
            if self.time() == FIRST {
                moved += self.expose(1., audits)?;
            }
            if self.time() == LAST {
                moved += self.expose(-1., audits)?;
            }
        }
        Ok(moved)
    }
    pub fn to(&mut self, t: f64) -> Result {
        self.advance(t, &mut []).map(|_| ())
    }
    pub fn arcs(&self, gate: f64) -> Result<Vec<aether_sea::continuity::Island>> {
        let mut a = self.field().islands(gate, self.cfg.scan)?;
        let offset = |x: f64| (x - self.field().mean_phase() + PI).rem_euclid(TAU) - PI;
        a.sort_by(|u, v| offset(u.midpoint()).total_cmp(&offset(v.midpoint())));
        Ok(a)
    }
    pub fn eyes(&self) -> Result<Vec<Light>> {
        let arcs = self.arcs(GATE)?;
        if arcs.iter().any(|x| x.crest().is_none()) {
            return Ok(vec![]);
        }
        arcs.iter()
            .map(|a| self.field().light(a, APERTURE))
            .collect()
    }
    pub fn shape(&self) -> Shape {
        let f = self.field();
        let n = self.cfg.scan * 2;
        let theta = |j: usize| self.axis() + TAU * j as f64 / n as f64;
        let mut rising = f.gradient(theta(n - 1)) > 0.;
        let (mut peaks, mut min, mut max) = (0, 1_f64, 1_f64);
        for j in 0..n {
            let x = theta(j);
            let now = f.gradient(x) > 0.;
            if !now && rising {
                peaks += 1;
            }
            rising = now;
            let p = f.intensity(x);
            min = min.min(p);
            max = max.max(p);
        }
        Shape { peaks, min, max }
    }
}

pub(super) struct Shape {
    pub peaks: usize,
    pub min: f64,
    pub max: f64,
}

pub(super) fn course(profiles: bool) -> Result {
    if profiles {
        print!("code,t");
        for k in 0..=128 {
            print!(",p{k}");
        }
        println!();
    } else {
        println!("code,t,q,p,coherence,peaks,zones,eyes,min,max,axis,early_a,crest_a,late_a,early_b,crest_b,late_b");
    }
    for code in ["00", "++", "+-", "-+", "--"] {
        let mut run = Setup::default().start(code)?;
        for i in 0..=400 {
            let t = i as f64 / 20.;
            if profiles && i % 5 != 0 && !(190..=232).contains(&i) {
                continue;
            }
            run.to(t)?;
            let f = run.field();
            if profiles {
                print!("{code},{t}");
                for k in -64..=64 {
                    print!(",{:.7}", f.intensity(run.axis() + k as f64 * PI / 64.));
                }
                println!();
                continue;
            }
            let Shape { peaks, min, max } = run.shape();
            let [q, p] = run.system.state();
            let sights = run.eyes()?;
            let light = |i| {
                sights
                    .get(i)
                    .map(|x: &Light| format!("{:.11},{:.11},{:.11}", x.early, x.crest, x.late))
                    .unwrap_or_else(|| ",,".into())
            };
            println!(
                "{code},{t},{q:.10},{p:.10},{:.10},{peaks},{},{},{min:.8e},{max:.10},{:.10},{},{}",
                f.coherence(),
                run.arcs(GATE)?.len(),
                sights.len(),
                f.intensity(f.mean_phase()),
                light(0),
                light(1)
            );
        }
    }
    Ok(())
}
