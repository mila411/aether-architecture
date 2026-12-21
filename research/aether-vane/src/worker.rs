//! The lab receives a paid effect bit, the emerging fields and a diagnostic
//! record. No diagnostic, node name, fault signal or ticket goes to a child.
use aether_vane::{service::effect, *};
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};

fn encode(x: Front) -> Vec<u8> {
    x.into_iter()
        .flat_map(|r| r.components())
        .flat_map(f64::to_le_bytes)
        .collect()
}
fn decode(bytes: &[u8]) -> Front {
    let mut chunks = bytes.chunks_exact(8);
    std::array::from_fn(|_| {
        Ray::from_components(std::array::from_fn(|_| {
            f64::from_le_bytes(chunks.next().unwrap().try_into().unwrap())
        }))
    })
}

fn report(b: &Vane, y: Passage) -> Vec<u8> {
    let mut record = vec![u8::from(effect(y.light[0]))];
    record.extend(encode(y.light));
    record.extend(y.heat.to_le_bytes());
    for m in b.mouths {
        record.extend(m.q.to_le_bytes());
        record.extend(m.p.to_le_bytes());
        record.extend(m.held.components().into_iter().flat_map(f64::to_le_bytes));
    }
    record
}
const WIDTH: usize = 12 * 8;

pub fn actor() -> io::Result<()> {
    let mut b = Vane::new(1.);
    let (mut input, mut out) = (io::stdin().lock(), io::stdout().lock());
    loop {
        let mut frame = [0; WIDTH];
        if input.read(&mut frame[..1])? == 0 {
            return Ok(());
        }
        input.read_exact(&mut frame[1..])?;
        let x = decode(&frame);
        if !energy(x).is_finite() || energy(x) > 4096. {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "out of range"));
        }
        let y = b.contact(x);
        out.write_all(&report(&b, y))?;
        out.flush()?;
    }
}

pub struct Worker {
    pub body: Vane,
    pub active: bool,
    child: Option<Child>,
}
impl Worker {
    pub fn new(native: bool) -> io::Result<Self> {
        let child = if native {
            Some(
                Command::new(std::env::current_exe()?)
                    .arg("--body")
                    .env_clear()
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()?,
            )
        } else {
            None
        };
        Ok(Self {
            body: Vane::new(1.),
            active: true,
            child,
        })
    }

    pub fn contact(&mut self, x: Front) -> io::Result<(Passage, bool)> {
        assert!(self.active);
        let y = self.body.contact(x);
        if let Some(c) = &mut self.child {
            let pipe = c.stdin.as_mut().unwrap();
            pipe.write_all(&encode(x))?;
            pipe.flush()?;
            let expected = report(&self.body, y);
            let mut frame = vec![0; expected.len()];
            c.stdout.as_mut().unwrap().read_exact(&mut frame)?;
            if frame != expected {
                return Err(io::Error::other(
                    "native motion diverged from the local contact",
                ));
            }
            let light = decode(&frame[1..=WIDTH]);
            return Ok((
                Passage {
                    light,
                    heat: y.heat,
                },
                frame[0] != 0,
            ));
        }
        Ok((y, effect(y.light[0])))
    }
    pub fn finish(&mut self) -> io::Result<()> {
        if let Some(mut c) = self.child.take() {
            drop(c.stdin.take());
            if !c.wait()?.success() {
                return Err(io::Error::other("child exit"));
            }
        }
        self.active = false;
        Ok(())
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

pub fn record(b: &Vane, x: Front, y: Passage) -> Vec<u8> {
    let mut bytes = encode(x);
    bytes.extend(report(b, y));
    bytes
}
