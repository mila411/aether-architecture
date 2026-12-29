#![forbid(unsafe_code)]
//! Tether. All transport between the pointer and recipient is carried
//! by local velocity and strain on finite elastic spans. Only the bench
//! has an optical history, an experiment clock or a reading threshold.
#[path = "../../aether-reprise/src/arm.rs"]
mod arm;
mod end;
mod line;
pub mod setups;
use aether_harp::{Lamp, Reading, Result};
use aether_witness::{split::Wheels, Load, Motion, Rub};
use arm::{Arm, Edge};
pub use end::{Contact, End, Spring};
use line::Line;
pub use line::{junction, Exchange, Span};

const POINTER: Spring = Spring {
    mass: 1.,
    stiffness: 0.4,
    grip: 1.,
};
#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub spans: [Span; 2],
    pub receiver: Spring,
    pub end: End,
    pub brake: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            spans: [Span::new(21. / 16., 8., 1.), Span::new(0.5, 24., 1.)],
            receiver: Spring {
                mass: 1.,
                stiffness: 512.,
                grip: 0.5,
            },
            end: End::Mobile,
            brake: 0.0015,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Step {
    /// Signed pointer velocity at a strike and its offset in this step.
    pub strike: Option<(f64, f64)>,
    pub near: f64,
    pub far: f64,
    pub emitted: f64,
    pub remote: Contact,
    pub line: Exchange,
    pub seat: f64,
    pub rub: f64,
    pub brake: f64,
    pub pointer_work: f64,
    pub local_error: f64,
    /// Impulse delivered to the fixed support at the near coupling.
    pub near_support: f64,
    pub near_impulse_error: f64,
}
impl Step {
    pub fn heat(self) -> f64 {
        self.seat + self.rub + self.brake + self.remote.heat()
    }
}

#[derive(Clone, Copy, Debug)]
enum Panel {
    Lamp(Arm),
    Return(Motion),
}

