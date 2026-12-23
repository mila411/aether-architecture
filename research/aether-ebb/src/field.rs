use crate::{
    flux::root,
    minima::Certificate,
    sections::{Leg, Sections},
    Flux, Result,
};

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
pub struct Field {
    arcs: Vec<Arc>,
    terminal: Option<Certificate>,
    sections: Option<Sections>,
}

impl Field {
    pub fn new(parts: Vec<Arc>) -> Result<Self> {
        let mut v = Vec::<Arc>::new();
        let same = |a: Arc, b: Arc| a.finish == b.start && a.slope() == b.slope();
        for b in Self::checked(parts, None, None)?.arcs {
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
        let sections = terminal.and_then(|c| Sections::new(&v, c));
        Self::checked(v, terminal, sections)
    }

    fn checked(
        parts: Vec<Arc>,
        terminal: Option<Certificate>,
        sections: Option<Sections>,
    ) -> Result<Self> {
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
        let f = Field {
            arcs: parts,
            terminal,
            sections,
        };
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
        &self.arcs
    }
    pub fn period(&self) -> f64 {
        self.arcs.iter().map(|a| a.width).sum()
    }
    pub fn momentum(&self) -> f64 {
        self.arcs
            .iter()
            .map(|a| 0.5 * a.width * (a.start + a.finish))
            .sum()
    }
    pub fn energy(&self) -> f64 {
        self.arcs.iter().map(|a| a.energy()).sum()
    }
    pub fn shocks(&self) -> usize {
        self.arcs
            .iter()
            .enumerate()
            .filter(|(i, a)| a.finish > self.arcs[(i + 1) % self.arcs.len()].start)
            .count()
    }
    pub fn uniform(&self) -> bool {
        self.arcs
            .iter()
            .all(|a| a.start == self.arcs[0].start && a.finish == a.start)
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
    legs: Vec<Option<Leg>>,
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
            legs: (0..n)
                .map(|i| initial.sections.as_ref()?.leg(arcs, i))
                .collect(),
            end: None,
            kept: vec![],
        };
        let bound = arcs.iter().map(|a| a.crush()).fold(f64::INFINITY, f64::min);
        let mut deadlines = vec![f64::INFINITY; n];
        let mut expanding = vec![];
        for (i, at) in deadlines.iter_mut().enumerate() {
            if n == 1 || initial.terminal.is_some_and(|s| s.count == n) {
                break;
            }
            if n == 2
                && initial.terminal.is_some()
                && f.fluxes.iter().filter(|g| g.jump > 0.).count() == 1
                && arcs.iter().all(|a| a.slope() > 0.)
            {
                // Two ramps share a smooth corner c. At that corner the
                // action of the neighbouring lift first ties the local
                // action when m L / (2 (1 + m t)) = |mean - c|.
                let right = usize::from(f.fluxes[0].jump > 0.);
                let drift = initial.terminal.unwrap().relative(arcs[right].start);
                if drift == 0. {
                    return Err("unresolved corner drift");
                }
                let survivor = if drift > 0. { right } else { 1 - right };
                if i != survivor {
                    *at = initial.period() / (2. * drift.abs()) - 1. / arcs[survivor].slope();
                }
                continue;
            }
            if let Some(leg) = f.legs[i] {
                *at = leg.end();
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
            && initial.terminal.is_none_or(|s| s.count != n)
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
        let p = self.initial.arcs[i];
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
        if t.is_finite() && self.initial.arcs[i].crush() <= t && left.jump + right.jump > 0. {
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
    /// Old shocks entering the boundary before the given survivor.
    /// A drawing corner carries no load. A full period may collapse to
    /// a single survivor in which case the range wraps exactly once.
    pub(crate) fn incident(&self, slot: usize) -> impl Iterator<Item = usize> + '_ {
        let k = self.kept.len();
        let n = self.fluxes.len();
        let last = self.kept[slot];
        let prev = self.kept[(slot + k - 1) % k];
        let count = if last > prev {
            last - prev
        } else {
            n - prev + last
        };
        (1..=count)
            .map(move |j| (prev + j) % n)
            .filter(|&i| self.fluxes[i].jump > 0.)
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

    /// Every remaining part contains a minimum of the centred primitive.
    /// At a shock the two residual triangular areas above those minima
    /// are equal. Split the jump in proportion to the square roots of
    /// the evolved slopes, even after each swallowed label width rounds
    /// to the width of its entire original part.
    fn terminal_cut(&self, t: f64, mean: f64) -> Result<Field> {
        let mut cuts = Vec::with_capacity(self.fluxes.len());
        for g in &self.fluxes {
            if g.jump == 0. {
                cuts.push((0., 0.));
                continue;
            }
            let m = g.left;
            let n = g.right;
            if m <= 0. || n <= 0. {
                return Err("invalid terminal slopes");
            }
            let l = (t + 1. / m).sqrt();
            let r = (t + 1. / n).sqrt();
            let gap = g.gap(t);
            let a = gap * (r / (l + r));
            let b = gap * (l / (l + r));
            if !(mean + a > mean && mean - b < mean) {
                return Err("terminal traces below resolution");
            }
            cuts.push((a, b));
        }
        let mut out = vec![];
        for (i, p) in self.initial.arcs.iter().enumerate() {
            let l = cuts[i].1;
            let r = cuts[(i + 1) % cuts.len()].0;
            let width = if p.slope() == 0. {
                p.width
            } else {
                (l + r) * (t + 1. / p.slope())
            };
            out.push(Arc {
                width,
                start: mean - l,
                finish: mean + r,
            });
        }
        let next = Field::checked(out, self.initial.terminal, self.initial.sections.clone())?;
        if (next.period() - self.initial.period()).abs() > 1e-8 * self.initial.period() {
            return Err("unresolved terminal period");
        }
        Ok(next)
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
                self.initial.terminal,
                None,
            );
        }
        if self.end.is_none() {
            if let Some(c) = self.initial.terminal {
                return self.terminal_cut(t, c.relative(0.));
            }
        }
        if self.end == Some(t) && self.kept.len() == 1 {
            // The last survivor spans a full period. Recover its two
            // traces from slope and momentum instead of subtracting
            // two nearly exhausted label intervals.
            let w = self.initial.period();
            let mean = self
                .initial
                .terminal
                .map_or_else(|| self.initial.momentum() / w, |s| s.relative(0.));
            let survivor = self.initial.arcs[self.kept[0]];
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
                self.initial.terminal,
                None,
            );
        }
        let mut out = vec![];
        let mut keep = self.kept.iter().copied().peekable();
        for (i, a) in self.initial.arcs.iter().copied().enumerate() {
            if self.end == Some(t) {
                if keep.peek() != Some(&i) {
                    continue;
                }
                keep.next();
            }
            if let Some(leg) = self.legs[i] {
                out.push(leg.at(t)?);
                continue;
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
        let sections = if self.end == Some(t) {
            self.initial
                .sections
                .as_ref()
                .and_then(|s| s.project(&self.kept))
        } else {
            self.initial.sections.clone()
        };
        Field::checked(out, self.initial.terminal, sections)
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
