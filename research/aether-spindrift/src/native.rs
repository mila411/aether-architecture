//! A private binary pipe to an identical executable. A worker knows a
//! segment length and a material law. The clock and cuts stay in the parent.
use aether_spindrift::*;
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
pub const RESET: u64 = 1;
pub const LIGHT: u64 = 2;
pub const FLY: u64 = 3;
pub const LAND: u64 = 4;
const MAX: usize = 8192;
fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid strip frame")
}
fn send(out: &mut impl Write, a: &[u64]) -> io::Result<()> {
    if a.len() > MAX {
        return Err(bad());
    }
    let mut bytes = Vec::with_capacity((1 + a.len()) * 8);
    bytes.extend((a.len() as u64).to_le_bytes());
    for x in a {
        bytes.extend(x.to_le_bytes())
    }
    out.write_all(&bytes)?;
    out.flush()
}
fn receive(input: &mut impl Read) -> io::Result<Vec<u64>> {
    let mut len = [0; 8];
    input.read_exact(&mut len)?;
    let n = u64::from_le_bytes(len);
    if n > MAX as u64 {
        return Err(bad());
    }
    let mut b = vec![0; n as usize * 8];
    input.read_exact(&mut b)?;
    Ok(b.chunks_exact(8)
        .map(|y| u64::from_le_bytes(y.try_into().unwrap()))
        .collect())
}

pub fn event(y: Event) -> [u64; 11] {
    let [a, b, c, d] = y.reflected.components().map(f64::to_bits);
    [
        a,
        b,
        c,
        d,
        y.light.even.to_bits(),
        y.light.odd.to_bits(),
        y.offer.to_bits(),
        y.work.to_bits(),
        y.dump.to_bits(),
        y.recoil.to_bits(),
        u64::from(y.active),
    ]
}
pub fn contact(a: Impact) -> [u64; 8] {
    [
        a.amount,
        a.incident.to_bits(),
        a.prior.right.to_bits(),
        a.prior.left.to_bits(),
        a.after.right.to_bits(),
        a.after.left.to_bits(),
        a.heat.to_bits(),
        a.gain().to_bits(),
    ]
}
pub fn physical(s: &Sheet, start: usize, end: usize) -> Vec<u64> {
    let mut out = Vec::new();
    for x in &s.sites[start..end] {
        out.extend([
            x.loose,
            x.heat.to_bits(),
            x.motion.right.to_bits(),
            x.motion.left.to_bits(),
        ]);
    }
    for p in &s.stream[start * RESOLUTION..end * RESOLUTION] {
        out.extend([p.right, p.left])
    }
    out
}
pub fn init(s: &Sheet, start: usize, end: usize) -> Vec<u64> {
    let law = s.law();
    // The pipe carries only the parameters varied by the native bench.
    // Reject other optical materials instead of silently resetting them.
    assert_eq!(
        law.foam,
        Material {
            spread: law.foam.spread,
            ..Law::default().foam
        }
    );
    let (kind, z) = match law.capture {
        Capture::Mix(x) => (0, x),
        Capture::Matched(x) => (1, x),
        Capture::Pass => (2, 0.),
    };
    let mut cmd = vec![
        RESET,
        (end - start) as u64,
        law.hops as u64,
        law.foam.spread.to_bits(),
        kind,
        z.to_bits(),
    ];
    cmd.extend(physical(s, start, end));
    cmd
}
#[derive(Default)]
pub struct Strip {
    field: Option<Sheet>,
    deposit: Vec<u64>,
    spill: u64,
    phase: usize,
}
impl Strip {
    fn reset(&mut self, args: &[u64]) -> io::Result<()> {
        let [size, hops, spread, kind, sine, data @ ..] = args else {
            return Err(bad());
        };
        if !(3..=128).contains(size)
            || !(1..=8).contains(hops)
            || data.len() != 12 * (*size as usize)
        {
            return Err(bad());
        }
        let z = f64::from_bits(*sine);
        let d = f64::from_bits(*spread);
        if !(0.0..=0.5).contains(&d) || !(-1.0..=1.0).contains(&z) {
            return Err(bad());
        }
        let mut law = Law {
            hops: *hops as usize,
            capture: match kind {
                0 => Capture::Mix(z),
                1 => Capture::Matched(z),
                2 => Capture::Pass,
                _ => return Err(bad()),
            },
            ..Law::default()
        };
        law.foam.spread = d;
        let n = *size as usize;
        let mut s = Sheet::new(n, law, 0);
        for (x, a) in s.sites.iter_mut().zip(data.chunks_exact(4)) {
            x.loose = a[0];
            x.heat = f64::from_bits(a[1]);
            x.motion.right = f64::from_bits(a[2]);
            x.motion.left = f64::from_bits(a[3]);
        }
        for (p, a) in s.stream.iter_mut().zip(data[4 * n..].chunks_exact(2)) {
            p.right = a[0];
            p.left = a[1];
        }
        self.deposit = vec![0; n];
        self.field = Some(s);
        Ok(())
    }
    pub fn reply(&mut self, msg: &[u64]) -> io::Result<Vec<u64>> {
        let (&kind, args) = msg.split_first().ok_or_else(bad)?;
        if kind == RESET && self.phase == 0 {
            self.reset(args)?;
            return Ok(Vec::new());
        }
        let s = self.field.as_mut().ok_or_else(bad)?;
        let n = s.sites.len();
        let total = s.law().hops;
        let mut out = Vec::new();
        match kind {
            LIGHT if self.phase == 0 && args.len() == 6 * n => {
                out.resize(9, 0);
                s.illuminate(
                    |i| {
                        let x = &args[i * 6..];
                        (
                            Beam::new(
                                Ray::from_components(std::array::from_fn(|j| f64::from_bits(x[j]))),
                                x[4] != 0,
                            ),
                            x[5] != 0,
                        )
                    },
                    |_, e| out.extend(event(e)),
                );
                let waves = s.wave_edges();
                out[3..6].copy_from_slice(&waves.west.map(f64::to_bits));
                out[6..9].copy_from_slice(&waves.east.map(f64::to_bits));
                self.deposit.fill(0);
                self.spill = 0;
            }
            FLY if (1..=total).contains(&self.phase)
                && args.len() == if self.phase == 1 { 8 } else { 2 } =>
            {
                if self.phase == 1 {
                    s.waves(Seam {
                        west: std::array::from_fn(|j| f64::from_bits(args[2 + j])),
                        east: std::array::from_fn(|j| f64::from_bits(args[5 + j])),
                    });
                }
                self.spill += s.fly(
                    Seam {
                        west: args[0],
                        east: args[1],
                    },
                    &mut self.deposit,
                );
                out.resize(3, 0);
            }
            LAND if self.phase == total + 1 && args.len() == 1 => {
                self.deposit[0] += args[0];
                let law = s.law();
                for (x, &a) in s.sites.iter_mut().zip(&self.deposit) {
                    out.extend(contact(x.settle(law, a)))
                }
                out.extend(physical(s, 0, n));
                self.phase = 0;
                return Ok(out);
            }
            _ => return Err(bad()),
        }
        let f = s.particle_edges();
        out[..3].copy_from_slice(&[f.west, f.east, self.spill]);
        self.phase += 1;
        Ok(out)
    }
}

