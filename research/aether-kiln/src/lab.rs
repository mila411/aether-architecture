//! Bench preparations, measurements and accounting. No date, work sum
//! or classification from this file is an input to the evolution.
use crate::{Chamber, Cost, Keep, Kiln, Ledger, Receipt, Result, B};

pub const SPEED: f64 = 7.212178426156771;
pub const WORK: f64 = 0.5 * SPEED * SPEED;
pub const PAIRS: [[i8; 2]; 4] = [[-1, -1], [-1, 1], [1, -1], [1, 1]];
pub const STARTS: [[i8; 2]; 9] = [
    [-1, -1],
    [-1, 1],
    [1, -1],
    [1, 1],
    [-1, 0],
    [0, -1],
    [1, 0],
    [0, 1],
    [0, 0],
];

#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub motion: f64,
    pub path: [f64; 2],
    pub skin: [f64; 3],
    pub body: [f64; 3],
    pub capacity: f64,
    pub span: f64,
    pub bias: f64,
    /// Weighted RMS distance of the directional temperatures from equilibrium.
    pub rms: f64,
    /// Maximum absolute future hand or offset without another push.
    pub radius: f64,
    /// Upper bound on the cold cap that might still be reached at B.
    pub future: f64,
}
impl Snapshot {
    pub fn heat(self) -> f64 {
        self.skin.iter().sum::<f64>()
            + self.body.iter().sum::<f64>()
            + self.path.iter().sum::<f64>()
    }
    pub fn total(self) -> f64 {
        self.heat() + self.motion
    }
    pub fn mean(self) -> f64 {
        self.heat() / self.capacity
    }
    pub fn check(self, after: Self, l: Ledger) -> Result<f64> {
        let mut err = (after.total() + l.exported() - self.total()).abs();
        let mut test = |v: f64| {
            if !v.is_finite() {
                err = f64::INFINITY;
            }
            err = err.max(v.abs());
        };
        let [[aa, ab], [cc, cb]] = l.bath.to_skin;
        for (i, q) in [aa, ab + cb, cc].into_iter().enumerate() {
            test(after.skin[i] - self.skin[i] - q - l.skin[i] + l.conducted[i]);
            test(
                after.body[i] - self.body[i] - l.drag[i] - l.conducted[i] - l.bath.returned[i]
                    + l.bath.vented[i],
            );
        }
        for i in 0..2 {
            test(after.path[i] - self.path[i] - l.path[i] + l.bath.to_skin[i].iter().sum::<f64>());
        }
        test(after.motion - self.motion + l.generated() + l.defect.iter().sum::<f64>());
        if !err.is_finite() || err > 1e-9 * (1. + self.total()) {
            return Err("local or global budget does not close");
        }
        Ok(err)
    }
}

impl Kiln {
    pub fn snapshot(&self) -> Snapshot {
        let w = self.chamber();
        let m = w.materials();
        let heads = w.heads();
        let total = w.total();
        let h = w.h();
        let e = total.mechanical + 1e-10 * (1. + total.mechanical);
        let mut s = Snapshot {
            motion: total.mechanical,
            path: total.path_heat,
            skin: heads.map(|x| x.skin),
            body: heads.map(|x| x.body),
            capacity: m.iter().map(|x| x.capacity + x.backing).sum::<f64>()
                + w.sections()
                    .iter()
                    .map(|x| 2. * h * x.len() as f64)
                    .sum::<f64>(),
            radius: m
                .iter()
                .map(|x| (2. * e * (x.spring.recip() + x.shear.recip())).sqrt())
                .fold(0., f64::max),
            future: (2. * m[B].shear * e).sqrt() * (1. + m[B].weaker),
            span: 0.,
            bias: 0.,
            rms: 0.,
        };
        let mean = s.mean();
        let mut low = f64::INFINITY;
        let mut high = 0_f64;
        let mut add = |t: f64, c: f64| {
            low = low.min(t);
            high = high.max(t);
            s.rms += c * (t - mean).powi(2);
        };
        for (x, mat) in heads.iter().zip(m) {
            add(x.skin / mat.capacity, mat.capacity);
            add(x.body / mat.backing, mat.backing);
        }
        for (line, bias) in w.sections().into_iter().zip(self.currents()) {
            for (x, &j) in line.iter().zip(bias) {
                add(x.heat, 2. * h);
                s.bias = s.bias.max(j.abs());
            }
        }
        for line in self.currents() {
            s.rms += 2. * h * line.iter().map(|v| v * v).sum::<f64>();
        }
        s.rms = (s.rms / s.capacity).sqrt();
        s.span = high - low;
        s
    }
    /// Equality of all material, mechanical and thermal state. The
    /// chamber constructor fixes impedance and topology. Scratch is excluded.
    pub fn same_state(&self, other: &Self) -> bool {
        let (a, b) = (self.chamber(), other.chamber());
        self.transport == other.transport
            && self.bias == other.bias
            && a.h() == b.h()
            && a.materials() == b.materials()
            && a.fibre() == b.fibre()
            && a.heads() == b.heads()
            && a.sections() == b.sections()
    }
    /// A prescribed velocity increment. Its value can be chosen without
    /// knowing the old speed. Work may be negative on a moving contact.
    pub fn kick(&mut self, increment: f64) -> Result<Cost> {
        if !increment.is_finite() {
            return Err("invalid velocity increment");
        }
        let (next, cost) = self.inner.probe(Keep::Whole, increment)?;
        self.inner = next;
        Ok(cost)
    }

