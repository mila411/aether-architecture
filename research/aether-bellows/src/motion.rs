//! Cartesian motion. No contact flag, episode number or time in the state.
use crate::Result;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Body {
    pub x: f64,
    pub v: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub x: f64,
    pub p: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion<const B: usize, const L: usize> {
    pub bodies: [Body; B],
    pub light: [Light; L],
}

/// An open end has no force. At a closed end, positive penetration
/// raises the energy even at zero momentum.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Guide {
    pub left: Option<usize>,
    pub right: Option<usize>,
    pub force: f64,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Ledger {
    pub loss: f64,
    pub work: f64,
    pub max_de: f64,
    pub max_dp: f64,
}

#[derive(Clone, Copy)]
pub(crate) struct Stress<const B: usize> {
    pub forces: [f64; B],
    pub elastic: f64,
    pub loss: f64,
    pub work: f64,
    // Surfaces at which a slope can change. These only refine integration.
    pub cuts: [f64; 4],
}

impl<const B: usize> Stress<B> {
    pub fn free() -> Self {
        Self {
            forces: [0.; B],
            elastic: 0.,
            loss: 0.,
            work: 0.,
            cuts: [0.; 4],
        }
    }
}

pub(crate) trait Material<const B: usize> {
    fn masses(&self) -> [f64; B];
    fn stress(&self, bodies: &[Body; B]) -> Stress<B>;
}

pub(crate) struct Bench<M, const L: usize> {
    pub solid: M,
    pub c: f64,
    pub guides: [Guide; L],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Reading<const B: usize, const L: usize> {
    pub t: f64,
    pub motion: Motion<B, L>,
    pub energy: f64,
    pub momentum: f64,
    pub ledger: Ledger,
    pub power: f64,
    pub rays: [Ray; L],
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ray {
    pub energy: f64,
    pub speed: f64,
    pub thrust: f64,
}

#[derive(Clone, Copy)]
struct Slope<const B: usize, const L: usize> {
    rate: Motion<B, L>,
    loss: f64,
    work: f64,
    energy: f64,
    momentum: f64,
    rays: [Ray; L],
    cuts: [f64; 4],
}

impl<const B: usize, const L: usize> Motion<B, L> {
    fn add(&mut self, rate: &Self, h: f64) {
        for (a, b) in self.bodies.iter_mut().zip(&rate.bodies) {
            a.x += h * b.x;
            a.v += h * b.v;
        }
        for (a, b) in self.light.iter_mut().zip(&rate.light) {
            a.x += h * b.x;
            a.p += h * b.p;
        }
    }

    fn zero() -> Self {
        Self {
            bodies: [Body::default(); B],
            light: [Light::default(); L],
        }
    }
    /// Keep the rounding remainder of each accepted increment local to
    /// this integration. No balance or past measurement enters this sum.
    fn accumulate(&mut self, inc: &Self, rem: &mut Self) {
        let add = |x: &mut f64, delta: f64, error: &mut f64| {
            if delta == 0. {
                return;
            }
            let y = delta - *error;
            let sum = *x + y;
            *error = (sum - *x) - y;
            *x = sum;
        };
        for ((a, b), e) in self.bodies.iter_mut().zip(&inc.bodies).zip(&mut rem.bodies) {
            add(&mut a.x, b.x, &mut e.x);
            add(&mut a.v, b.v, &mut e.v);
        }
        for ((a, b), e) in self.light.iter_mut().zip(&inc.light).zip(&mut rem.light) {
            add(&mut a.x, b.x, &mut e.x);
            add(&mut a.p, b.p, &mut e.p);
        }
    }

    fn moved(mut self, rate: &Self, h: f64) -> Self {
        self.add(rate, h);
        self
    }
}

struct Step<const B: usize, const L: usize> {
    next: Motion<B, L>,
    end: Slope<B, L>,
    loss: f64,
    work: f64,
    remainder: Motion<B, L>,
}

impl<M, const L: usize> Bench<M, L> {
    fn slope<const B: usize>(&self, m: &Motion<B, L>) -> Result<Slope<B, L>>
    where
        M: Material<B>,
    {
        let masses = self.solid.masses();
        let mut s = self.solid.stress(&m.bodies);
        let mut energy = s.elastic;
        let mut momentum = 0.;
        let mut rays = [Ray::default(); L];
        let mut rate = *m;
        for (i, guide) in self.guides.iter().enumerate() {
            let Light { x, p } = m.light[i];
            let a = guide.left.map_or(0., |j| (m.bodies[j].x - x).max(0.));
            let b = guide.right.map_or(0., |j| (x - m.bodies[j].x).max(0.));
            if let (Some(l), Some(r)) = (guide.left, guide.right) {
                if m.bodies[l].x >= m.bodies[r].x {
                    return Err("guide has closed");
                }
            }
            let u = self.c * p;
            let z = guide.force * (b - a);
            let e = (u * u + z * z).sqrt();
            if !(e > 0. && e.is_finite() && x.is_finite()) {
                return Err("lost optical mode");
            }
            // H = hypot(c p, F penetration). dH/dp goes smoothly through zero.
            let speed = self.c * (u / e);
            let thrust = guide.force * (z / e);
            if let Some(j) = if a > 0. { guide.left } else { guide.right } {
                s.forces[j] += thrust;
            }
            rate.light[i] = Light {
                x: speed,
                p: -thrust,
            };
            rays[i] = Ray {
                energy: e,
                speed,
                thrust,
            };
            energy += e;
            momentum += p;
        }
        for (j, body) in m.bodies.iter().enumerate() {
            if !(body.v.abs() < self.c && body.x.is_finite()) {
                return Err("body outside flight sector");
            }
            let p = masses[j] * body.v;
            energy += 0.5 * p * body.v;
            momentum += p;
            rate.bodies[j] = Body {
                x: body.v,
                v: s.forces[j] / masses[j],
            };
        }
        if !(energy.is_finite() && momentum.is_finite() && s.loss >= 0. && s.work >= 0.) {
            return Err("invalid material");
        }
        Ok(Slope {
            rate,
            loss: s.loss,
            work: s.work,
            energy,
            momentum,
            rays,
            cuts: s.cuts,
        })
    }

    fn trial<const B: usize>(
        &self,
        m: Motion<B, L>,
        a: Slope<B, L>,
        h: f64,
        mut remainder: Motion<B, L>,
    ) -> Result<Step<B, L>>
    where
        M: Material<B>,
    {
        let b = self.slope(&m.moved(&a.rate, h * 0.5))?;
        let c = self.slope(&m.moved(&b.rate, h * 0.5))?;
        let d = self.slope(&m.moved(&c.rate, h))?;
        let mut next = m;
        let mut increment = Motion::zero();
        let mut loss = 0.;
        let mut work = 0.;
        for (stage, weight) in [(&a, 1.), (&b, 2.), (&c, 2.), (&d, 1.)] {
            let dt = h * (weight / 6.);
            increment.add(&stage.rate, dt);
            loss += dt * stage.loss;
            work += dt * stage.work;
        }
        next.accumulate(&increment, &mut remainder);
        let end = self.slope(&next)?;
        Ok(Step {
            next,
            end,
            loss,
            work,
            remainder,
        })
    }

    fn crossed<const B: usize>(
        &self,
        m: &Motion<B, L>,
        s: &Slope<B, L>,
        n: &Motion<B, L>,
        r: &Slope<B, L>,
    ) -> bool {
        let crosses = |a: f64, b: f64| (a < 0. && b >= 0.) || (a > 0. && b <= 0.);
        if s.cuts.iter().zip(r.cuts).any(|(&a, b)| crosses(a, b)) {
            return true;
        }
        self.guides.iter().enumerate().any(|(i, g)| {
            crosses(m.light[i].p, n.light[i].p)
                || [g.left, g.right]
                    .into_iter()
                    .flatten()
                    .any(|j| crosses(m.light[i].x - m.bodies[j].x, n.light[i].x - n.bodies[j].x))
        })
    }

    /// Split the integration at the first bracketed kink in any guide or
    /// material. Every stage still evaluates *all* forces at the same state.
    pub fn follow<const B: usize>(
        &self,
        initial: Motion<B, L>,
        until: f64,
        step: f64,
        mut observe: impl FnMut(Reading<B, L>) -> bool,
    ) -> Result<Reading<B, L>>
    where
        M: Material<B>,
    {
        if !(until > 0.
            && step > 0.
            && step.is_finite()
            && until / step <= 2_000_000.
            && self.c > 0.
            && self.c.is_finite()
            && self.solid.masses().iter().all(|m| *m > 0. && m.is_finite())
            && self.guides.iter().all(|g| {
                g.force > 0.
                    && g.force.is_finite()
                    && [g.left, g.right].into_iter().flatten().all(|i| i < B)
            }))
        {
            return Err("invalid bench or excessive cut");
        }
        let mut m = initial;
        let mut carry = Motion::zero();
        let mut s = self.slope(&m)?;
        let (e0, p0) = (s.energy, s.momentum);
        let mut ledger = Ledger::default();
        let mut t = 0.;
        for _ in 0..2_010_000 {
            let reading = Reading {
                t,
                motion: m,
                energy: s.energy,
                momentum: s.momentum,
                ledger,
                power: s.work,
                rays: s.rays,
            };
            if observe(reading) || t >= until {
                return Ok(reading);
            }
            let mut h = (until - t).min(step);
            let mut trial = self.trial(m, s, h, carry)?;
            if self.crossed(&m, &s, &trial.next, &trial.end) {
                let mut lo = 0.;
                let mut hi = h;
                for _ in 0..46 {
                    let mid = (lo + hi) * 0.5;
                    let Step {
                        next: x, end: f, ..
                    } = self.trial(m, s, mid, carry)?;
                    if self.crossed(&m, &s, &x, &f) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                // Step through a root rounded back onto the starting surface.
                // This never pins positions, switches forces or groups hits.
                h = hi.max(h * 1e-8);
                trial = self.trial(m, s, h, carry)?;
            }
            if t + h <= t {
                return Err("unresolved substep");
            }
            t += h;
            let Step {
                next: n,
                end: r,
                loss: dl,
                work: dw,
                remainder,
            } = trial;
            carry = remainder;
            ledger.loss += dl;
            ledger.work += dw;
            ledger.max_de = ledger
                .max_de
                .max((r.energy + ledger.loss + ledger.work - e0).abs());
            ledger.max_dp = ledger.max_dp.max((r.momentum - p0).abs());
            if !(ledger.loss.is_finite()
                && ledger.work.is_finite()
                && ledger.max_de <= 1e-4 * e0.max(1e-10)
                && ledger.max_dp <= 1e-9 * p0.abs().max(1.))
            {
                return Err("refine the step or check the balance");
            }
            m = n;
            s = r;
        }
        Err("too many substeps")
    }
}
