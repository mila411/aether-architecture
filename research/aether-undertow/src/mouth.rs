//! A point in the medium where motion may change polarization.
//! Positive pressure turns the clock. Negative pressure drives the load.
//! Their product channels stay on the same circle as their source.

use crate::{field::sections, Profile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Clear,
    Clock,
    Load,
}

impl Channel {
    /// A second visit can undo the transfer. No receipt survives in the law.
    pub fn exchange(self, other: Self) -> Self {
        if self == other {
            Self::Clear
        } else if self == Self::Clear {
            other
        } else {
            self
        }
    }

    pub fn letter(self) -> char {
        match self {
            Self::Clear => '-',
            Self::Clock => 'T',
            Self::Load => 'W',
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub from: f64,
    pub to: f64,
    pub channel: Channel,
}

#[derive(Clone, Copy, Debug)]
pub struct Transfer {
    pub window: Opening,
    /// Energy that goes into this polarization on this visit.
    pub into: f64,
    /// Energy in that polarization that goes back into clear motion.
    pub back: f64,
}

impl Transfer {
    pub fn net(&self) -> f64 {
        self.into - self.back
    }
}

#[derive(Clone, Debug)]
pub struct Run {
    pub transfers: Vec<Transfer>,
    pub clear: f64,
    pub clock: f64,
    pub load: f64,
}

impl Run {
    pub fn energy(&self) -> f64 {
        self.clear + self.clock + self.load
    }

    /// External transducer. One mark on closure per qualifying net transfer.
    /// It cannot spend the same energy once per unit of elapsed time.
    pub fn wire(&self, price: f64) -> Result<String, &'static str> {
        if !price.is_finite() || price <= 0. {
            return Err("use a finite positive price");
        }
        Ok(self
            .transfers
            .iter()
            .filter(|e| e.net() >= price)
            .map(|e| e.window.channel.letter())
            .collect())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    pub x: f64,
    pub tick: Option<f64>,
    pub work: f64,
}

// A root can occur twice between consecutive knots. Split at the extremum
// of t (sign * U - g), whose derivative is piecewise affine.
fn dates(
    p: &Profile,
    x: f64,
    g: f64,
    channel: Channel,
    windows: &mut Vec<Opening>,
) -> Result<(), &'static str> {
    if !(g > 0. && g.is_finite()) {
        return Err("threshold must be finite and positive");
    }
    let sign = if channel == Channel::Clock { 1. } else { -1. };
    // An arc can collect at most the positive area of the whole zero-mean
    // wave. The trapezoids of the absolute knot values bound the L1 norm.
    let end = p.knots().iter().map(|v| v.abs()).sum::<f64>() / (4. * g);
    if end > p.length() * 12. || end > 2048. {
        return Err("too many possible turns to certify");
    }
    let mut corners = vec![0., end];
    for i in (x - end).ceil() as i64..=(x + end).floor() as i64 {
        let t = (x - i as f64).abs();
        if t > 0. && t < end {
            corners.push(t)
        }
    }
    let slope = |t: f64| sign * (p.at(x + t) + p.at(x - t)) / 2. - g;
    let residual = |t: f64| t * (sign * p.light(x, t) - g);
    let mut splits = corners.clone();
    sections(&mut corners, |a, b| {
        let (l, r) = (slope(a), slope(b));
        if l * r < 0. {
            splits.push(a + (b - a) * l / (l - r))
        }
    });
    let mut intervals = splits.clone();
    sections(&mut splits, |a, b| {
        let (fl, fr) = (residual(a), residual(b));
        if fl * fr < 0. {
            let (mut l, mut r) = (a, b);
            for _ in 0..64 {
                let m = (l + r) / 2.;
                if m == l || m == r {
                    break;
                }
                if (residual(m) > 0.) == (fl > 0.) {
                    l = m
                } else {
                    r = m
                }
            }
            intervals.push((l + r) / 2.)
        }
    });
    let mut current: Option<Opening> = None;
    sections(&mut intervals, |a, b| {
        if residual((a + b) / 2.) > 0. {
            // A zero-duration touch never closes a moving contact.
            if let Some(w) = &mut current {
                w.to = b
            } else {
                current = Some(Opening {
                    from: a,
                    to: b,
                    channel,
                })
            }
        } else if let Some(old) = current.take() {
            windows.push(old)
        }
    });
    if let Some(old) = current {
        windows.push(old)
    }
    Ok(())
}

impl Mouth {
    pub fn openings(self, p: &Profile) -> Result<Vec<Opening>, &'static str> {
        if !self.x.is_finite() || self.x.abs() > 4096. || p.integral() != 0. {
            return Err("a bounded position and a zero-mean profile are required");
        }
        let x = self.x.rem_euclid(p.length());
        let mut ws = Vec::new();
        dates(p, x, self.work, Channel::Load, &mut ws)?;
        if let Some(g) = self.tick {
            dates(p, x, g, Channel::Clock, &mut ws)?
        }
        ws.sort_unstable_by(|l, r| l.from.total_cmp(&r.from));
        if ws.len() > 48 || ws.iter().any(|w| w.to - w.from >= p.length()) {
            return Err("too many openings or a continuous opening spanning a full turn");
        }
        Ok(ws)
    }