    /// Ideal boundary collision of two pairs with equal reduced masses.
    /// The incoming pair supplies its speed and departs with the old B
    /// speed. Charge the two kinetic energies on opposite sides of the cut.
    pub fn impact(&mut self, incoming: f64) -> Result<Cost> {
        if !incoming.is_finite() {
            return Err("invalid incident speed");
        }
        let m = self.inner.materials()[B].mass;
        let v = self.inner.heads()[B].v;
        let impulse = 0.5 * m * incoming * incoming;
        let exported = 0.5 * m * v * v;
        let (next, net) = self.inner.probe(Keep::Whole, incoming - v)?;
        let residual = net.after + exported - impulse - net.before;
        if !residual.is_finite()
            || residual.abs() > 1e-10 * (1. + impulse + net.before)
            || (next.heads()[B].v - incoming).abs() > 1e-12 * (1. + incoming.abs())
        {
            return Err("unrepresentable impact");
        }
        self.inner = next;
        Ok(Cost {
            exported,
            impulse,
            ..net
        })
    }

    /// Matched kinetic dose at B. The sign sets the final direction.
    pub fn push(&mut self, work: f64, sign: i8) -> Result<Cost> {
        let b = self.inner.heads()[B];
        let m = self.inner.materials()[B].mass;
        if !(matches!(sign, -1 | 1) && work > 0. && work.is_finite()) {
            return Err("invalid probe");
        }
        let v = b.v * f64::from(sign);
        let added = 2. * work / m;
        let target = v.mul_add(v, added).sqrt();
        let dv = if v > 0. {
            added / (target + v)
        } else {
            target - v
        };
        if !(dv.is_finite() && dv > 0. && v + dv > v) {
            return Err("unrepresentable probe");
        }
        let (w, paid) = self.inner.probe(Keep::Whole, f64::from(sign) * dv)?;
        if (paid.impulse - work).abs() > 1e-11 * work {
            return Err("incorrect probe work");
        }
        self.inner = w;
        Ok(paid)
    }
    /// A deliberate export of every mechanical component, including
    /// delay samples and lag. Temperature and heat current survive.
    pub fn rest(&mut self) -> Result<Cost> {
        let (w, cost) = self.inner.probe(Keep::Both, 0.)?;
        self.inner = w;
        Ok(cost)
    }
    /// Set directional temperatures explicitly on a twin. This is a
    /// preparation, never an operation triggered by passage of time.
    pub fn prepare_heat(
        &mut self,
        heads: [[f64; 2]; 3],
        fields: [Vec<[f64; 2]>; 2],
    ) -> Result<Cost> {
        let before = self.inner.total().energy();
        for (line, slots) in fields.iter().zip(&self.bias) {
            if line.len() != slots.len() || !line.iter().flatten().all(|v| (0.0..=1e9).contains(v))
            {
                return Err("invalid directional temperatures");
            }
        }
        if !heads.iter().flatten().all(|v| (0.0..=1e9).contains(v)) {
            return Err("invalid thermal preparation");
        }
        for (line, out) in fields.iter().zip(&mut self.scratch) {
            for (&[p, m], t) in line.iter().zip(out) {
                *t = 0.5 * (p + m);
            }
        }
        self.inner
            .set_thermal_energy(heads, self.scratch.each_ref().map(Vec::as_slice))?;
        for (line, out) in fields.iter().zip(&mut self.bias) {
            for (&[p, m], j) in line.iter().zip(out) {
                *j = 0.5 * (p - m);
            }
        }
        let after = self.inner.total().energy();
        Ok(Cost {
            before,
            exported: before - after,
            impulse: 0.,
            after,
        })
    }
    /// Match temperature everywhere, optionally keeping a fraction
    /// of each old bias. Assign T directly so scalar equality is exact.
    pub fn level(&mut self, heat: f64, retain: f64) -> Result<Cost> {
        let s = self.snapshot();
        let t = heat / s.capacity;
        if !(0.0..=1e9).contains(&heat)
            || !(-1.0..=1.).contains(&retain)
            || retain.abs() * s.bias > t
        {
            return Err("unattainable uniform temperature");
        }
        for line in &mut self.scratch {
            line.fill(t);
        }
        let heads = self
            .inner
            .materials()
            .map(|m| [m.capacity * t, m.backing * t]);
        self.inner
            .set_thermal_energy(heads, self.scratch.each_ref().map(Vec::as_slice))?;
        for j in self.bias.iter_mut().flatten() {
            *j = if retain == 0. { 0. } else { *j * retain };
        }
        let after = self.inner.total().energy();
        Ok(Cost {
            before: s.total(),
            exported: s.total() - after,
            impulse: 0.,
            after,
        })
    }

