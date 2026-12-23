//! Execute the same small optical interface in process or over pipes.
use crate::protocol::{invalid, Machine};
use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Child, ChildStdout, Command, Stdio},
};

pub enum Peer {
    Local(Machine),
    Child(Child, BufReader<ChildStdout>),
}
impl Peer {
    pub fn open(native: bool, args: &[&str]) -> io::Result<Self> {
        let machine = Machine::new(args)?;
        if !native {
            return Ok(Self::Local(machine));
        }
        let mut child = Command::new(std::env::current_exe()?)
            .args(args)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let out = BufReader::new(child.stdout.take().expect("piped stdout"));
        Ok(Self::Child(child, out))
    }
    pub fn exchange(&mut self, line: &str) -> io::Result<String> {
        match self {
            Self::Local(machine) => Ok(machine.step(line)?.0),
            Self::Child(child, out) => {
                let input = child
                    .stdin
                    .as_mut()
                    .ok_or_else(|| invalid("closed writer"))?;
                writeln!(input, "{line}")?;
                input.flush()?;
                let mut s = String::new();
                out.read_line(&mut s)?;
                if !s.ends_with('\n') {
                    return Err(invalid("incomplete response"));
                }
                s.pop();
                Ok(s)
            }
        }
    }
    pub fn finish(mut self) -> io::Result<()> {
        if let Self::Child(child, out) = &mut self {
            drop(child.stdin.take());
            let mut extra = String::new();
            let count = out.read_line(&mut extra)?;
            if !child.wait()?.success() || count != 0 {
                return Err(invalid("worker did not finish cleanly"));
            }
        }
        Ok(())
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        if let Self::Child(child, _) = self {
            drop(child.stdin.take());
            if !matches!(child.try_wait(), Ok(Some(_))) {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}
