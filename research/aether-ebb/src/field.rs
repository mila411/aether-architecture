use crate::{flux::root, minima::Certificate, Flux, Result};

/// An affine part of a periodic profile, specified without an address.
/// At a discontinuity the preceding trace must be the larger one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub width: f64,
    pub start: f64,
    pub finish: f64,
}
impl Arc {
    pub fn slope(self) -> f64 {
        (self.finish - self.start) / self.width
    }
    fn crush(self) -> f64 {
        if self.finish < self.start {
            self.width / (self.start - self.finish)
        } else {
            f64::INFINITY
        }
    }
    fn energy(self) -> f64 {
        let (a, b) = (self.start, self.finish);
        self.width * (a * a + a * b + b * b) / 6.
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field(Vec<Arc>, Option<Certificate>);

impl Field {
    pub fn new(parts: Vec<Arc>) -> Result<Self> {
        let mut v = Vec::<Arc>::new();
        let same = |a: Arc, b: Arc| a.finish == b.start && a.slope() == b.slope();
        for b in Self::checked(parts, None)?.0 {
            if let Some(a) = v.last_mut().filter(|x| same(**x, b)) {
                a.finish = b.finish;
                a.width += b.width;
            } else {
                v.push(b);
            }
        }
        if v.len() > 1 && same(*v.last().unwrap(), v[0]) {
            let a = v.pop().unwrap();
            v[0].width += a.width;
            v[0].start = a.start;
        }
        let terminal = crate::minima::surviving(&v);
        Self::checked(v, terminal)
    }

    fn checked(parts: Vec<Arc>, terminal: Option<Certificate>) -> Result<Self> {
        if parts.is_empty() {
            return Err("a phase period is required");
        }
        for (i, &a) in parts.iter().enumerate() {
            if !(a.width > 0.
                && a.width.is_finite()
                && a.start.is_finite()
                && a.finish.is_finite()
                && a.slope().is_finite())
            {
                return Err("invalid affine data");
            }
            if a.finish < parts[(i + 1) % parts.len()].start {
                return Err("upward jumps need a resolved rarefaction");
            }
        }
        if terminal.is_some_and(|k| k.count > parts.len()) {
            return Err("loss of a certified surviving piece");
        }
        let f = Field(parts, terminal);
        if !f.period().is_finite() || !f.energy().is_finite() || !f.momentum().is_finite() {
            return Err("field out of range");
        }
        Ok(f)
    }

    /// Trace through a list of velocities, including the closing part.
    pub fn through(period: f64, values: &[f64]) -> Result<Self> {
        let n = values.len();
        Self::new(
            values
                .iter()
                .enumerate()
                .map(|(i, &v)| Arc {
                    width: period / n as f64,
                    start: v,
                    finish: values[(i + 1) % n],
                })
                .collect(),
        )
    }
    pub fn parts(&self) -> &[Arc] {
        &self.0
    }
    pub fn period(&self) -> f64 {
        self.0.iter().map(|a| a.width).sum()
    }
    pub fn momentum(&self) -> f64 {
        self.0
            .iter()
            .map(|a| 0.5 * a.width * (a.start + a.finish))
            .sum()
    }
    pub fn energy(&self) -> f64 {
        self.0.iter().map(|a| a.energy()).sum()
    }
    pub fn shocks(&self) -> usize {
        self.0
            .iter()
            .enumerate()
            .filter(|(i, a)| a.finish > self.0[(i + 1) % self.0.len()].start)
            .count()
    }
    pub fn uniform(&self) -> bool {
        self.0
            .iter()
            .all(|a| a.start == self.0[0].start && a.finish == a.start)
    }
    pub fn flight(&self) -> Result<Flight<'_>> {
        Flight::new(self)
    }
}

/// A maximal interval between changes of the affine description. Only
/// positive jumps can pay. A disappearing drawing knot is not a receipt.
pub struct Flight<'a> {
    initial: &'a Field,
    fluxes: Vec<Flux>,
    end: Option<f64>,
    kept: Vec<usize>,
}