    /// Run the same local update with no scheduling inside the material.
    pub fn wait(&mut self, units: usize) -> Result<Run> {
        let n = self.rate().checked_mul(units).ok_or("duration overflow")?;
        self.advance(n, |_, _, _| {})
    }
    pub fn advance<F>(&mut self, steps: usize, mut see: F) -> Result<Run>
    where
        F: FnMut(usize, &Self, &Receipt),
    {
        let mut r = Run::new(self);
        for n in 1..=steps {
            let tick = self.step()?;
            r.see(n, self, &tick);
            see(n, self, &tick);
            if n % self.rate() == 0 || n == steps {
                r.end = self.snapshot();
                r.error = r.error.max(r.start.check(r.end, r.ledger)?);
            }
        }
        Ok(r)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub start: Snapshot,
    pub end: Snapshot,
    pub ledger: Ledger,
    pub first: Option<usize>,
    pub peak: f64,
    pub hand: f64,
    pub offset: f64,
    pub error: f64,
}
impl Run {
    fn new(k: &Kiln) -> Self {
        let start = k.snapshot();
        Self {
            start,
            end: start,
            ledger: Ledger::default(),
            first: None,
            peak: 0.,
            hand: 0.,
            offset: 0.,
            error: 0.,
        }
    }
    fn see(&mut self, n: usize, k: &Kiln, r: &Receipt) {
        self.ledger.add(r);
        let b = k.inner.heads()[B];
        let p = r.motion.ports.paid[B];
        if p.slide != 0. {
            self.first.get_or_insert(n);
        }
        self.peak = self
            .peak
            .max(p.force.abs() * (k.inner.materials()[B].limit / p.limit));
        self.hand = self.hand.max(b.y.abs());
        self.offset = self.offset.max(b.offset().abs());
    }
    pub fn dry(self) -> f64 {
        self.ledger.dry[B]
    }
    pub fn slid(self) -> bool {
        self.first.is_some()
    }
}

/// Skin and backing energies in the order used by prepare_heat.
pub fn pads(w: &Chamber) -> [[f64; 2]; 3] {
    w.heads().map(|x| [x.skin, x.body])
}
pub fn directions(w: &Kiln) -> [Vec<[f64; 2]>; 2] {
    let roads = w.chamber().sections();
    let j = w.currents();
    std::array::from_fn(|i| {
        roads[i]
            .iter()
            .zip(j[i])
            .map(|(x, &v)| [x.heat + v, x.heat - v])
            .collect()
    })
}
