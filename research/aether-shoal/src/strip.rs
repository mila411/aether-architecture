//! Only the two incoming mechanical characteristics nearest each seam
//! are needed from the adjacent worker. No optical data cross a seam.
use aether_shoal::{light::PILOT, *};
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};

pub const UNIT: f64 = PILOT * PILOT;

type Edge = [f64; 2];
pub type Sides = [Option<Edge>; 2];

pub struct Contact {
    pub outward: [Edge; 2],
    pub bill: Ledger,
    pub received: f64,
    pub light: Vec<[u64; 8]>,
    pub paid: bool,
}
pub fn signed(y: Exit) -> [u64; 8] {
    let [a, b, c, d] = y.through.components();
    let [e, f, g, h] = y.reflected.components();
    [a, b, c, d, e, f, g, h].map(f64::to_bits)
}
fn contact(s: &mut Sheet, input: &[Beam], connected: bool) -> Contact {
    let mut received = 0.;
    let mut light = Vec::new();
    let bill = s.contact(
        |i| input[i],
        |_, e| {
            received += e.through.1.power();
            light.push(signed(e));
        },
    );
    let f = &s.field;
    let n = f.len();
    Contact {
        outward: [[f[0].left, f[1].left], [f[n - 1].right, f[n - 2].right]],
        bill,
        light,
        received,
        paid: connected && received >= UNIT,
    }
}

fn exchange(s: &mut Sheet, [west, east]: Sides) -> Ledger {
    let mut bill = Ledger::default();
    let f = &s.field;
    let n = f.len();
    let cell = |i: usize| Motion {
        right: if i == 0 {
            west.map_or(0., |v| v[0])
        } else {
            f[i - 1].right
        },
        left: if i + 1 == n {
            east.map_or(0., |v| v[0])
        } else {
            f[i + 1].left
        },
    };
    // After streaming, the neighbour on our left contains our own
    // outgoing left component. The reverse applies at the right edge.
    let mut x = match west {
        Some([_, right]) => Motion {
            right,
            left: f[0].left,
        },
        None => {
            bill.escaped += 2. * f[0].left.powi(2) + s.air.spread * cell(0).energy();
            Motion::default()
        }
    };
    let last = match east {
        Some([_, left]) => Motion {
            left,
            right: f[n - 1].right,
        },
        None => {
            bill.escaped += 2. * f[n - 1].right.powi(2) + s.air.spread * cell(n - 1).energy();
            Motion::default()
        }
    };
    let mut y = cell(0);
    let mut next = Vec::with_capacity(n);
    for i in 0..n {
        let z = if i + 1 < n { cell(i + 1) } else { last };
        next.push(s.air.smooth(x, y, z));
        bill.heat += s.air.dissipation(x, y, z);
        x = y;
        y = z;
    }
    s.field = next;
    bill
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid strip exchange")
}
fn number(raw: &[u8]) -> io::Result<f64> {
    let x = f64::from_le_bytes(raw.try_into().map_err(|_| invalid())?);
    if !x.is_finite() || x.abs() > 64. {
        return Err(invalid());
    }
    Ok(x)
}
fn light(raw: &[u8]) -> io::Result<Beam> {
    let back = raw[0];
    if back > 1 {
        return Err(invalid());
    }
    let x = raw[1..]
        .chunks_exact(8)
        .map(number)
        .collect::<io::Result<Vec<_>>>()?;
    Ok(Beam::new(
        Ray::from_components(x.try_into().map_err(|_| invalid())?),
        back != 0,
    ))
}
fn ports(raw: &[u8]) -> io::Result<Sides> {
    let edge = |b: &[u8]| match b[0] {
        0 => Ok(None),
        1 => Ok(Some([number(&b[1..9])?, number(&b[9..17])?])),
        _ => Err(invalid()),
    };
    Ok([edge(&raw[..17])?, edge(&raw[17..])?])
}
fn report(c: &Contact) -> Vec<u8> {
    let mut bytes = vec![u8::from(c.paid)];
    for x in c.outward.into_iter().flatten().chain([
        c.bill.input,
        c.bill.returned,
        c.bill.transmitted,
        c.received,
    ]) {
        bytes.extend(x.to_le_bytes());
    }
    bytes.extend(c.light.iter().flatten().flat_map(|x| x.to_le_bytes()));
    bytes
}
fn diagnostic(l: Ledger, field: &[Motion]) -> Vec<u8> {
    [l.heat, l.escaped]
        .into_iter()
        .chain(field.iter().flat_map(|m| [m.right, m.left]))
        .flat_map(f64::to_le_bytes)
        .collect()
}

