//! Only a fixed array of 480 ternary pixels travels between workers.
//! The lab sees a second, separate stream of receipts from the sender.
use super::*;
use std::{
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
};

fn encode(front: Front) -> [u8; N] {
    front.map(|v| (v + 1) as u8)
}
fn decode(data: [u8; N]) -> Front {
    data.map(|v| {
        assert!(v <= 2);
        v as i8 - 1
    })
}

pub(super) fn source() -> io::Result<()> {
    let (mut input, mut output) = (io::stdin().lock(), io::stdout().lock());
    let mut data = [0; 8];
    input.read_exact(&mut data)?;
    let mut worker = old(std::array::from_fn(|i| Entry {
        key: data[i * 2],
        value: data[i * 2 + 1],
    }));
    let mask = u16::from_le_bytes([data[6], data[7]]);
    let sealed = worker.book.encode().unwrap();
    let mut cursor = 0;
    output.write_all(&audit(&worker))?;
    loop {
        output.flush()?;
        let mut op = [0];
        input.read_exact(&mut op)?;
        match op[0] {
            1 if cursor < FRAME => {
                output.write_all(&encode(worker.emit(sealed[cursor], mask)))?;
                cursor += 1;
            }
            2 if cursor == FRAME => fourth(&mut worker),
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        }
        output.write_all(&audit(&worker))?;
    }
}

pub(super) fn reader() -> io::Result<()> {
    let mut light = [NOTHING; LENGTH];
    let mut input = io::stdin().lock();
    for front in &mut light {
        let mut data = [0; N];
        input.read_exact(&mut data)?;
        *front = decode(data);
    }
    // Do not wait for EOF, a termination event, or a receipt.
    let record = interpret(&light);
    io::stdout().lock().write_all(&record.log)
}

/// Always reap only the child we just started, even after a failed check.
pub(super) struct Peer(Child);
impl Drop for Peer {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

impl Peer {
    fn start(which: &str) -> io::Result<Self> {
        Ok(Self(
            Command::new(std::env::current_exe()?)
                .arg(which)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?,
        ))
    }
    fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        let input = self.0.stdin.as_mut().unwrap();
        input.write_all(bytes)?;
        input.flush()
    }
    fn receive(&mut self, buf: &mut [u8]) -> io::Result<()> {
        self.0.stdout.as_mut().unwrap().read_exact(buf)
    }
    fn verify(&mut self, w: &Worker) -> io::Result<()> {
        let expected = audit(w);
        let mut bytes = vec![0; expected.len()];
        self.receive(&mut bytes)?;
        assert!(expected == bytes, "the external commit witness differs");
        Ok(())
    }
    pub(super) fn begin(values: [Entry; 3], mask: u16, w: &Worker) -> io::Result<Self> {
        let mut child = Self::start("--source")?;
        for e in values {
            child.send(&[e.key, e.value])?;
        }
        child.send(&mask.to_le_bytes())?;
        child.verify(w)?;
        Ok(child)
    }
    pub(super) fn launch(&mut self, w: &Worker) -> io::Result<Front> {
        self.send(&[1])?;
        let mut data = [0; N];
        self.receive(&mut data)?;
        self.verify(w)?;
        Ok(decode(data))
    }
    pub(super) fn commit(&mut self, w: &Worker) -> io::Result<()> {
        self.send(&[2])?;
        self.verify(w)
    }
    pub(super) fn interrupt(mut self) -> io::Result<()> {
        assert!(self.0.try_wait()?.is_none());
        self.0.kill()?;
        let exit = self.0.wait()?;
        assert!(!exit.success());
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(exit.signal(), Some(9));
        }
        Ok(())
    }
    pub(super) fn replay(light: &Channel, expected: &[u8]) -> io::Result<Vec<u8>> {
        let mut child = Self::start("--reader")?;
        for front in light {
            child.send(&encode(*front))?;
        }
        drop(child.0.stdin.take());
        let mut bytes = Vec::new();
        child.0.stdout.as_mut().unwrap().read_to_end(&mut bytes)?;
        assert!(child.0.wait()?.success());
        assert!(
            bytes == expected,
            "a decision or motion changed across the process boundary"
        );
        Ok(bytes)
    }
}
