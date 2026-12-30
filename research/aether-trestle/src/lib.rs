#![forbid(unsafe_code)]
//! Trestle. Finite supports carry the reaction of a hand and a moving
//! scale. The circuit has no clearance, clock, history or end detector.
pub mod bench;
pub mod bound;
mod contact;
pub mod materials;
pub mod scale;
mod span;
use aether_felt::{junction, Packet, Span};
use aether_harp::{Result, Sum};
pub use contact::{Contact, Exchange, Mount, Site};
use span::Beam;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub mounts: [Mount; 3],
    pub primary: [Span; 2],
    /// If present, B's second mass drives this line even after C lets go.
    pub direct: Option<Span>,
    /// Two equal half-spans between feet. Both remain after separation.
    pub half: Span,
    pub shared: bool,
}
impl Layout {
    pub fn flight(self, rate: usize) -> usize {
        2 * self.half.cells(rate)
    }
    pub fn approach(self, rate: usize) -> usize {
        self.primary.iter().map(|s| s.cells(rate)).sum()
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Launch {
    pub speed: f64,
    pub drift: f64,
    /// Give A's foot the opposite impulse. This has a separate price.
    pub balance: bool,
    pub packet: Option<Packet>,
}
#[derive(Clone, Debug)]
pub struct Trestle {
    layout: Layout,
    rate: usize,
    sites: [Site; 3],
    contact: [Contact; 3],
    primary: [Beam; 2],
    support: [Beam; 2],
    direct: Option<Beam>,
    attached: bool,
    fed: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Step {
    pub flow: [Exchange; 3],
    pub incoming: [[f64; 3]; 3],
    /// The direct line at C, including when the clutch is open.
    pub terminal: f64,
    pub sent: f64,
    pub removed: f64,
    pub diverted: f64,
}
impl Step {
    pub fn dry(&self) -> f64 {
        self.flow.iter().map(|s| s.dry).sum()
    }
    pub fn slip(&self) -> f64 {
        self.flow.iter().map(|s| s.slip).sum()
    }
    pub fn numerical(&self) -> f64 {
        self.flow.iter().map(|s| s.numerical).sum()
    }
}
impl Trestle {
    pub fn new(layout: Layout, rate: usize, l: Launch) -> Result<Self> {
        if !(64..=16384).contains(&rate)
            || rate % 16 != 0
            || !(0. ..=1.).contains(&l.speed.abs())
            || !(0. ..=1.).contains(&l.drift.abs())
            || layout.mounts[0].pair.mass[0] != 1.
        {
            return Err("invalid launch or resolution");
        }
        let [a, b, c] = layout.mounts;
        if l.balance && !(0. ..=1.).contains(&(l.speed / a.foot).abs()) {
            return Err("excess counterstroke");
        }
        let span = |s| Beam::new(s, rate, l.drift);
        let [j, k] = layout.primary;
        let mut direct = layout.direct.map(span).transpose()?;
        if let Some(p) = l.packet {
            direct
                .as_mut()
                .ok_or("no packet without a line")?
                .prepare(p.gap, p.cells, p.velocity)?
        }
        let attached = direct.is_some();
        let z = layout.direct.map_or(0., |s| s.z);
        let beam = layout.half.z;
        let contact = [
            Contact::new(a, [j.z, 0., 0.], rate)?,
            Contact::new(b, [k.z, z, beam], rate)?,
            Contact::new(c, [z, 0., beam], rate)?,
        ];
        let mut sites = [Site {
            v: [l.drift; 3],
            ..Site::default()
        }; 3];
        sites[0].v[0] += l.speed;
        if l.balance {
            sites[0].v[2] -= l.speed / a.foot
        }
        let half = span(layout.half)?;
        Ok(Self {
            layout,
            rate,
            sites,
            contact,
            primary: [span(j)?, span(k)?],
            direct,
            attached,
            fed: true,
            support: [half.clone(), half],
        })
    }
    /// Release the matched slip joint at C. It stores no energy.
    /// Subsequent velocity waves reflect with positive sign there.
    pub fn release(&mut self) -> Result<()> {
        if !self.attached {
            return Err("no attached terminal");
        }
        self.contact[2] = Contact::new(
            self.layout.mounts[2],
            [0., 0., self.layout.half.z],
            self.rate,
        )?;
        self.attached = false;
        Ok(())
    }
    pub fn attached(&self) -> bool {
        self.attached
    }
    /// A separate control on the upstream end. Leave its travelling
    /// contents with A and allow the unloaded terminal to reflect.
    pub fn lift(&mut self) -> Result<()> {
        if !self.fed {
            return Err("primary already free");
        }
        let z = self.layout.direct.map_or(0., |x| x.z);
        self.contact[1] = Contact::new(
            self.layout.mounts[1],
            [0., z, self.layout.half.z],
            self.rate,
        )?;
        self.fed = false;
        Ok(())
    }
    pub fn fed(&self) -> bool {
        self.fed
    }
    pub fn sites(&self) -> [Site; 3] {
        self.sites
    }
    pub fn layout(&self) -> Layout {
        self.layout
    }
    pub fn rate(&self) -> usize {
        self.rate
    }
    fn beams(&self) -> impl Iterator<Item = &Beam> {
        self.primary.iter().chain(&self.support).chain(&self.direct)
    }
    pub fn mass(&self) -> f64 {
        self.beams().map(Beam::mass).sum::<f64>()
            + self.layout.mounts.iter().map(|d| d.mass()).sum::<f64>()
    }
    pub fn field(&self, u: f64) -> f64 {
        self.beams().map(|s| s.totals(u)[0]).collect::<Sum>().get()
    }
    pub fn totals(&self) -> [f64; 2] {
        let (mut e, mut p) = (Sum::default(), Sum::default());
        for (d, s) in self.layout.mounts.into_iter().zip(self.sites) {
            e.add(d.energy(s));
            p.add(d.momentum(s))
        }
        for s in self.beams() {
            let [a, b] = s.totals(0.);
            e.add(a);
            p.add(b)
        }
        [e.get(), p.get()]
    }
    /// Laboratory comparison against a translating equilibrium. Only
    /// future ordinary evolution with the same topology is compared.
    pub fn difference(&self, z: [[f64; 2]; 3], u: f64) -> Result<f64> {
        if !u.is_finite() {
            return Err("invalid drift");
        }
        let mut d = Sum::default();
        d.add(self.field(u));
        for (i, &x) in z.iter().enumerate() {
            let mount = self.layout.mounts[i];
            if !mount.admissible(x) {
                return Err("unsupported reference");
            }
            d.add(mount.offset_energy(self.sites[i], x, u))
        }
        Ok(d.get())
    }
    /// A disconnected primary has its own conserved momentum. After
    /// release at B, the other component includes the whole direct span,
    /// even when C is no longer attached to its far end.
    pub fn component(&self, u: f64) -> [f64; 3] {
        let start = usize::from(!self.fed);
        let mut mass = 0.;
        let mut p = Sum::default();
        let mut e = Sum::default();
        for i in start..3 {
            let m = self.layout.mounts[i];
            mass += m.mass();
            p.add(m.momentum(self.sites[i]))
        }
        for line in self.beams().skip(2 * start) {
            let [energy, momentum] = line.totals(u);
            e.add(energy);
            p.add(momentum);
            mass += line.mass();
        }
        [mass, p.get(), e.get()]
    }
    pub fn toward_c(&self, u: f64) -> f64 {
        self.support
            .iter()
            .map(|s| s.forward_peak(u))
            .fold(0., f64::max)
    }
    pub fn step(&mut self) -> Result<Step> {
        self.intercept(1.)
    }
    /// Laboratory copies may divert a component leaving B's foot
    /// while preserving the load seen by the emitter on this step.
    pub fn intercept(&mut self, gain: f64) -> Result<Step> {
        self.intercept_paths(gain, 1.)
    }
    /// Control for the load at C. Changing the direct *wave* alone
    /// does not remove the resistance of its receiving clutch.
    pub fn intercept_paths(&mut self, gain: f64, direct_gain: f64) -> Result<Step> {
        self.intercept_return(gain, direct_gain, 1.)
    }
    /// Keep C's contact active, optionally collecting the return to B
    /// on a matched laboratory load. No change to the outgoing B wave.
    pub fn intercept_return(&mut self, gain: f64, direct_gain: f64, feedback: f64) -> Result<Step> {
        if ![gain, direct_gain, feedback]
            .into_iter()
            .all(|g| (-1. ..=1.).contains(&g))
        {
            return Err("active intervention");
        }
        let [j, k] = self.layout.primary;
        let [jp, at_a] = self.primary[0].incoming();
        let [at_b, kp] = self.primary[1].incoming();
        let [jl, kr] = junction([j.z, k.z], [jp, kp]);
        let [to_middle, at_foot_b] = self.support[0].incoming();
        let [at_foot_c, from_c] = self.support[1].incoming();
        // Both sides of a split reflect at free ends, no fixed wall.
        let (back, through) = if self.layout.shared {
            (from_c, to_middle)
        } else {
            (to_middle, from_c)
        };
        let [terminal, at_shoe] = self.direct.as_ref().map_or([0.; 2], Beam::incoming);
        let at_c = if self.attached { terminal } else { 0. };
        let incoming = [
            [at_a, 0., 0.],
            [if self.fed { at_b } else { 0. }, at_shoe, at_foot_b],
            [at_c, 0., at_foot_c],
        ];
        let flow =
            std::array::from_fn(|i| self.contact[i].advance(&mut self.sites[i], incoming[i]));
        let [a, b, c] = flow.map(|f| f.out);
        let sent = gain * b[2];
        let mass = self.support[0].unit;
        let direct = b[1] * direct_gain;
        let direct_mass = self.direct.as_ref().map_or(0., |l| l.unit);
        let reply = c[2] * feedback;
        let step = Step {
            flow,
            incoming,
            terminal,
            sent,
            removed: mass * (b[2].powi(2) - sent.powi(2))
                + direct_mass * (b[1].powi(2) - direct.powi(2))
                + mass * (c[2].powi(2) - reply.powi(2)),
            diverted: mass * (b[2] - sent) + direct_mass * (b[1] - direct) + mass * (c[2] - reply),
        };
        if !flow.iter().all(|f| {
            f.error.abs() <= 1e-12 && f.force_error <= 1e-12 && f.dry >= 0. && f.slip >= 0.
        }) {
            return Err("unbalanced local contact");
        }
        self.primary[0].advance([a[0], jl]);
        self.primary[1].advance([kr, if self.fed { b[0] } else { at_b }]);
        self.support[0].advance([sent, back]);
        self.support[1].advance([through, reply]);
        if let Some(s) = &mut self.direct {
            s.advance([direct, if self.attached { c[0] } else { terminal }])
        }
        Ok(step)
    }
}