/// A child knows its width, terminal connection and local beams.
/// It receives two incoming edge values on each connected side.
pub fn serve(n: usize) -> io::Result<()> {
    if !(3..=321).contains(&n) {
        return Err(invalid());
    }
    let mut s = Sheet::new(n, Medium::default(), Boundary::Open);
    let (mut rx, mut tx) = (io::stdin().lock(), io::stdout().lock());
    let mut beam = vec![0; 1 + 33 * n];
    loop {
        if rx.read(&mut beam[..1])? == 0 {
            return Ok(());
        }
        rx.read_exact(&mut beam[1..])?;
        if beam[0] > 1 {
            return Err(invalid());
        }
        let x = beam[1..]
            .chunks_exact(33)
            .map(light)
            .collect::<io::Result<Vec<_>>>()?;
        let c = contact(&mut s, &x, beam[0] != 0);
        tx.write_all(&report(&c))?;
        tx.flush()?;
        let mut raw = [0; 34];
        rx.read_exact(&mut raw)?;
        let l = exchange(&mut s, ports(&raw)?);
        tx.write_all(&diagnostic(l, &s.field))?;
        tx.flush()?;
    }
}

pub struct Worker {
    pub strip: Sheet,
    child: Option<Child>,
}
fn check(c: &mut Child, msg: &[u8], expected: &[u8]) -> io::Result<Vec<u8>> {
    let tx = c.stdin.as_mut().ok_or_else(invalid)?;
    tx.write_all(msg)?;
    tx.flush()?;
    let mut buf = vec![0; expected.len()];
    c.stdout
        .as_mut()
        .ok_or_else(invalid)?
        .read_exact(&mut buf)?;
    if buf != expected {
        return Err(io::Error::other("worker and local strip disagree"));
    }
    Ok(buf)
}
impl Worker {
    pub fn start(n: usize, native: bool) -> io::Result<Self> {
        let child = if native {
            Some(
                Command::new(std::env::current_exe()?)
                    .arg("--strip")
                    .arg(n.to_string())
                    .env_clear()
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()?,
            )
        } else {
            None
        };
        Ok(Self {
            strip: Sheet::new(n, Medium::default(), Boundary::Open),
            child,
        })
    }
    pub fn illuminate(&mut self, input: &[Beam], connected: bool) -> io::Result<Contact> {
        assert_eq!(input.len(), self.strip.field.len());
        let mut c = contact(&mut self.strip, input, connected);
        if let Some(child) = &mut self.child {
            let mut bytes = Vec::with_capacity(1 + input.len() * 33);
            bytes.push(u8::from(connected));
            for x in input {
                bytes.push(u8::from(x.back));
                bytes.extend(x.ray.components().into_iter().flat_map(f64::to_le_bytes));
            }
            let raw = check(child, &bytes, &report(&c))?;
            c.paid = raw[0] != 0;
            // Route the actual pipe replies. The shadow copy only checks them.
            for (v, b) in c.outward.iter_mut().flatten().zip(raw[1..].chunks_exact(8)) {
                *v = number(b)?;
            }
        }
        Ok(c)
    }
    pub fn advance(&mut self, sides: Sides) -> io::Result<Ledger> {
        let l = exchange(&mut self.strip, sides);
        if let Some(child) = &mut self.child {
            let mut bytes = Vec::with_capacity(34);
            for side in sides {
                bytes.push(u8::from(side.is_some()));
                bytes.extend(
                    side.unwrap_or_default()
                        .into_iter()
                        .flat_map(f64::to_le_bytes),
                );
            }
            check(child, &bytes, &diagnostic(l, &self.strip.field))?;
        }
        Ok(l)
    }
    pub fn close(&mut self) -> io::Result<()> {
        if let Some(mut c) = self.child.take() {
            drop(c.stdin.take());
            if !c.wait()?.success() {
                return Err(io::Error::other("strip failed"));
            }
        }
        Ok(())
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
