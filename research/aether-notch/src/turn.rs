//! One moving mass at a time. Between ridges the exact local flow
//! is a rotation. At a ridge preserve velocity and change acceleration.
use super::{Design, Observed, Pair};
use std::f64::consts::FRAC_1_SQRT_2 as N;

const C: usize = 0;
const F: usize = 1;
const R: usize = 2;
const Y: usize = 3;
type V = [f64; 4];

#[derive(Clone, Copy)]
struct Turn {
    index: usize,
    g: V,
    w: f64,
    dt: f64,
    sine: f64,
    versine: f64,
}
struct Piece {
    q: V,
    p: V,
}
struct Sweep {
    travel: f64,
    end: f64,
    edge: Option<(f64, f64)>,
}
fn dot(x: V, y: V) -> f64 {
    x.into_iter().zip(y).map(|(a, b)| a * b).sum()
}

impl Turn {
    fn new(index: usize, g: V, dt: f64) -> Self {
        let w = dot(g, g).sqrt();
        assert!(w * dt < std::f64::consts::FRAC_PI_2);
        let theta = w * dt;
        Self {
            index,
            g,
            w,
            dt,
            sine: theta.sin(),
            versine: 2. * (0.5 * theta).sin().powi(2),
        }
    }
    fn segment(&self, time: f64, a: f64, p: f64) -> Sweep {
        let (sn, loss) = if time == self.dt {
            (self.sine, self.versine)
        } else {
            let theta = self.w * time;
            (theta.sin(), 2. * (theta * 0.5).sin().powi(2))
        };
        let k = a / self.w;
        Sweep {
            travel: (p * sn + k * loss) / self.w,
            end: p + k * sn - p * loss,
            edge: None,
        }
    }
    /// A segment shorter than a quarter period can turn at most once.
    fn range(&self, a: f64, p: f64, s: &Sweep) -> [f64; 2] {
        let mut lo = s.travel.min(0.);
        let mut hi = s.travel.max(0.);
        if p * s.end < 0. {
            let turning = p * p / (a.abs() + a.hypot(self.w * p));
            if p > 0. {
                hi = turning;
            } else {
                lo = -turning;
            }
        }
        [lo, hi]
    }

    /// Solve for the first genuine passage in the part of the parabola
    /// occupied now. An inward return to the starting ridge is allowed.
    fn crossing(&self, a: f64, p: f64, dist: f64, sign: f64) -> (f64, f64) {
        let b = p / self.w;
        let c = 2. * a / (self.w * self.w) - dist;
        let det = b * b + c * dist;
        if det <= 0. {
            return (f64::INFINITY, 0.);
        }
        let s = det.sqrt();
        let q = -b - s.copysign(b);
        let mut u = f64::INFINITY;
        if c != 0. && q / c > 0. {
            u = q / c;
        }
        if q != 0. && -dist / q > 0. {
            u = u.min(-dist / q);
        }
        (2. * u.atan() / self.w, (self.w * s).copysign(sign))
    }