impl<'a> Flight<'a> {
    fn new(initial: &'a Field) -> Result<Self> {
        let arcs = initial.parts();
        let n = arcs.len();
        let fluxes = (0..n)
            .map(|i| {
                let a = arcs[(i + n - 1) % n];
                let b = arcs[i];
                let jump = a.finish - b.start;
                Flux {
                    jump,
                    left: a.slope(),
                    right: b.slope(),
                    tail: (n == 1).then(|| (a.width / 24.) * jump * jump),
                }
            })
            .collect::<Vec<_>>();
        let mut f = Self {
            initial,
            fluxes,
            end: None,
            kept: vec![],
        };
        let bound = arcs.iter().map(|a| a.crush()).fold(f64::INFINITY, f64::min);
        let mut deadlines = vec![f64::INFINITY; n];
        let mut expanding = vec![];
        for (i, at) in deadlines.iter_mut().enumerate() {
            if n == 1 || initial.1.is_some_and(|s| s.count == n) {
                break;
            }
            if n == 2
                && initial.1.is_some()
                && f.fluxes.iter().filter(|g| g.jump > 0.).count() == 1
                && arcs.iter().all(|a| a.slope() > 0.)
            {
                // Two ramps share a smooth corner c. At that corner the
                // action of the neighbouring lift first ties the local
                // action when m L / (2 (1 + m t)) = |mean - c|.
                let right = usize::from(f.fluxes[0].jump > 0.);
                let drift = initial.1.unwrap().relative(arcs[right].start);
                if drift == 0. {
                    return Err("unresolved corner drift");
                }
                let survivor = if drift > 0. { right } else { 1 - right };
                if i != survivor {
                    *at = initial.period() / (2. * drift.abs()) - 1. / arcs[survivor].slope();
                }
                continue;
            }
            let x = f.fluxes[i].jump;
            let y = f.fluxes[(i + 1) % n].jump;
            if x == 0. && y == 0. {
                *at = arcs[i].crush();
                continue;
            }
            // Parallel expanding lines keep the jump centred on a
            // straight trajectory. Using the relative speed avoids a
            // subtraction of almost equal limiting label widths.
            let slope = arcs[i].slope();
            if slope >= 0.
                && (x == 0. || f.fluxes[i].left == slope)
                && (y == 0. || f.fluxes[(i + 1) % n].right == slope)
            {
                let approach = (x + y) * 0.5 - (arcs[i].finish - arcs[i].start);
                if approach > 0. {
                    *at = arcs[i].width / approach;
                }
                continue;
            }
            let gone = |t| f.width(i, t) <= 0.;
            if bound.is_finite() {
                // A shrinking corner can round a few ulps before a
                // neighbouring collision. Search across the grouping
                // window, or one of those roots would become infinity.
                // Only the first date is used to move any material.
                let crush = arcs[i].crush();
                let hi = (bound + bound * (256. * f64::EPSILON)).min(crush);
                let lost = |t| t >= crush || gone(t);
                if lost(hi) {
                    *at = root(Some(hi), lost)?;
                }
            } else {
                expanding.push(i);
            }
        }
        if !expanding.is_empty() {
            // Only the FIRST intersection must be bracketed. Trying to
            // date every hypothetical crossing in isolation made a
            // parallel pair block real, earlier collisions elsewhere.
            let mut hi = deadlines.iter().copied().fold(f64::INFINITY, f64::min);
            if !hi.is_finite() {
                hi = 1.;
                while !expanding.iter().any(|&i| f.width(i, hi) <= 0.) {
                    hi *= 2.;
                    if !hi.is_finite() {
                        return Err("uncertified terminal fan");
                    }
                }
            }
            hi += hi * (256. * f64::EPSILON);
            for i in expanding {
                if f.width(i, hi) <= 0. {
                    deadlines[i] = root(Some(hi), |t| f.width(i, t) <= 0.)?;
                }
            }
        }
        let end = deadlines.iter().copied().fold(f64::INFINITY, f64::min);
        if end.is_infinite()
            && n > 1
            && !initial.uniform()
            && initial.1.is_none_or(|s| s.count != n)
        {
            return Err("uncertified terminal fan");
        }
        if end.is_finite() {
            if end <= 0. {
                return Err("unresolved simultaneous focus");
            }
            f.end = Some(end);
            // First foci of a continuous launch are direct ratios.
            // Do not fuse nearby dates with the search tolerance used
            // for interacting shocks.
            let tolerance = if initial.shocks() == 0 {
                0.
            } else {
                128. * f64::EPSILON * end
            };
            f.kept = (0..n).filter(|&i| deadlines[i] - end > tolerance).collect();
            if f.kept.is_empty() {
                return Err("lost the whole period");
            }
        }
        if f.fluxes
            .iter()
            .enumerate()
            .any(|(i, g)| g.jump > 0. && !(f.capacity(i) > 0. && f.capacity(i).is_finite()))
        {
            return Err("unresolved shock energy");
        }
        Ok(f)
    }

    // Separation of the two fitted boundaries. Rationalising
    // a/(a+b) - 1/2 preserves the small relative speed of nearly
    // parallel lines. In a long flight, subtracting swallowed labels
    // from the launch width can lose even the sign of this quantity.
    fn width(&self, i: usize, t: f64) -> f64 {
        let p = self.initial.0[i];
        let l = self.fluxes[i];
        let r = self.fluxes[(i + 1) % self.fluxes.len()];
        let m = p.slope();
        let a = (1. + m * t).max(0.).sqrt();
        let correction = |d: f64, o: f64| {
            if d == 0. || m == o {
                return 0.;
            }
            let b = (1. + o * t).max(0.).sqrt();
            0.5 * d * ((m - o) * t / (a + b).powi(2))
        };
        let closing = 0.5 * (l.jump + r.jump) - (p.finish - p.start);
        let extra = correction(l.jump, l.left) + correction(r.jump, r.right);
        (-extra).mul_add(t, (-closing).mul_add(t, p.width))
    }

