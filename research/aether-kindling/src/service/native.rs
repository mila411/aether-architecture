//! Private same-binary pipe. Frames are fixed size and sent in little endian.
//! The experiment owns each child and never forwards EOF to another worker.
use super::worker::*;
use aether_kindling::{optics::relay, Field, Law, N};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid observation frame")
}

fn put<const M: usize>(w: &mut impl Write, words: [u64; M]) -> io::Result<()> {
    for x in words {
        w.write_all(&x.to_le_bytes())?;
    }
    w.flush()
}
fn get<const M: usize>(r: &mut impl Read) -> io::Result<[u64; M]> {
    let mut words = [0; M];
    for x in &mut words {
        let mut bytes = [0; 8];
        r.read_exact(&mut bytes)?;
        *x = u64::from_le_bytes(bytes);
    }
    Ok(words)
}

pub fn serve() -> io::Result<()> {
    let mut r = io::stdin().lock();
    let mut w = BufWriter::new(io::stdout().lock());
    let mut worker = match get::<1>(&mut r)?[0] {
        0 => Worker::new(Law::default()),
        1 => Worker::new(relay()),
        2 => {
            let [f, p, b] = get(&mut r)?;
            let c = Coupling {
                fraction: f64::from_bits(f),
                price: f64::from_bits(p),
                recycle: b == 1,
            };
            if !c.valid() || b > 1 {
                return Err(invalid());
            }
            Worker::coupled(c)
        }
        _ => return Err(invalid()),
    };
    loop {
        let [op] = get(&mut r)?;
        match op {
            0 => return Ok(()),
            1 => {
                let input = get::<N>(&mut r)?.map(f64::from_bits);
                put(&mut w, worker.expose(&input).words())?;
            }
            2 => {
                let [key] = get(&mut r)?;
                if !(1..=1024).contains(&key) {
                    return Err(invalid());
                }
                let result = worker.offer(key as u32);
                let flag = match result.state {
                    Status::Empty => 1,
                    Status::Insert => 2,
                    Status::Cached => 3,
                    _ => return Err(invalid()),
                };
                put(&mut w, [flag, result.ordinal as u64, result.result])?;
            }
            _ => return Err(invalid()),
        }
    }
}

pub struct Pipe {
    child: Child,
    tx: BufWriter<ChildStdin>,
    rx: BufReader<ChildStdout>,
    reaped: bool,
}

impl Pipe {
    pub fn spawn(first: bool) -> io::Result<Self> {
        Self::configured(first, None)
    }
    pub fn configured(first: bool, c: Option<Coupling>) -> io::Result<Self> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg("--material")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let tx = BufWriter::new(child.stdin.take().expect("piped"));
        let rx = BufReader::new(child.stdout.take().expect("piped"));
        let mut p = Self {
            child,
            tx,
            rx,
            reaped: false,
        };
        if let Some(c) = c {
            put(
                &mut p.tx,
                [
                    2,
                    c.fraction.to_bits(),
                    c.price.to_bits(),
                    u64::from(c.recycle),
                ],
            )?;
        } else {
            put(&mut p.tx, [u64::from(!first)])?;
        }
        Ok(p)
    }
    pub fn expose(&mut self, a: &Field) -> io::Result<View> {
        self.tx.write_all(&1u64.to_le_bytes())?;
        put(&mut self.tx, a.map(f64::to_bits))?;
        Ok(View::parse(get(&mut self.rx)?))
    }
    pub fn offer(&mut self, key: u32) -> io::Result<Reply> {
        put(&mut self.tx, [2, key as u64])?;
        let [state, n, v] = get(&mut self.rx)?;
        Ok(Reply {
            state: match state {
                1 => Status::Empty,
                2 => Status::Insert,
                3 => Status::Cached,
                _ => return Err(invalid()),
            },
            ordinal: n.try_into().map_err(|_| invalid())?,
            result: v,
        })
    }
    pub fn finish(&mut self, kill: bool) -> io::Result<()> {
        if kill {
            self.child.kill()?;
        } else {
            put(&mut self.tx, [0])?;
        }
        let status = self.child.wait()?;
        self.reaped = true;
        if status.success() == kill {
            return Err(io::Error::other("unexpected worker exit"));
        }
        Ok(())
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
