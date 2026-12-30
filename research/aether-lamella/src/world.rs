//! Three continuous roads and a differential receiver. All lines first
//! deliver their current cells. Only then do outgoing components enter.
//! One departure advances one cell regardless of station order.
use crate::{
    bridge::{Bridge, Echo, Receiver},
    rate,
    road::Support,
    Joint, Material, Payment, Result, State, Surface,
};
use aether_harp::Sum;
use aether_trestle::{bench::preset, Exchange};
#[derive(Clone, Debug)]
struct Line {
    cells: Vec<[f64; 2]>,
    cursor: usize,
    weight: f64,
}
impl Line {
    fn new(n: usize, weight: f64) -> Self {
        Self {
            cells: vec![[0.; 2]; n],
            cursor: 0,
            weight,
        }
    }
    fn here(&self) -> [f64; 2] {
        self.cells[self.cursor]
    }
    fn insert(&mut self, out: [f64; 2]) {
        self.cells[self.cursor] = out;
        self.cursor = (self.cursor + 1) % self.cells.len();
    }
    fn totals(&self, u: f64) -> [f64; 2] {
        let mut e = Sum::default();
        let mut p = Sum::default();
        for [a, b] in self.cells.iter().copied() {
            e.add(self.weight * ((a - 0.5 * u).powi(2) + (b - 0.5 * u).powi(2)));
            p.add(self.weight * (a + b));
        }
        [e.get(), p.get()]
    }
    fn mass(&self) -> f64 {
        self.cells.len() as f64 * self.weight
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Setup {
    pub surface: Surface,
    pub bridge: Bridge,
    /// Compliance of each upstream shoe, zero for the original road.
    pub upstream: f64,
    /// Reverse the three cyclic C-to-B connections.
    pub reverse: bool,
}
impl Setup {
    pub fn compliant(mut self, k: f64) -> Self {
        self.upstream = 1. / k;
        self.surface.hand_compliance = 0.5 / k;
        self
    }
}
#[derive(Clone, Debug)]
struct Road {
    a: Support,
    b: Support,
    c: State,
    feed: Line,
    span: Line,
    arm: Line,
}
#[derive(Clone, Debug)]
pub struct World {
    roads: [Road; 3],
    joint: Joint,
    setup: Setup,
    h: f64,
    receiver: Receiver,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Flow {
    pub a: Exchange,
    pub b: Exchange,
    pub c: Payment,
    pub incident: f64,
    pub answer: f64,
    pub incoming: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Passage {
    pub stations: [Flow; 3],
    pub echo: Echo,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Balance {
    pub energy: f64,
    pub momentum: f64,
    pub arms: f64,
    pub receiver: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Bound {
    pub speed: f64,
    pub remaining: f64,
    pub hand_travel: [f64; 3],
    pub set_travel: f64,
}
impl World {
    pub fn new(setup: Setup, q: usize, speeds: [f64; 3]) -> Result<Self> {
        let hz = rate(q)?;
        if !(0. ..=1.).contains(&setup.upstream)
            || !setup.bridge.valid()
            || !speeds.iter().all(|v| (0. ..=0.0625).contains(&v.abs()))
        {
            return Err("invalid line, shoe or launch");
        }
        let t = preset("level", q, 0.)?;
        let l = t.layout;
        let [a, b, c] = l.mounts;
        let [j, k] = l.primary;
        if t.release != 0 || t.lift != 0 || !l.shared || l.direct.is_some() || j.z != k.z {
            return Err("level geometry");
        }
        let h = 1. / hz as f64;
        let z = l.half.z;
        let joint = Joint::new(c, setup.surface, q, z, setup.bridge.z)?;
        let first = Support::new(a, [j.z, 0., 0.], hz, setup.upstream)?;
        let second = Support::new(b, [j.z, 0., z], hz, setup.upstream)?;
        let roads = std::array::from_fn(|i| {
            let mut a = first.clone();
            a.site.v[0] = speeds[i];
            Road {
                a,
                b: second.clone(),
                c: State::default(),
                feed: Line::new(l.approach(hz), h * j.z),
                span: Line::new(l.flight(hz), h * z),
                arm: Line::new(q * setup.bridge.length[i], 2. * h * setup.bridge.z),
            }
        });
        Ok(Self {
            roads,
            joint,
            setup,
            h,
            receiver: Receiver::default(),
        })
    }
    pub fn setup(&self) -> Setup {
        self.setup
    }
    pub fn material(&self) -> Material {
        self.joint.material()
    }
    pub fn surfaces(&self) -> [State; 3] {
        self.roads.each_ref().map(|r| r.c)
    }
    pub fn receiver(&self) -> Receiver {
        self.receiver
    }
    pub fn lengths(&self) -> [usize; 2] {
        [
            self.roads[0].feed.cells.len(),
            self.roads[0].span.cells.len(),
        ]
    }
    pub fn total(&self) -> Balance {
        let m = self.material();
        let mut b = Balance::default();
        for r in &self.roads {
            b.energy += r.a.energy() + r.b.energy() + m.energy(r.c);
            b.momentum += r.a.momentum() + r.b.momentum() + m.momentum(r.c);
            for link in [&r.feed, &r.span] {
                let [e, p] = link.totals(0.);
                b.energy += e;
                b.momentum += p;
            }
            b.arms += r.arm.totals(0.)[0];
        }
        b.receiver = self.receiver.energy(self.setup.bridge.load);
        b.energy += b.arms + b.receiver;
        b
    }
    /// The arm pairs carry no common momentum. Only material and the
    /// original travelling components contribute to this translation.
    pub fn mass(&self) -> f64 {
        let m = self.material();
        self.roads
            .iter()
            .map(|r| {
                r.a.mass() + r.b.mass() + m.mass.iter().sum::<f64>() + r.feed.mass() + r.span.mass()
            })
            .sum()
    }
    pub fn advance(&mut self) -> Result<Passage> {
        self.advance_with(Bridge::step)
    }
    /// Instrument port for a separate passive termination experiment.
    /// The ordinary Lamella route still calls Bridge::step. A replacement
    /// owns its contact law and must account for both departures and work.
    /// The dry-slip bound below only applies to future standard steps.
    pub fn advance_with(
        &mut self,
        terminal: impl FnOnce(&Bridge, f64, &mut Receiver, [f64; 3]) -> Result<Echo>,
    ) -> Result<Passage> {
        let input = self.roads.each_ref().map(|r| r.arm.here()[0]);
        let echo = terminal(&self.setup.bridge, self.h, &mut self.receiver, input)?;
        let mut stations = [Flow::default(); 3];
        for (r, out) in self.roads.iter_mut().zip(&mut stations) {
            let [ab, ba] = r.feed.here();
            let [incident, answer] = r.span.here();
            let incoming = r.arm.here()[1];
            let a = r.a.advance([ba, 0., 0.])?;
            let b = r.b.advance([ab, 0., answer])?;
            if ![a, b]
                .iter()
                .all(|t| t.force_error < 1e-14 && t.error.abs() < 1e-16 && t.dry >= 0.)
            {
                return Err("approach balance");
            }
            let c = self.joint.advance(&mut r.c, incident, incoming)?;
            *out = Flow {
                a,
                b,
                c,
                incident,
                answer,
                incoming,
            };
        }
        for (i, r) in self.roads.iter_mut().enumerate() {
            let source = if self.setup.reverse {
                (i + 1) % 3
            } else {
                (i + 2) % 3
            };
            let f = stations[i];
            r.feed.insert([f.a.out[0], f.b.out[0]]);
            r.span.insert([f.b.out[2], stations[source].c.foot_out]);
            r.arm.insert([f.c.pair_out, echo.to[i]]);
        }
        Ok(Passage { stations, echo })
    }
    /// Shift the discrete energy by constant multiples of plastic travel
    /// on each shoe. Each future increment can only consume this budget.
    pub fn bound(&self) -> Bound {
        let m = self.material();
        let speed = self.total().momentum / self.mass();
        let mut energy = self.receiver.energy(self.setup.bridge.load);
        let mut reference = [0.; 3];
        let [ch, cs] = m.compliance();
        for (i, r) in self.roads.iter().enumerate() {
            energy += r.a.remaining(speed)
                + r.b.remaining(speed)
                + r.feed.totals(speed)[0]
                + r.span.totals(speed)[0]
                + r.arm.totals(0.)[0];
            let [x, d, s] = r.c.y;
            let [eh, es] = r.c.elastic;
            let [kh, kd] = m.stiffness;
            let k = m.surface.bond;
            let tip = m.jaw * m.jaw_extension(x - d);
            let a = (kh * x + tip).clamp(-0.95 * m.limit[0], 0.95 * m.limit[0]);
            let b = ((s - es - tip / kd) / (kd.recip() + k.recip() + cs))
                .clamp(-m.limit[1], m.limit[1]);
            reference[i] = a;
            // At the present reach the stop's potential coincides with
            // its tangent. Its future excess over this tangent is nonnegative.
            let mut q = kh * (x - (a - tip) / kh).powi(2)
                + kd * (d - (b + tip) / kd).powi(2)
                + k * (s - d - b / k).powi(2)
                + (es + cs * b).powi(2) / cs;
            if ch > 0. {
                q += (eh + ch * a).powi(2) / ch
            }
            for (v, mass) in r.c.v.into_iter().zip(m.mass) {
                q += mass * (v - speed).powi(2)
            }
            energy += 0.5 * q;
        }
        let remaining = energy * (1. + 1e-8) + 1e-29;
        let hand_travel = std::array::from_fn(|i| {
            let a = reference[i];
            remaining / (m.limit[0] - a.abs())
                + (self.roads[i].c.elastic[0] + ch * a).abs()
                + (2. * remaining * ch).sqrt()
        });
        Bound {
            speed,
            remaining,
            hand_travel,
            set_travel: remaining / self.setup.bridge.load.limit,
        }
    }
}
