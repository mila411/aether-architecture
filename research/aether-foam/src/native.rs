//! Anonymous, blocking pipes. The parent checks the actual replies against
//! an inline strip. No audit data or action messages enter another child.
use super::{material, Boundary, Event, Material, Motion, Water};
use aether_foam::{Edges, Incoming, Ledger};
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid strip frame")
}
fn number(b: &[u8]) -> io::Result<f64> {
    let x = f64::from_le_bytes(b.try_into().map_err(|_| invalid())?);
    x.is_finite().then_some(x).ok_or_else(invalid)
}
fn bit(b: u8) -> io::Result<bool> {
    match b {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(invalid()),
    }
}
fn triple(raw: &[u8]) -> io::Result<[f64; 3]> {
    Ok([
        number(&raw[..8])?,
        number(&raw[8..16])?,
        number(&raw[16..24])?,
    ])
}
fn port(raw: &[u8]) -> io::Result<Option<[f64; 3]>> {
    if bit(raw[0])? {
        Ok(Some(triple(&raw[1..])?))
    } else {
        Ok(None)
    }
}

pub struct Exit {
    pub edges: Edges,
    pub bill: Ledger,
    pub events: Vec<Event>,
    pub masses: Vec<[f64; 2]>,
}
fn receive(s: &mut Water, input: &[(f64, bool)]) -> Exit {
    let law = s.material;
    let mut events = Vec::with_capacity(input.len());
    let mut masses = Vec::with_capacity(input.len());
    let bill = s.interact(
        |i| {
            let (v, on) = input[i];
            (super::flash(v), on)
        },
        |_, y| {
            let m = law.eject(y).unwrap_or_default();
            masses.push([m.x, m.y]);
            events.push(y);
        },
    );
    Exit {
        edges: s.edges(),
        bill,
        events,
        masses,
    }
}
fn response(out: &Exit) -> Vec<u8> {
    let mut b = Vec::new();
    let l = out.bill;
    for x in out
        .edges
        .left
        .into_iter()
        .chain(out.edges.right)
        .chain(out.masses.iter().flatten().copied())
        .chain([l.input, l.reflected, l.emitted, l.work, l.dump, l.recoil])
    {
        b.extend(x.to_le_bytes());
    }
    for y in &out.events {
        b.push(u8::from(y.active));
        for x in y.reflected.components().into_iter().chain([
            y.light.even,
            y.light.odd,
            y.offer,
            y.work,
            y.recoil,
            y.dump,
        ]) {
            b.extend(x.to_le_bytes());
        }
    }
    b
}
fn snapshot(l: Ledger, field: &[Motion]) -> Vec<u8> {
    [l.heat, l.escape]
        .into_iter()
        .chain(field.iter().flat_map(|m| [m.right, m.left]))
        .flat_map(f64::to_le_bytes)
        .collect()
}

pub fn serve(n: usize, law: Material) -> io::Result<()> {
    if !(3..=321).contains(&n) {
        return Err(invalid());
    }
    let mut s = Water::new(n, law, Boundary::Open);
    let mut rx = io::stdin().lock();
    let mut tx = io::stdout().lock();
    let mut raw = vec![0; 9 * n];
    while rx.read(&mut raw[..1])? != 0 {
        rx.read_exact(&mut raw[1..])?;
        let mut input = Vec::with_capacity(n);
        for q in raw.chunks_exact(9) {
            let amplitude = number(&q[1..])?;
            if amplitude.abs() > 64. {
                return Err(invalid());
            }
            input.push((amplitude, bit(q[0])?));
        }
        tx.write_all(&response(&receive(&mut s, &input)))?;
        tx.flush()?;
        let mut b = [0; 50];
        rx.read_exact(&mut b)?;
        let l = s.advance(Incoming {
            west: port(&b[..25])?,
            east: port(&b[25..])?,
        });
        tx.write_all(&snapshot(l, &s.field))?;
        tx.flush()?;
    }
    Ok(())
}

pub struct Worker {
    pub s: Water,
    child: Option<Child>,
}
fn exchange(child: &mut Child, request: &[u8], expected: &[u8]) -> io::Result<Vec<u8>> {
    let tx = child.stdin.as_mut().ok_or_else(invalid)?;
    tx.write_all(request)?;
    tx.flush()?;
    let mut raw = vec![0; expected.len()];
    child
        .stdout
        .as_mut()
        .ok_or_else(invalid)?
        .read_exact(&mut raw)?;
    if raw != expected {
        return Err(io::Error::other("strip disagreed with inline calculation"));
    }
    Ok(raw)
}
impl Worker {
    pub fn start(n: usize, kind: &str, native: bool) -> io::Result<Self> {
        let s = Water::new(n, material(kind)?, Boundary::Open);
        let child = if native {
            Some(
                Command::new(std::env::current_exe()?)
                    .arg("--strip")
                    .arg(n.to_string())
                    .arg(kind)
                    .env_clear()
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()?,
            )
        } else {
            None
        };
        Ok(Self { s, child })
    }
    pub fn receive(&mut self, input: &[(f64, bool)]) -> io::Result<Exit> {
        assert_eq!(input.len(), self.s.field.len());
        let mut c = receive(&mut self.s, input);
        if let Some(p) = &mut self.child {
            let mut b = Vec::with_capacity(input.len() * 9);
            for (x, on) in input {
                b.push(u8::from(*on));
                b.extend(x.to_le_bytes());
            }
            let raw = exchange(p, &b, &response(&c))?;
            // Only the seam values go back into another calculation.
            c.edges.left = triple(&raw[..24])?;
            c.edges.right = triple(&raw[24..48])?;
            for (m, bytes) in c.masses.iter_mut().flatten().zip(raw[48..].chunks_exact(8)) {
                *m = number(bytes)?;
            }
        }
        Ok(c)
    }
    pub fn advance(&mut self, b: Incoming) -> io::Result<Ledger> {
        let l = self.s.advance(b);
        if let Some(p) = &mut self.child {
            let mut data = Vec::with_capacity(50);
            for side in [b.west, b.east] {
                data.push(u8::from(side.is_some()));
                data.extend(
                    side.unwrap_or_default()
                        .into_iter()
                        .flat_map(f64::to_le_bytes),
                );
            }
            exchange(p, &data, &snapshot(l, &self.s.field))?;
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