    /// Integrate the initial phase-speed plane by the complete order of
    /// crossings. All visits to the contact are implied by transport.
    pub fn run(self, p: &Profile) -> Result<Run, &'static str> {
        let windows = self.openings(p)?;
        let period = p.length();
        let x = self.x.rem_euclid(period);
        let mut layers = vec![Line::fixed(0.), Line::fixed(1.)];
        let mut xs = vec![0., period];
        for k in 0..p.knots().len() {
            let at = k as f64;
            xs.push((x - at).rem_euclid(period));
            xs.push((at - x).rem_euclid(period));
        }
        for w in &windows {
            for t in [w.from, w.to] {
                if t > 0. {
                    let mut turn = 0.;
                    while turn < t {
                        layers.push(Line {
                            offset: turn / t,
                            slope: 1. / t,
                        });
                        turn += period;
                    }
                }
            }
        }
        if layers.len() > 192 {
            return Err("partition exceeds the bounded solver");
        }
        for (i, a) in layers.iter().enumerate() {
            for b in &layers[..i] {
                if a.slope == b.slope {
                    continue;
                }
                let y = (a.offset - b.offset) / (b.slope - a.slope);
                if y > 0. && y < period && (0. ..=1.).contains(&a.at(y)) {
                    xs.push(y)
                }
            }
        }
        let mut run = Run {
            transfers: windows
                .iter()
                .map(|&window| Transfer {
                    window,
                    into: 0.,
                    back: 0.,
                })
                .collect(),
            clear: 0.,
            load: 0.,
            clock: 0.,
        };
        let density = |y: f64| (p.at(x + y).powi(2) + p.at(x - y).powi(2)) / 4.;
        sections(&mut xs, |l, r| {
            let y = (l + r) / 2.;
            layers.sort_unstable_by(|a, b| a.at(y).total_cmp(&b.at(y)));
            for ab in layers.windows(2) {
                let (a, b) = (ab[0], ab[1]);
                let (v0, v1) = (a.at(y), b.at(y));
                if v0 >= 1. {
                    break;
                }
                if v0 >= v1 {
                    continue;
                }
                // Width is affine, density quadratic. Simpson is exact on
                // this cell in real arithmetic.
                let integrand = |d| (b.at(d) - a.at(d)) * density(d);
                let energy = (r - l) * (integrand(l) + 4. * integrand(y) + integrand(r)) / 6.;
                if energy <= 0. {
                    continue;
                }
                let v = (v0 + v1) / 2.;
                let mut carrier = Channel::Clear;
                for e in &mut run.transfers {
                    let w = e.window;
                    let turn = ((v * w.from - y) / period).ceil().max(0.);
                    let displacement = y + period * turn;
                    if displacement < v * w.to && displacement >= v * w.from {
                        if carrier == Channel::Clear {
                            e.into += energy
                        } else if carrier == w.channel {
                            e.back += energy
                        }
                        carrier = carrier.exchange(w.channel)
                    }
                }
                match carrier {
                    Channel::Clear => run.clear += energy,
                    Channel::Clock => run.clock += energy,
                    Channel::Load => run.load += energy,
                }
            }
        });
        if (run.energy() - p.energy()).abs() > 1e-10 * (1. + p.energy()) {
            return Err("inconsistent partition energy");
        }
        Ok(run)
    }
}

#[derive(Clone, Copy)]
struct Line {
    offset: f64,
    slope: f64,
}
impl Line {
    fn fixed(offset: f64) -> Self {
        Self { offset, slope: 0. }
    }
    fn at(self, y: f64) -> f64 {
        self.offset + self.slope * y
    }
}

impl Mouth {
    /// Read the three polarizations separately at x. At the mouth itself,
    /// read outgoing rays. The only memory carried by a ray is its motion.
    pub fn channels(
        self,
        p: &Profile,
        x: f64,
        t: f64,
    ) -> Result<[crate::Reading; 3], &'static str> {
        if !(x.abs() <= 4096. && t >= 0. && t <= p.length() * 12.) {
            return Err("outside the channel probe");
        }
        let period = p.length();
        let windows = self.openings(p)?;
        let mut result = [crate::Reading::default(); 3];
        let mut cuts = vec![-1., 0., 1.];
        crate::field::crossings(&mut cuts, x, t);
        let contact = |direction: f64| ((x - self.x) * direction).rem_euclid(period);
        for dir in [-1., 1.] {
            let mut distance = contact(dir);
            while distance < t {
                for w in &windows {
                    for age in [w.from, w.to] {
                        if t - age > distance {
                            cuts.push(dir * distance / (t - age))
                        }
                    }
                }
                distance += period
            }
        }
        sections(&mut cuts, |a, b| {
            let c = (a + b) / 2.;
            let d = contact(c.signum());
            let mut i = 0;
            // Follow this characteristic in chronological order. Between
            // adjacent cuts all rays have the same sequence of exchanges.
            for n in (0..=(t / period).floor() as usize).rev() {
                let age = t - (d + period * n as f64) / c.abs();
                if age < 0. {
                    continue;
                }
                let u = p.light(self.x.rem_euclid(period), age);
                if u < -self.work && i != 1 {
                    i = 2 - i
                } else if self.tick.is_some_and(|g| u > g) && i != 2 {
                    i = 1 - i
                }
            }
            result[i].add(a, b, p.at(x - a * t), p.at(x - b * t))
        });
        Ok(result)
    }
}