pub fn worker() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    let mut strip = Strip::default();
    loop {
        let a = receive(&mut input)?;
        if a.is_empty() {
            return Ok(());
        }
        send(&mut out, &strip.reply(&a)?)?;
    }
}

pub enum Actor {
    Local(Strip),
    Pipe(Option<Child>),
}
impl Actor {
    pub fn start(native: bool) -> io::Result<Self> {
        if !native {
            return Ok(Self::Local(Strip::default()));
        }
        let p = Command::new(std::env::current_exe()?)
            .arg("__strip")
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        Ok(Self::Pipe(Some(p)))
    }
    pub fn ask(&mut self, msg: &[u64]) -> io::Result<Vec<u64>> {
        match self {
            Self::Local(s) => s.reply(msg),
            Self::Pipe(Some(p)) => {
                send(p.stdin.as_mut().ok_or_else(bad)?, msg)?;
                receive(p.stdout.as_mut().ok_or_else(bad)?)
            }
            Self::Pipe(None) => Err(bad()),
        }
    }
    pub fn finish(&mut self) -> io::Result<()> {
        if let Self::Pipe(slot @ Some(_)) = self {
            send(slot.as_mut().unwrap().stdin.as_mut().ok_or_else(bad)?, &[])?;
            let status = slot.as_mut().unwrap().wait()?;
            *slot = None;
            if !status.success() {
                return Err(bad());
            }
        }
        Ok(())
    }
}
impl Drop for Actor {
    fn drop(&mut self) {
        if let Self::Pipe(Some(p)) = self {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}
