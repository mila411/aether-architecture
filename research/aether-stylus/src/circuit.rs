//! Two continuous Trestle topologies. From the first strike onward
//! there is no switch and no direct line between H at C and R at B.
//! Preserve both directions of travel including the response from C.
use crate::{bench::Material, Tap};
use crate::{
    bench::{rate, Watch},
    Instrument, Joint, Payment, Reader, State,
};
use aether_harp::{Result, Sum};
pub use aether_trestle::bench::fresh;
use aether_trestle::{bench::preset, Contact, Exchange, Mount, Site};
/// The selection grid has one-based row numbers on each road.
pub fn grid(id: usize) -> Result<Material> {
    if !(1..=3584).contains(&id) {
        return Err("grid index");
    }
    let i = id - 1;
    Ok(Material::new(
        [1., 2., 4., 6.][i / 896] / 256.,
        [0.015625, 0.125, 0.5, 2.][i / 224 % 4],
        [0.0625, 0.125, 0.25, 0.5, 0.75, 1., 1.5, 2.][i / 28 % 8],
        [0.5, 2., 8., 32.][i / 7 % 4],
        [0.125, 0.25, 0.5, 0.875, 1.125, 1.375, 1.625][i % 7],
    ))
}

#[derive(Clone, Debug)]
struct Span {
    ring: Vec<[f64; 2]>,
    head: usize,
    cell: f64,
}
impl Span {
    fn new(n: usize, cell: f64) -> Self {
        Self {
            ring: vec![[0.; 2]; n],
            head: 0,
            cell,
        }
    }
    fn arrivals(&self) -> [f64; 2] {
        self.ring[self.head]
    }
    fn send(&mut self, pair: [f64; 2]) {
        self.ring[self.head] = pair;
        self.head = (self.head + 1) % self.ring.len()
    }
    fn bill(&self, u: f64) -> [f64; 2] {
        let mut energy = Sum::default();
        let mut momentum = Sum::default();
        for [a, b] in self.ring.iter().copied() {
            energy.add(self.cell * ((a - u / 2.).powi(2) + (b - u / 2.).powi(2)));
            momentum.add(self.cell * (a + b))
        }
        [energy.get(), momentum.get()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    Level,
    Round,
}
impl Road {
    pub fn tap(self) -> Tap {
        match self {
            Self::Level => Tap::Centre,
            Self::Round => Tap::Hand,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::Round => "round",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "level" => Ok(Self::Level),
            "round" => Ok(Self::Round),
            _ => Err("unknown road"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Circuit {
    rate: usize,
    mounts: [Mount; 2],
    contacts: [Contact; 2],
    input: Span,
    support: [Span; 2],
    impedance: f64,
    apart: bool,
    joint: Joint,
    sites: [Site; 2],
    c: State,
}
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    pub a: Exchange,
    pub b: Exchange,
    pub c: Payment,
    pub incident: f64,
    pub answer: f64,
    pub removed: f64,
    pub diverted: f64,
}
impl Circuit {
    pub fn new(road: Road, reader: Reader, q: usize, speed: f64, apart: bool) -> Result<Self> {
        if !(0. ..=1.).contains(&speed.abs()) {
            return Err("bad strike");
        }
        let rate = rate(q)?;
        let t = preset(road.name(), q, speed)?;
        let l = t.layout;
        let [j, k] = l.primary;
        if t.lift != 0 || t.release != 0 || l.direct.is_some() || j.z != k.z || !l.shared {
            return Err("requires continuous uniform lines");
        }
        let [a, b, c] = l.mounts;
        let z = l.half.z;
        let mut sites = [Site::default(); 2];
        sites[0].v[0] = speed;
        let half = Span::new(l.half.cells(rate), z / rate as f64);
        Ok(Self {
            rate,
            mounts: [a, b],
            sites,
            contacts: [
                Contact::new(a, [j.z, 0., 0.], rate)?,
                Contact::new(b, [k.z, 0., z], rate)?,
            ],
            input: Span::new(l.approach(rate), j.z / rate as f64),
            support: [half.clone(), half],
            impedance: z,
            apart,
            joint: Joint::new(Instrument { mount: c, reader }, rate, [0., z])?,
            c: State::default(),
        })
    }
    pub fn approach(&self) -> usize {
        self.input.ring.len()
    }
    pub fn flight(&self) -> usize {
        2 * self.support[0].ring.len()
    }
    pub fn receiver(&self) -> State {
        self.c
    }
    pub fn instrument(&self) -> Instrument {
        self.joint.instrument()
    }
    pub fn old(&self) -> [Site; 2] {
        self.sites
    }
    pub fn release_reader(&mut self) -> Result<()> {
        self.joint.open(&self.c)
    }
    pub fn totals(&self) -> [f64; 2] {
        let mut e = self.instrument().energy(&self.c);
        let mut p = self.instrument().momentum(&self.c);
        for (m, s) in self.mounts.iter().zip(self.sites) {
            e += m.energy(s);
            p += m.momentum(s)
        }
        for line in [&self.input, &self.support[0], &self.support[1]] {
            let [a, b] = line.bill(0.);
            e += a;
            p += b
        }
        [e, p]
    }
    pub fn step(&mut self) -> Result<Flow> {
        self.with_return(1.)
    }
    /// A matched collector on a copy. It has the same instantaneous
    /// mechanical load and pays for the energy and impulse it diverts.
    pub fn with_return(&mut self, gain: f64) -> Result<Flow> {
        if !(0. ..=1.).contains(&gain) {
            return Err("bad collector");
        }
        let [ab, ba] = self.input.arrivals();
        let [right, cb] = self.support[0].arrivals();
        let [bc, left] = self.support[1].arrivals();
        let (forward, back) = if self.apart {
            (left, right)
        } else {
            (right, left)
        };
        let a = self.contacts[0].advance(&mut self.sites[0], [ba, 0., 0.]);
        let b = self.contacts[1].advance(&mut self.sites[1], [ab, 0., cb]);
        let c = self.joint.advance(&mut self.c, [0., bc])?;
        if [a, b]
            .iter()
            .any(|x| !(x.error.abs() < 1e-12 && x.force_error < 1e-12 && x.dry >= 0.))
        {
            return Err("upstream contact");
        }
        let wave = c.sent[1];
        let collected = self.support[1].cell * wave * (1. - gain);
        self.input.send([a.out[0], b.out[0]]);
        self.support[0].send([b.out[2], back]);
        self.support[1].send([forward, gain * wave]);
        Ok(Flow {
            a,
            b,
            c,
            incident: bc,
            answer: cb,
            removed: collected * wave * (1. + gain),
            diverted: collected,
        })
    }
    /// Cross only the two C-to-B feeds. The outbound components have
    /// just crossed the C contacts. Neither has travelled a cell yet.
    /// Call on every step to make a permanent circuit from birth.
    /// Removed energy and impulse are signed exports to the other line.
    pub fn cross(w: &mut [Self; 2]) -> Result<[Flow; 2]> {
        let [a, b] = w;
        if a.apart
            || b.apart
            || a.rate != b.rate
            || a.flight() != b.flight()
            || a.impedance != b.impedance
        {
            return Err("unmatched lines");
        }
        let mut out = [a.step()?, b.step()?];
        Self::connect(w, &mut out);
        Ok(out)
    }
    /// Three otherwise identical roads in one closed circuit.
    /// C_i drives B_(i+1) while B_i still drives C_i.
    pub fn cycle(w: &mut [Self; 3]) -> Result<[Flow; 3]> {
        if w.iter().any(|v| {
            v.apart
                || v.rate != w[0].rate
                || v.flight() != w[0].flight()
                || v.impedance != w[0].impedance
        }) {
            return Err("unmatched lines");
        }
        let mut out = [w[0].step()?, w[1].step()?, w[2].step()?];
        Self::connect(w, &mut out);
        Ok(out)
    }
    fn connect<const N: usize>(w: &mut [Self; N], out: &mut [Flow; N]) {
        for i in 0..N {
            let line = &mut w[i].support[1];
            let k = (line.head + line.ring.len() - 1) % line.ring.len();
            let u = out[i].c.sent[1];
            let v = out[(i + N - 1) % N].c.sent[1];
            line.ring[k][1] = v;
            out[i].removed = line.cell * (u - v) * (u + v);
            out[i].diverted = line.cell * (u - v);
        }
    }
    /// Sufficient no-slip margin for C under all later passive returns.
    /// Assume no new work, unchanged joints and unfiltered transmission.
    /// Relative energy about a translating, statically admissible state
    /// bounds every later component from B. The current C extensions
    /// are themselves the static reference, including the two stops.
    pub fn bound(&self) -> Option<Lock> {
        let c = self.instrument();
        if self.apart || !c.holds(&self.c) {
            return None;
        }
        let u = self.totals()[1] / self.mass();
        Some(self.lock(u, self.about(u)))
    }
    /// Difference energy belongs to the entire connected component.
    /// The no-slip argument for the three C feet is simultaneous.
    pub fn cycle_bound(w: &[Self; 3]) -> Option<[Lock; 3]> {
        if w.iter().any(|s| {
            s.apart
                || !s.instrument().holds(&s.c)
                || s.rate != w[0].rate
                || s.flight() != w[0].flight()
                || s.impedance != w[0].impedance
        }) {
            return None;
        }
        let u =
            w.iter().map(|s| s.totals()[1]).sum::<f64>() / w.iter().map(Self::mass).sum::<f64>();
        let diff = w.iter().map(|s| s.about(u)).sum();
        Some(w.each_ref().map(|s| s.lock(u, diff)))
    }
    fn mass(&self) -> f64 {
        self.mounts.iter().map(|m| m.mass()).sum::<f64>()
            + self.instrument().mount.mass()
            + [&self.input, &self.support[0], &self.support[1]]
                .iter()
                .map(|l| l.cell * l.ring.len() as f64)
                .sum::<f64>()
    }
    fn about(&self, u: f64) -> f64 {
        let c = self.instrument();
        let mut diff = 0.5 * c.mount.mass() * (self.c.v[3] - u).powi(2);
        for (m, s) in self.mounts.iter().zip(self.sites) {
            let z = if m.admissible(s.y) { s.y } else { [0.; 2] };
            diff += m.offset_energy(s, z, u)
        }
        for span in [&self.input, &self.support[0], &self.support[1]] {
            diff += span.bill(u)[0]
        }
        diff
    }
    fn lock(&self, u: f64, diff: f64) -> Lock {
        let c = self.instrument();
        let d = diff * (1. + 1e-8) + 1e-30;
        let peak = self
            .support
            .iter()
            .flat_map(|s| &s.ring)
            .map(|v| (v[0] - 0.5 * u).abs())
            .fold((d / (2. * self.mounts[1].foot)).sqrt(), f64::max);
        let z = self.impedance;
        let acc = z * (peak + (d / (2. * c.mount.mass())).sqrt() + 1e-14)
            / (c.mount.mass() + 0.5 * z / self.rate as f64);
        let f = c.load(self.c.y);
        let k = c.reader.stiffness * c.reader.compression(&self.c);
        let n = c.reader.tap.normal();
        let load = std::array::from_fn(|i| f[i] + n[i] * k);
        let slack = (0..3)
            .map(|i| c.drag()[i] - load[i].abs() - c.masses()[i] * acc - 1e-14)
            .fold(f64::INFINITY, f64::min);
        Lock {
            u,
            diff,
            peak,
            acc,
            load,
            slack,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Lock {
    pub u: f64,
    pub diff: f64,
    pub peak: f64,
    pub acc: f64,
    pub load: [f64; 3],
    pub slack: f64,
}

#[derive(Clone, Debug)]
pub struct Log {
    pub first: usize,
    pub c: Watch,
    pub start: [f64; 2],
    pub end: [f64; 2],
    /// Total dry, slip, numerical, collected energy and collected impulse.
    pub cost: [f64; 5],
    pub errors: [f64; 2],
    sums: [Sum; 5],
}
impl Log {
    pub fn begin(world: &Circuit) -> Self {
        Self {
            first: 0,
            c: Watch::start(world.instrument(), world.receiver()),
            start: world.totals(),
            end: [0.; 2],
            cost: [0.; 5],
            errors: [0.; 2],
            sums: [Sum::default(); 5],
        }
    }
    pub fn tick(&mut self, i: usize, w: &Circuit, r: &Flow) {
        if r.incident != 0. && self.first == 0 {
            self.first = i
        }
        self.c.add(i, w.instrument(), w.receiver(), r.c);
        let amounts = [
            r.a.dry + r.b.dry + r.c.dry.iter().sum::<f64>(),
            r.a.slip + r.b.slip + r.c.slip,
            r.a.numerical + r.b.numerical + r.c.numerical,
            r.removed,
            r.diverted,
        ];
        for (s, x) in self.sums.iter_mut().zip(amounts) {
            s.add(x)
        }
    }
    pub fn finish(&mut self, w: &Circuit) -> Result<()> {
        self.c.finish(w.instrument())?;
        self.end = w.totals();
        self.cost = self.sums.map(|x| x.get());
        self.errors = [
            self.end[0] + self.cost[..4].iter().sum::<f64>() - self.start[0],
            self.end[1] + self.cost[4] - self.start[1],
        ];
        if !(self.errors[0].abs() < 1e-12 && self.errors[1].abs() < 1e-11) {
            return Err("world budget");
        }
        Ok(())
    }
}
