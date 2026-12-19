//! Anonymous, local, full-duplex socket pairs. No ports, filesystem
//! rendezvous, broker or external connection. The three inherited file
//! descriptors are the two neighbours and the setup/result channel.
//! Only a trusted parent creates the worker endpoints.
use super::{assemble, Aperture, Event, Face, Log, Outcome, Plan, Reading, Sea, Strip};
use crate::{motion, Axes, Law, Shear};
use std::io::{self, Error, Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn line(s: UnixStream) -> Stdio {
    Stdio::from(OwnedFd::from(s))
}
fn channel(fd: impl AsFd) -> io::Result<UnixStream> {
    let s = UnixStream::from(fd.as_fd().try_clone_to_owned()?);
    s.set_read_timeout(Some(Duration::from_secs(30)))?;
    s.set_write_timeout(Some(Duration::from_secs(30)))?;
    Ok(s)
}

fn send(s: &mut UnixStream, values: impl IntoIterator<Item = u64>) -> io::Result<()> {
    let mut bytes = Vec::new();
    for v in values {
        bytes.extend(v.to_le_bytes());
    }
    s.write_all(&bytes)
}

fn get(s: &mut UnixStream) -> io::Result<u64> {
    let mut b = [0; 8];
    s.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}
fn size(s: &mut UnixStream) -> io::Result<usize> {
    usize::try_from(get(s)?).map_err(Error::other)
}
fn scalar(s: &mut UnixStream) -> io::Result<f64> {
    Ok(f64::from_bits(get(s)?))
}

fn input(s: &mut UnixStream, w: &Sea, p: Plan, id: usize) -> io::Result<()> {
    let r = p.rows(id, w.ny);
    let k = w.law;
    s.write_all(b"STRIP003")?;
    send(
        s,
        [
            id as u64,
            p.strips as u64,
            p.span.to_bits(),
            p.max_step.to_bits(),
            p.seed,
            p.variable as u64,
            p.flight as u64,
            p.aperture as u64,
            p.delay as u64,
            w.nx as u64,
            r.len() as u64,
            w.h.to_bits(),
        ],
    )?;
    send(
        s,
        [
            k.elastic,
            k.light,
            k.depth,
            k.outside,
            k.inside,
            k.coupling,
            k.opacity,
            k.skew,
            k.drag,
            k.axial_loss,
            k.optical_loss,
        ]
        .map(f64::to_bits),
    )?;
    if let Some(shear) = k.shear {
        let mode = match shear.axes {
            Axes::Light => 1,
            Axes::Surface => 2,
            Axes::All => 3,
            Axes::Split => 4,
        };
        send(
            s,
            [
                mode,
                shear.density.to_bits(),
                shear.rigidity.to_bits(),
                shear.tau.to_bits(),
                shear.thinning.unwrap_or(0.).to_bits(),
            ],
        )?;
    } else {
        send(s, [0])?;
    }
    s.write_all(&w.encode_range(r.start * w.nx..r.end * w.nx))
}

fn state(s: &mut UnixStream, nx: usize, ny: usize, h: f64, law: Law) -> io::Result<Sea> {
    let size = nx
        .checked_mul(ny)
        .filter(|&n| n <= 1_048_576)
        .ok_or(Error::other("invalid slab size"))?;
    let mut bytes = vec![0; size * law.sample_bytes()];
    s.read_exact(&mut bytes)?;
    Sea::thaw([nx, ny], h, law, &bytes).map_err(Error::other)
}

fn begin(s: &mut UnixStream) -> io::Result<Option<Strip>> {
    let mut marker = [0; 8];
    s.read_exact(&mut marker)?;
    if &marker == b"STRIPEND" {
        return Ok(None);
    }
    if &marker != b"STRIP003" {
        return Err(Error::other("invalid strip protocol"));
    }
    let id = size(s)?;
    let plan = Plan {
        strips: size(s)?,
        span: scalar(s)?,
        max_step: scalar(s)?,
        seed: get(s)?,
        variable: get(s)? != 0,
        flight: get(s)? != 0,
        aperture: match get(s)? {
            0 => Aperture::Closed,
            1 => Aperture::Single,
            2 => Aperture::Pair,
            _ => return Err(Error::other("unknown aperture")),
        },
        delay: get(s)? != 0,
    };
    if !(2..=8).contains(&plan.strips)
        || id >= plan.strips
        || !(1.0..=100_000.).contains(&(plan.span / plan.max_step))
    {
        return Err(Error::other("invalid strip"));
    }
    let (nx, ny, h) = (size(s)?, size(s)?, scalar(s)?);
    let law = Law {
        elastic: scalar(s)?,
        light: scalar(s)?,
        depth: scalar(s)?,
        outside: scalar(s)?,
        inside: scalar(s)?,
        coupling: scalar(s)?,
        opacity: scalar(s)?,
        skew: scalar(s)?,
        drag: scalar(s)?,
        axial_loss: scalar(s)?,
        optical_loss: scalar(s)?,
        shear: match get(s)? {
            0 => None,
            code => {
                let axes = match code {
                    1 => Axes::Light,
                    2 => Axes::Surface,
                    3 => Axes::All,
                    4 => Axes::Split,
                    _ => return Err(Error::other("unknown relaxing shear")),
                };
                let (density, rigidity, tau, strain) =
                    (scalar(s)?, scalar(s)?, scalar(s)?, scalar(s)?);
                Some(Shear {
                    density,
                    rigidity,
                    tau,
                    axes,
                    thinning: (strain != 0.).then_some(strain),
                })
            }
        },
    };
    law.validate().map_err(Error::other)?;
    motion::check_step(law, h, plan.max_step).map_err(Error::other)?;
    Ok(Some(Strip::new(id, plan, state(s, nx, ny, h, law)?)))
}

fn encounter(
    port: &mut UnixStream,
    e: Event,
    high: bool,
    ours: &[Face],
    bulk: usize,
    material: Option<Shear>,
) -> io::Result<(Vec<Face>, usize)> {
    let active = material.map_or(0..0, |s| s.axes.active());
    let tag = [
        e.key as u64,
        e.number as u64,
        e.time.to_bits(),
        e.dt.to_bits(),
    ];
    let write = |edge: &mut UnixStream| {
        send(
            edge,
            tag.into_iter()
                .chain([bulk as u64])
                .chain(ours.iter().flat_map(|f| {
                    let extra = if high { active.clone() } else { 0..0 };
                    f.n.iter().chain(&f.natural[extra]).map(|x| x.to_bits())
                })),
        )
    };
    // One end writes first, regardless of buffer size.
    if high {
        write(port)?;
    }
    for expected in tag {
        if expected != get(port)? {
            return Err(Error::other("seam time mismatch"));
        }
    }
    let count = size(port)?;
    let incoming = if high { 0..0 } else { active.clone() };
    let width = 40 + 8 * incoming.len();
    let mut bytes = vec![0; ours.len() * width];
    port.read_exact(&mut bytes)?;
    if !high {
        write(port)?;
    }
    let peer = bytes
        .chunks_exact(width)
        .map(|point| {
            let mut raw = point.chunks_exact(8);
            let mut next = || f64::from_le_bytes(raw.next().unwrap().try_into().unwrap());
            let n = std::array::from_fn(|_| next());
            let mut natural = [0.; 5];
            for x in &mut natural[incoming.clone()] {
                *x = next();
            }
            Face { n, natural }
        })
        .collect();
    Ok((peer, count))
}

/// The child keeps the two links across intervals. Each interval
/// starts from scratch, with no state inherited from the last one.
pub fn worker() -> io::Result<()> {
    let mut low = channel(io::stdin())?;
    let mut control = channel(io::stdout())?;
    let mut high = channel(io::stderr())?;
    while let Some(a) = begin(&mut control)? {
        interval(a, &mut low, &mut control, &mut high)?;
    }
    Ok(())
}
fn interval(
    mut a: Strip,
    low: &mut UnixStream,
    control: &mut UnixStream,
    high: &mut UnixStream,
) -> io::Result<()> {
    while let Some(e) = a.next() {
        if e.key == a.id {
            a.interior(e).map_err(Error::other)?;
            continue;
        }
        let ours = a.face(e);
        let right = a.right(e);
        if a.plan.delay && a.id == 0 && right && e.number.is_multiple_of(17) {
            std::thread::sleep(Duration::from_micros(700));
        }
        let side = if right { &mut *high } else { &mut *low };
        let (other, k) = encounter(side, e, right, &ours, a.log.bulk, a.local.law.shear)?;
        a.join(e, &other, k).map_err(Error::other)?;
    }
    let (w, l) = a.finish().map_err(Error::other)?;
    control.write_all(&w.freeze())?;
    send(
        control,
        [
            l.bulk as u64,
            l.faces as u64,
            l.gap as u64,
            l.short.to_bits(),
            l.long.to_bits(),
            l.heat.to_bits(),
            l.lost as u64,
            l.readings.len() as u64,
        ],
    )?;
    send(
        control,
        l.readings
            .into_iter()
            .flat_map(|s| [s.clock[0], s.clock[1], s.tilt, s.light].map(f64::to_bits)),
    )
}

fn collect(s: &mut UnixStream, w: &Sea, p: Plan, i: usize) -> io::Result<(Sea, Log)> {
    let part = state(s, w.nx, p.rows(i, w.ny).len(), w.h, w.law)?;
    let mut l = Log {
        bulk: size(s)?,
        faces: size(s)?,
        gap: size(s)?,
        short: scalar(s)?,
        long: scalar(s)?,
        heat: scalar(s)?,
        lost: get(s)? != 0,
        readings: Vec::new(),
    };
    let samples = size(s)?;
    if !(l.heat.is_finite()
        && l.short > 0.
        && l.long <= p.max_step * (1. + 1e-8)
        && l.bulk <= 300_000)
        || (p.aperture == Aperture::Closed && l.lost)
        || (p.aperture == Aperture::Pair && !samples.is_multiple_of(2))
        || samples
            > if l.lost {
                0
            } else {
                l.bulk * (p.aperture as usize)
            }
    {
        return Err(Error::other("invalid worker report"));
    }
    for _ in 0..samples {
        l.readings.push(Reading {
            clock: [scalar(s)?, scalar(s)?],
            tilt: scalar(s)?,
            light: scalar(s)?,
        });
    }
    Ok((part, l))
}

struct Workers(Vec<Child>);
impl Drop for Workers {
    fn drop(&mut self) {
        for c in &mut self.0 {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

/// Persistent, local peer processes. Each call still transfers a
/// complete optical state because the parent advances the support
/// between calls. A failed transfer invalidates the team.
pub struct Team {
    controls: Vec<UnixStream>,
    children: Workers,
    ready: bool,
}
impl Team {
    /// The executable must route the private `__strip` entry point
    /// to [worker]. Dropping a team also reaps partially started peers.
    pub fn start(strips: usize, exe: &Path) -> io::Result<Self> {
        if !(2..=8).contains(&strips) {
            return Err(Error::other("invalid team size"));
        }
        let links = (0..strips)
            .map(|_| UnixStream::pair())
            .collect::<io::Result<Vec<_>>>()?;
        let mut controls = Vec::new();
        let mut children = Workers(Vec::new());
        for i in 0..strips {
            let (client, child) = UnixStream::pair()?;
            client.set_read_timeout(Some(Duration::from_secs(30)))?;
            client.set_write_timeout(Some(Duration::from_secs(30)))?;
            let left = links[(i + strips - 1) % strips].1.try_clone()?;
            let right = links[i].0.try_clone()?;
            let proc = Command::new(exe)
                .arg("__strip")
                .stdin(line(left))
                .stdout(line(child))
                .stderr(line(right))
                .spawn()?;
            children.0.push(proc);
            controls.push(client);
        }
        Ok(Self {
            controls,
            children,
            ready: true,
        })
    }
    pub fn strips(&self) -> usize {
        self.controls.len()
    }

    /// Start a new interval. Validate all inputs before writing to a
    /// control socket. Input is immutable even on a failed exchange.
    pub fn run(&mut self, w: &Sea, p: Plan) -> io::Result<Outcome> {
        p.check(w).map_err(Error::other)?;
        if !self.ready || self.strips() != p.strips {
            return Err(Error::other("mismatched or failed team"));
        }
        self.ready = false;
        for (i, s) in self.controls.iter_mut().enumerate() {
            input(s, w, p, i)?;
        }
        let mut parts = Vec::new();
        for (i, s) in self.controls.iter_mut().enumerate() {
            parts.push(collect(s, w, p, i)?);
        }
        let result = assemble(w, parts).map_err(Error::other)?;
        self.ready = true;
        Ok(result)
    }
    /// End the worker protocol and check each exit code. On an early
    /// return the worker guard always closes and reaps the children.
    pub fn finish(mut self) -> io::Result<()> {
        if !self.ready {
            return Err(Error::other("failed team"));
        }
        for s in &mut self.controls {
            s.write_all(b"STRIPEND")?;
        }
        for proc in &mut self.children.0 {
            if !proc.wait()?.success() {
                return Err(Error::other("a strip failed"));
            }
        }
        self.children.0.clear();
        Ok(())
    }
}

/// One independent interval, with the same protocol as [Team].
pub fn distributed(w: &Sea, p: Plan, exe: &Path) -> io::Result<Outcome> {
    p.check(w).map_err(Error::other)?;
    let mut team = Team::start(p.strips, exe)?;
    let out = team.run(w, p)?;
    team.finish()?;
    Ok(out)
}