#[derive(Clone, Debug)]
pub struct Tether {
    d: Material,
    wheels: Wheels,
    pads: Rub,
    panel: Panel,
    /// A balanced striker on a unit-inertia drum. Its angular position
    /// is cyclic. Neither contact can measure how far it has rolled.
    striker: f64,
    line: Line,
    bob: Motion,
    h: f64,
    sample_end: bool,
}
impl Tether {
    pub fn new(start: Lamp, d: Material, rate: usize, sample_end: bool) -> Result<Self> {
        if !(16..=16384).contains(&rate)
            || !start.axial.is_finite()
            || start.axial >= 0.
            || start.spin != 0.
        {
            return Err("invalid clock or lamp");
        }
        let r = d.receiver;
        if !((0.001..=64.).contains(&r.mass)
            && (0.01..=32768.).contains(&r.stiffness)
            && (0.001..=1.).contains(&r.grip)
            && (0. ..=1.).contains(&d.brake)
            && (r.stiffness / r.mass).sqrt() <= rate as f64 * 2.)
        {
            return Err("invalid or unresolved termination");
        }
        let line = Line::new(d.spans, rate)?;
        Ok(Self {
            d,
            wheels: Wheels::launch(start),
            pads: Rub::new(1.)?,
            panel: Panel::Lamp(Arm::seated()),
            striker: 0.,
            line,
            bob: Motion::default(),
            h: 1. / rate as f64,
            sample_end,
        })
    }
    pub fn recipient(&self) -> Motion {
        self.bob
    }
    pub fn striker(&self) -> f64 {
        self.striker
    }
    pub fn axial(&self) -> f64 {
        self.wheels.axial
    }
    pub fn reading(&self) -> bool {
        matches!(self.panel, Panel::Return(_))
    }
    pub fn pointer(&self) -> Motion {
        match self.panel {
            Panel::Lamp(w) => w.motion(),
            Panel::Return(y) => y,
        }
    }
    pub fn guide(&self) -> &'static str {
        match self.panel {
            Panel::Lamp(w) => w.guide(),
            Panel::Return(_) => "return",
        }
    }
    pub fn local(&self) -> [f64; 8] {
        let y = self.pointer();
        let [a, b] = self.pads.hands.map(|p| p.motion);
        [
            self.wheels.reference,
            self.wheels.moving,
            y.x,
            y.v,
            a.x,
            a.v,
            b.x,
            b.v,
        ]
    }
    pub fn quiet(&self) -> bool {
        matches!(self.panel,Panel::Lamp(w) if w.ready())
            && self.wheels.reference == 0.
            && self.wheels.moving == 0.
            && self.pads.quiet()
            && self.striker == 0.
    }
    pub fn line_totals(&self) -> [f64; 2] {
        self.line.energy_momentum()
    }
    pub fn cell(&self, span: usize, cell: usize) -> [f64; 2] {
        self.line.cell(span, cell)
    }
    pub fn recipient_energy(&self) -> f64 {
        self.bob
            .energy(self.d.receiver.mass, self.d.receiver.stiffness)
    }
    fn devices(&self) -> f64 {
        self.wheels.energy()
            + self.pads.energy()
            + self.pointer().energy(1., POINTER.stiffness)
            + 0.5 * self.striker.powi(2)
            + self.recipient_energy()
    }
    pub fn energy(&self) -> f64 {
        self.devices() + self.line_totals()[0]
    }

    /// Laboratory intervention. Copy, never apply a timed mutation to
    /// an ordinary instrument. Slip allows independent initial states.
    pub fn separate(&self, path: f64, receiver: f64) -> Result<Self> {
        if self.d.receiver.grip == 1. || !self.quiet() || !path.is_finite() || !receiver.is_finite()
        {
            return Err("need a still observer and a slipping joint");
        }
        let mut a = self.clone();
        a.line.scale(path);
        a.bob.x *= receiver;
        a.bob.v *= receiver;
        if !a.energy().is_finite() {
            return Err("invalid laboratory copy");
        }
        Ok(a)
    }
    /// Separate two already moving ends on copies. The intervening
    /// wave is left intact in every comparison. The spans store strain
    /// and velocity, so a rigid offset of the string costs no work.
    /// The far joint permits slip. A cleared pointer returns to its seat.
    pub fn ends_only(&self, pointer: f64, receiver: f64) -> Result<Self> {
        let Panel::Return(mut y) = self.panel else {
            return Err("pointer off return guide");
        };
        if self.d.receiver.grip == 1.
            || !pointer.is_finite()
            || !receiver.is_finite()
            || self.striker != 0.
            || !self.pads.quiet()
            || self.wheels.reference != 0.
            || self.wheels.moving != 0.
        {
            return Err("need an undriven return and a slipping joint");
        }
        let mut a = self.clone();
        y.x *= pointer;
        y.v *= pointer;
        a.panel = if y == Motion::default() {
            Panel::Lamp(Arm::seated())
        } else {
            Panel::Return(y)
        };
        a.bob.x *= receiver;
        a.bob.v *= receiver;
        if !a.energy().is_finite() {
            return Err("invalid laboratory copy");
        }
        Ok(a)
    }

    /// Bench control. Exchange two like masses and spring states
    /// between histories without duplicating either. A slipping
    /// joint carries no elastic energy of its own.
    pub fn swap_recipient(&mut self, other: &mut Self) -> Result<()> {
        let r = self.d.receiver;
        if self.d.end != End::Mobile
            || other.d.end != End::Mobile
            || r.grip >= 1.
            || r.mass != other.d.receiver.mass
            || r.stiffness != other.d.receiver.stiffness
            || r.grip != other.d.receiver.grip
            || self.d.spans[1].impedance() != other.d.spans[1].impedance()
            || self.h != other.h
        {
            return Err("unlike or nonslipping terminations");
        }
        std::mem::swap(&mut self.bob, &mut other.bob);
        Ok(())
    }

    /// The cut leaves a matched load in place of a resting far end.
    pub fn terminate(&self) -> Result<Self> {
        if self.bob != Motion::default() {
            return Err("recipient still moving");
        }
        let mut a = self.clone();
        a.d.end = End::Matched;
        Ok(a)
    }

    pub fn absorb(&mut self, input: &Reading, n: usize) -> Result<()> {
        if n == 0 {
            return Err("empty optical mesh");
        }
        self.wheels.receive(input, n)?;
        Ok(())
    }

    fn drive(&mut self, mut w: Arm, r: &mut Step) -> Result<()> {
        let pads = w.uses_pads();
        let mut shafts = [self.wheels.reference, self.wheels.moving];
        let mut left = self.h;
        for _ in 0..4 {
            if left <= 0. {
                break;
            }
            let edge = w.edge().filter(|e| e.0 <= left);
            let dt = edge.map_or(left, |e| e.0);
            if dt <= 0. {
                return Err("ambiguous seating");
            }
            r.seat += w.coast(&mut shafts, dt)?;
            left -= dt;
            if let Some((_, target)) = edge {
                match target {
                    Edge::Seat => {
                        r.seat += w.motion().energy(1., POINTER.stiffness);
                        w = Arm::seated()
                    }
                    Edge::Strike(mut p) => {
                        if self.striker != 0.
                            || r.near != 0.
                            || r.emitted != 0.
                            || r.strike.is_some()
                        {
                            return Err("overlapping striker contacts");
                        }
                        // Elastic contact with an equal, stationary local
                        // striker. The pointer keeps its own spring energy.
                        r.strike = Some((p.v, self.h - left));
                        self.striker = p.v;
                        p.v = 0.;
                        w = Arm::Guide(p);
                    }
                }
            }
        }
        if left > 0. {
            return Err("too many local contacts");
        }
        let on = if self.sample_end { w.uses_pads() } else { pads };
        if on {
            r.rub = self.pads.advance(&mut shafts, self.h)?.heat;
        } else if !self.pads.quiet() {
            let mut coast = Rub::new(0.)?;
            coast.hands = self.pads.hands;
            r.rub = coast.advance(&mut shafts, self.h)?.heat;
            self.pads.hands = coast.hands;
        }
        if !shafts.iter().all(|s| s.is_finite() && *s >= 0.) {
            return Err("reversed shaft");
        }
        [self.wheels.reference, self.wheels.moving] = shafts;
        self.panel = Panel::Lamp(w);
        Ok(())
    }
    fn near(&mut self, z: f64, r: &mut Step) -> Result<()> {
        let a = r.near;
        let h = self.h;
        if self.striker != 0. {
            let v = self.striker;
            let s = (2. * v + 2. * z * h * a) / (2. + z * h);
            let after = 2. * s - v;
            let impulse = after.clamp(-self.d.brake * h, self.d.brake * h);
            self.striker = after - impulse;
            r.near_support = impulse;
            r.brake = impulse * (after - 0.5 * impulse);
            r.emitted = s - a;
            r.near_impulse_error = self.striker - v + impulse - h * z * (a - r.emitted);
        } else {
            let load = match self.panel {
                Panel::Return(y) => Some(y),
                Panel::Lamp(w) if w.ready() && a != 0. => Some(Motion::default()),
                _ => None,
            };
            if let Some(mut y) = load {
                if !self.pads.quiet() {
                    return Err("pads still moving on engagement");
                }
                let c = POINTER.step(&mut y, z, h, a, End::Ringing);
                r.emitted = c.outgoing;
                r.near_support = c.support;
                r.near_impulse_error = c.impulse_error;
                r.pointer_work = h * z * (a * a - r.emitted * r.emitted);
                // An occupied return guide stays connected to the line.
                self.panel = if y == Motion::default() {
                    Panel::Lamp(Arm::seated())
                } else {
                    Panel::Return(y)
                };
                return Ok(());
            }
            // The tip is clamped while the pointer is away.
            r.emitted = -a;
            r.near_support = 2. * h * z * a;
            r.near_impulse_error = r.near_support - h * z * (a - r.emitted);
        }
        if let Panel::Lamp(w) = self.panel {
            self.drive(w, r)
        } else {
            Err("simultaneous near loads")
        }
    }

    /// One local mechanical interval. Read all four incident traces
    /// before replacing any cell. The report cannot influence this step.
    pub fn step(&mut self) -> Result<Step> {
        let before = self.devices();
        let [near, far] = self.line.ends();
        let [left, right] = self.d.spans.map(Span::impedance);
        let mut r = Step {
            near,
            far,
            ..Step::default()
        };
        self.near(left, &mut r)?;
        r.remote = self
            .d
            .receiver
            .step(&mut self.bob, right, self.h, far, self.d.end);
        r.line = self.line.advance([r.emitted, r.remote.outgoing]);
        r.local_error = self.devices() - before + r.heat() + r.line.delta;
        let residuals = [
            r.local_error,
            r.line.seam_error,
            r.line.momentum_error,
            r.remote.residual,
            r.remote.impulse_error,
            r.near_impulse_error,
        ];
        if !(residuals.iter().all(|x| x.abs() < 1e-12) && r.heat() >= 0. && r.heat().is_finite()) {
            return Err("unbalanced local step");
        }
        Ok(r)
    }
}