    /// The amount of the *initial* affine interval swallowed from each
    /// side. It increases monotonically even if physical width grows.
    fn taken(&self, i: usize, t: f64) -> [f64; 2] {
        let left = self.fluxes[i];
        let right = self.fluxes[(i + 1) % self.fluxes.len()];
        let m = left.right;
        let consume = |d: f64, m: f64, other: f64| {
            if d == 0. {
                return 0.;
            }
            let a = (1. + m * t).max(0.).sqrt();
            let b = (1. + other * t).max(0.).sqrt();
            d * t / (a * (a + b))
        };
        if t.is_finite() && self.initial.0[i].crush() <= t && left.jump + right.jump > 0. {
            return [f64::INFINITY; 2];
        }
        [
            consume(left.jump, m, left.left),
            consume(right.jump, m, right.right),
        ]
    }

    pub fn duration(&self) -> Option<f64> {
        self.end
    }
    pub fn fluxes(&self) -> &[Flux] {
        &self.fluxes
    }
    pub fn kept(&self) -> &[usize] {
        &self.kept
    }
    pub fn capacity(&self, i: usize) -> f64 {
        let g = self.fluxes[i];
        self.end.map_or_else(|| g.limit(), |t| g.loss(t))
    }
    pub fn time_to(&self, i: usize, amount: f64) -> Result<Option<f64>> {
        self.fluxes
            .get(i)
            .ok_or("unknown boundary")?
            .hit(amount, self.end)
    }

    /// A laboratory cut inside the flight. The first remaining knot
    /// serves as an arbitrary origin. No receipt or timer is installed.
    pub fn at(&self, t: f64) -> Result<Field> {
        if !t.is_finite() || t < 0. || self.end.is_some_and(|limit| t > limit) {
            return Err("cut outside this flight");
        }
        if t == 0. {
            return Ok(self.initial.clone());
        }
        if let [a] = self.initial.parts() {
            let mid = 0.5 * (a.start + a.finish);
            let half = 0.5 * (a.finish - a.start) / (1. + t * a.slope());
            if a.finish > a.start && mid + half == mid - half {
                return Err("cut outside velocity resolution");
            }
            return Field::checked(
                vec![Arc {
                    width: a.width,
                    start: mid - half,
                    finish: mid + half,
                }],
                self.initial.1,
            );
        }
        if self.end == Some(t) && self.kept.len() == 1 {
            // The last survivor spans a full period. Recover its two
            // traces from slope and momentum instead of subtracting
            // two nearly exhausted label intervals.
            let w = self.initial.period();
            let mean = self
                .initial
                .1
                .map_or_else(|| self.initial.momentum() / w, |s| s.relative(0.));
            let survivor = self.initial.0[self.kept[0]];
            let dv = survivor.finish - survivor.start;
            let half = (0.5 * w / (survivor.width + dv * t)) * dv;
            if dv > 0. && mean + half == mean - half {
                return Err("last jump outside resolution");
            }
            return Field::checked(
                vec![Arc {
                    width: w,
                    start: mean - half,
                    finish: mean + half,
                }],
                self.initial.1,
            );
        }
        let mut out = vec![];
        let mut keep = self.kept.iter().copied().peekable();
        for (i, a) in self.initial.0.iter().copied().enumerate() {
            if self.end == Some(t) {
                if keep.peek() != Some(&i) {
                    continue;
                }
                keep.next();
            }
            let m = a.slope();
            let [l, r] = self.taken(i, t);
            let w = self.width(i, t);
            out.push(Arc {
                width: w,
                start: a.start + m * l,
                finish: a.finish - m * r,
            });
        }
        Field::checked(out, self.initial.1)
    }
    pub fn next(&self) -> Result<Option<Field>> {
        let Some(t) = self.end else {
            return Ok(None);
        };
        let state = self.at(t)?;
        let f = self.initial;
        let energy = f.energy();
        let sum = state.energy() + self.fluxes.iter().map(|g| g.loss(t)).sum::<f64>();
        if (state.period() - f.period()).abs() > 1e-8 * f.period()
            || (state.momentum() - f.momentum()).abs() > 1e-8 * (f.period() * energy).sqrt()
            || !sum.is_finite()
            || (sum - energy).abs() > 1e-8 * energy
        {
            return Err("unresolved balance at a change of profile");
        }
        Ok(Some(state))
    }
}