    fn visit(&self, z: &Piece, s: &Sweep, a: f64, range: [f64; 2], r: &mut Observed) {
        let f = z.q[F];
        let p = z.p[F];
        let df = self.g[F];
        // On an F pass, E_F(d) is concave in travel d. On a
        // support pass it is convex, and its maxima are at the ends.
        let [lo, hi] = range;
        let peak = (f + df * lo).abs().max((f + df * hi).abs());
        r.peak = r.peak.max(peak);
        let high = if self.index == F {
            let slope = a + f * df;
            let curvature = self.w * self.w - df * df;
            let d = if curvature > 1e-15 {
                (slope / curvature).clamp(lo, hi)
            } else {
                0.
            };
            0.5 * (f * f + p * p) + d * (slope - 0.5 * curvature * d)
        } else {
            0.5 * (peak * peak + p * p)
        };
        r.highest = r.highest.max(high);
        if let Some((edge, _)) = s.edge {
            r.crossings += 1;
            if r.first == 0 && (self.g[R] * s.end) * edge > 0. {
                r.first = if edge > 0. { 1 } else { -1 };
            }
        }
    }
    fn apply<const REPORT: bool>(&self, z: &mut Piece, d: Design, r: &mut Observed) {
        let mut time = self.dt;
        let b = d.ridge;
        let g = self.g[R];
        let mut side = d.well(z.q[R]);
        if !d.single && z.q[R].abs() == b && z.q[R] * g * z.p[self.index] > 0. {
            side = if z.q[R] > 0. { 1 } else { -1 };
        }
        // The outer parabolas are unbounded. Barring a roundoff
        // degeneracy, at most two ridges occur on each monotone leg.
        for _ in 0..8 {
            let p = z.p[self.index];
            let mut strains = z.q;
            strains[R] -= 2. * b * f64::from(side);
            let a = -dot(self.g, strains);
            let mut s = self.segment(time, a, p);
            let mut limits = self.range(a, p, &s);
            if !d.single && g != 0. {
                let x = z.q[R];
                let j = g * limits[0];
                let k = g * limits[1];
                let mut next = side;
                let mut left = time;
                for (bound, out) in [(-b, -1_i8), (b, 1_i8)] {
                    if side == -out || bound < x + j.min(k) || bound > x + j.max(k) {
                        continue;
                    }
                    let dist = (bound - x) / g;
                    let sign = if side == 0 { out } else { -out };
                    let (t, v) = self.crossing(a, p, dist, g * f64::from(sign));
                    if t < left {
                        left = t;
                        s = Sweep {
                            travel: dist,
                            end: v,
                            edge: Some((bound, t)),
                        };
                        next = side + sign;
                    }
                }
                if s.edge.is_some() {
                    limits = self.range(a, p, &s);
                    side = next;
                }
            }
            if REPORT {
                self.visit(z, &s, a, limits, r);
            }
            let before = z.q;
            for (e, j) in z.q.iter_mut().zip(self.g) {
                *e += j * s.travel;
            }
            if let Some((edge, _)) = s.edge {
                z.q[R] = edge;
            }
            z.p[self.index] = s.end;
            if REPORT {
                let delta = |x: f64, y: f64| 0.5 * (y - x) * (y + x);
                let y = delta(before[Y], z.q[Y]);
                if self.index != Y {
                    r.load.add(y);
                }
                if self.index == C || self.index == F {
                    let w = delta(strains[R], z.q[R] - d.rest(z.q[R])) + y;
                    r.pen.add(w);
                    if self.index == C {
                        r.tip.add(w + delta(before[F], z.q[F]));
                    }
                }
            }
            if let Some((_, dt)) = s.edge {
                time -= dt;
            } else {
                return;
            }
        }
        panic!("unresolved ridge crossing");
    }
}
pub(super) struct Load {
    d: Design,
    common: Turn,
    follower: Turn,
    recorder: Turn,
    output: Option<Turn>,
    sin: f64,
    loss: f64,
}
impl Load {
    pub(super) fn new(d: Design) -> Self {
        let h = 0.5 / d.rate as f64;
        let g = d.lever;
        let r = d.reader.map_or(0., |m| m.ratio);
        let sin = (2. * h).sin();
        let cos = 2. * h.sin().powi(2);
        Self {
            d,
            common: Turn::new(C, [2., -0.5, 0.5 * g, -0.5 * g * r], h),
            follower: Turn::new(F, [0., N, -N * g, N * g * r], h * 0.5),
            recorder: Turn::new(R, [0., 0., d.omega, -r * d.omega], h * 0.5),
            output: d
                .reader
                .map(|m| Turn::new(Y, [0., 0., 0., m.omega], h * 0.5)),
            sin,
            loss: cos,
        }
    }
    pub(super) fn half<const REPORT: bool>(
        &self,
        pair: &mut [f64; 6],
        ink: &mut Pair,
        out: &mut Pair,
        r: &mut Observed,
    ) {
        let [u, up, v, vp, f, fp] = *pair;
        let mut z = Piece {
            q: [N * (u + v), f, ink.q, out.q],
            p: [N * (up + vp), fp, ink.p, out.p],
        };
        let (du, dv) = (N * (u - v), N * (up - vp));
        let (dq, dp) = (
            -self.loss * du + self.sin * dv,
            -self.loss * dv - self.sin * du,
        );
        let (old_q, old_p) = (z.q[C], z.p[C]);
        let (outer, inner) = if self.d.inside {
            (&self.follower, &self.recorder)
        } else {
            (&self.recorder, &self.follower)
        };
        if let Some(y) = &self.output {
            y.apply::<REPORT>(&mut z, self.d, r);
        }
        for t in [outer, inner, &self.common, inner, outer] {
            t.apply::<REPORT>(&mut z, self.d, r);
        }
        if let Some(y) = &self.output {
            y.apply::<REPORT>(&mut z, self.d, r);
        }
        let (a, b) = (z.q[C] - old_q, z.p[C] - old_p);
        *pair = [
            u + N * (a + dq),
            up + N * (b + dp),
            v + N * (a - dq),
            vp + N * (b - dp),
            z.q[F],
            z.p[F],
        ];
        *ink = Pair {
            q: z.q[R],
            p: z.p[R],
        };
        *out = Pair {
            q: z.q[Y],
            p: z.p[Y],
        };
    }
}
