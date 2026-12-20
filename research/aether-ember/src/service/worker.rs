//! The application command and the two light samples are distinct frames.
//! The children never receive a lab clock or a fault label.
use aether_ember::{
    device::{matched, sleeper, Witness, LIT},
    Emitter,
};
use std::{
    collections::BTreeSet,
    io::{self, Read, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

type Fallible<T> = Result<T, String>;

#[derive(Default)]
struct Turns {
    seen: bool,
    quiet: u32,
    peak: f64,
    old: f64,
}
impl Turns {
    fn read(&mut self, peer: f64, local: f64) -> bool {
        if peer.powi(2) > 1e-7 {
            self.seen = true;
            self.quiet = 0;
        } else if self.seen && self.old <= 0. && local > 0. && self.peak > 1e-7 {
            self.quiet = self.quiet.saturating_add(1);
        }
        if self.old <= 0. && local > 0. {
            self.peak = 0.;
        }
        self.old = local;
        self.peak = self.peak.max(local * local);
        self.quiet >= 3
    }
}

struct Node {
    body: Emitter,
    witness: Option<Witness>,
    turns: Turns,
    gates: [bool; 2],
    debits: [BTreeSet<u64>; 2],
    enabled: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Reply {
    pub exchange: f64,
    pub free: f64,
    pub load: f64,
    pub glow: f64,
    pub exported: f64,
    pub stored: f64,
    pub flags: u64,
    pub quiet: u64,
    pub reserve: f64,
}
impl Reply {
    pub fn bits(self) -> [u64; 9] {
        [
            self.exchange.to_bits(),
            self.free.to_bits(),
            self.load.to_bits(),
            self.glow.to_bits(),
            self.exported.to_bits(),
            self.stored.to_bits(),
            self.flags,
            self.quiet,
            self.reserve.to_bits(),
        ]
    }
    fn from_bits(b: [u64; 9]) -> Self {
        Self {
            exchange: f64::from_bits(b[0]),
            free: f64::from_bits(b[1]),
            load: f64::from_bits(b[2]),
            glow: f64::from_bits(b[3]),
            exported: f64::from_bits(b[4]),
            stored: f64::from_bits(b[5]),
            flags: b[6],
            quiet: b[7],
            reserve: f64::from_bits(b[8]),
        }
    }
}
const STEP: u64 = 1;
const CLAIM: u64 = 2;
const AVAILABLE: u64 = 3;
const READY: u64 = 4;
const DONE: u64 = 5;
const YES: u64 = 1;
const AGAIN: u64 = 2;

impl Node {
    fn new(site: usize, fuel: f64, still: bool) -> Fallible<Self> {
        let mut s = *matched(fuel).sources.get(site).ok_or("unknown site")?;
        if still {
            s.kick = 0.;
        }
        Ok(Self {
            body: Emitter::new(s)?,
            witness: if site == 1 {
                Some(Witness::new(sleeper())?)
            } else {
                None
            },
            turns: Turns::default(),
            gates: [site == 0; 2],
            debits: Default::default(),
            enabled: true,
        })
    }
    fn stored(&self) -> f64 {
        self.body.stored() + self.witness.as_ref().map_or(0., Witness::stored)
    }
    fn handle(&mut self, [op, a, b]: [u64; 3]) -> Fallible<Reply> {
        let mut res = Reply::default();
        match op {
            READY => {}
            AVAILABLE => self.enabled = a != 0,
            STEP => {
                let incident = f64::from_bits(a);
                let y = self.body.step(incident)?;
                res.free = y.free;
                res.exchange = y.exchange;
                res.exported = y.cooled;
                if let Some(w) = &mut self.witness {
                    let z = w.step(f64::from_bits(b))?;
                    res.glow = z.field;
                    res.reserve = w.fuel();
                    res.load = z.load;
                    res.exported += z.exported;
                    self.gates = [self.turns.read(incident, y.free), z.load >= LIT];
                } else if b != 0 {
                    return Err("unexpected plate at primary".into());
                }
                res.flags = u64::from(self.gates[0]) + 2 * u64::from(self.gates[1]);
                res.quiet = self.turns.quiet.into();
            }
            CLAIM => {
                for i in 0..2 {
                    if self.gates[i] && self.enabled {
                        let code = if self.debits[i].insert(a) { YES } else { AGAIN };
                        res.flags |= code << (2 * i);
                    }
                }
            }
            _ => return Err("unknown worker frame".into()),
        }
        res.stored = self.stored();
        Ok(res)
    }
}

fn send(w: &mut impl Write, frame: &[u64]) -> Fallible<()> {
    let mut bytes = [0; 72];
    for (v, dst) in frame.iter().zip(bytes.chunks_exact_mut(8)) {
        dst.copy_from_slice(&v.to_le_bytes());
    }
    w.write_all(&bytes[..8 * frame.len()])
        .and_then(|_| w.flush())
        .map_err(|e| e.to_string())
}
fn receive<const N: usize>(r: &mut impl Read) -> Fallible<[u64; N]> {
    let mut bytes = [0; 72];
    r.read_exact(&mut bytes[..N * 8])
        .map_err(|e| e.to_string())?;
    Ok(std::array::from_fn(|i| {
        u64::from_le_bytes(bytes[8 * i..8 * i + 8].try_into().unwrap())
    }))
}

pub(super) fn serve(site: usize, fuel: f64, still: bool) -> Fallible<()> {
    let mut node = Node::new(site, fuel, still)?;
    let mut src = io::stdin().lock();
    let mut dst = io::BufWriter::new(io::stdout().lock());
    loop {
        let command = receive(&mut src)?;
        if command[0] == DONE {
            return Ok(());
        }
        send(&mut dst, &node.handle(command)?.bits())?;
    }
}

struct Wire {
    child: Child,
    input: ChildStdin,
    output: ChildStdout,
}
impl Drop for Wire {
    fn drop(&mut self) {
        // Any I/O or assertion failure in the lab must also reap its children.
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

pub(super) struct Station {
    local: Option<Node>,
    remote: Option<Wire>,
    pub stock: f64,
}
impl Station {
    pub fn launch(site: usize, fuel: f64, native: bool, still: bool) -> Fallible<Self> {
        let mut s = Self {
            local: None,
            remote: None,
            stock: 0.,
        };
        if native {
            let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                .args([
                    "worker",
                    &site.to_string(),
                    &fuel.to_string(),
                    &still.to_string(),
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| e.to_string())?;
            s.remote = Some(Wire {
                input: child.stdin.take().unwrap(),
                output: child.stdout.take().unwrap(),
                child,
            });
        } else {
            s.local = Some(Node::new(site, fuel, still)?);
        }
        s.ask([READY, 0, 0])?;
        Ok(s)
    }
    fn ask(&mut self, cmd: [u64; 3]) -> Fallible<Reply> {
        let result = if let Some(w) = &mut self.remote {
            send(&mut w.input, &cmd)?;
            Reply::from_bits(receive(&mut w.output)?)
        } else {
            self.local.as_mut().ok_or("station absent")?.handle(cmd)?
        };
        self.stock = result.stored;
        Ok(result)
    }
    pub fn step(&mut self, x: f64, plate: f64) -> Fallible<Reply> {
        self.ask([STEP, x.to_bits(), plate.to_bits()])
    }
    pub fn available(&mut self, b: bool) -> Fallible<()> {
        self.ask([AVAILABLE, u64::from(b), 0])?;
        Ok(())
    }
    pub fn claim(&mut self, ticket: u64) -> Fallible<[bool; 2]> {
        let first = self.ask([CLAIM, ticket, 0])?.flags;
        let retry = self.ask([CLAIM, ticket, 0])?.flags;
        if first & 0b1010 != 0 || retry != first * AGAIN {
            return Err("non-idempotent claim".into());
        }
        Ok([first & 1 != 0, first & 4 != 0])
    }
    pub fn finish(&mut self, kill: bool) -> Fallible<()> {
        if let Some(mut w) = self.remote.take() {
            if kill {
                w.child.kill().map_err(|e| e.to_string())?;
            } else {
                send(&mut w.input, &[DONE, 0, 0])?;
            }
            let status = w.child.wait().map_err(|e| e.to_string())?;
            if status.success() == kill {
                return Err("unexpected worker status".into());
            }
        }
        self.local = None;
        self.stock = 0.;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Turns;
    #[test]
    fn a_clock_that_dies_cannot_count_absence() {
        let mut t = Turns::default();
        for _ in 0..5 {
            assert!(!t.read(0., -1.));
            assert!(!t.read(0., 1.));
        }
        assert!(!t.read(0.1, -1.));
        for _ in 0..4096 {
            assert!(!t.read(0., 0.));
        }
        for n in 1..=3 {
            assert!(!t.read(0., -0.1));
            assert_eq!(t.read(0., 0.1), n == 3);
        }
        assert!(!t.read(0.1, 0.));
    }
}
