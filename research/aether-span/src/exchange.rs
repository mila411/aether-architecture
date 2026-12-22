//! The host routes complete histories between two independent readers.
//! No current step, endpoint, intervention or actual width crosses a pipe.
use crate::wire::*;
use aether_span::{readout::*, twins::*};
use std::io::{self, BufReader, Write};
use std::process::{Child, ChildStdout, Command, Stdio};

fn verdict(all: &str) -> io::Result<String> {
    let mut latest = all.rsplit('/');
    let mut item = decode(
        latest
            .next()
            .ok_or_else(|| invalid("missing local sample"))?,
    )?;
    // In the persistent control, prefer the actual previous observation.
    if let Some(p) = latest.next() {
        item.trace = decode(p)?.now
    }
    Ok(item.reply())
}
#[derive(Default)]
struct Peer {
    book: Vec<String>,
}
impl Peer {
    fn see(&mut self, local: &str) -> io::Result<String> {
        decode(local)?;
        if self.book.len() >= 7 {
            return Err(invalid("experiment complete"));
        }
        self.book.push(local.into());
        Ok(self.book.join("/"))
    }
    fn hear(&self, other: &str) -> io::Result<String> {
        if other.split('/').count() != self.book.len() {
            return Err(invalid("unequal exposure counts"));
        }
        for item in other.split('/') {
            decode(item)?;
        }
        let mine = verdict(&self.book.join("/"))?;
        Ok(if mine == verdict(other)? {
            mine
        } else {
            "??".into()
        })
    }
}
pub fn peer() -> io::Result<()> {
    let mut p = Peer::default();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    while let Some(x) = line(&mut input)? {
        writeln!(output, "{}", p.see(&x)?)?;
        output.flush()?;
        let y = line(&mut input)?.ok_or_else(|| invalid("missing partner"))?;
        writeln!(output, "{}", p.hear(&y)?)?;
        output.flush()?;
    }
    Ok(())
}

struct Pipe {
    child: Child,
    out: BufReader<ChildStdout>,
}
impl Pipe {
    fn message(&mut self, s: &str) -> io::Result<String> {
        let ch = self
            .child
            .stdin
            .as_mut()
            .ok_or_else(|| invalid("closed input"))?;
        writeln!(ch, "{s}")?;
        ch.flush()?;
        line(&mut self.out)?.ok_or_else(|| invalid("closed reply"))
    }
    fn close(&mut self) -> io::Result<()> {
        self.child.stdin.take();
        if !self.child.wait()?.success() {
            return Err(invalid("peer failed"));
        }
        Ok(())
    }
}
impl Drop for Pipe {
    fn drop(&mut self) {
        if self.child.stdin.is_some() {
            let _ = self.close();
        }
    }
}
enum Endpoint {
    Inline(Peer),
    Process(Pipe),
}
impl Endpoint {
    fn new(real: bool) -> io::Result<Self> {
        if !real {
            return Ok(Self::Inline(Peer::default()));
        }
        let mut child = Command::new(std::env::current_exe()?)
            .arg("peer")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let out = BufReader::new(child.stdout.take().ok_or_else(|| invalid("no output"))?);
        Ok(Self::Process(Pipe { child, out }))
    }
    fn ask(&mut self, x: &str, local: bool) -> io::Result<String> {
        match self {
            Self::Process(p) => p.message(x),
            Self::Inline(p) => {
                if local {
                    p.see(x)
                } else {
                    p.hear(x)
                }
            }
        }
    }
    fn close(&mut self) -> io::Result<()> {
        if let Self::Process(p) = self {
            p.close()?
        }
        Ok(())
    }
}
fn arrivals(h: &History, branch: usize) -> io::Result<Vec<Input>> {
    let mut x = fork(h, branch, 1);
    let mut events = h.visits.clone();
    let mut old = vec![];
    for _ in FORK + 1..=1300 {
        for (_, event) in x.advance(&mut old) {
            events.push(event.input)
        }
        if events.len() == 7 {
            return Ok(events);
        }
    }
    Err(invalid("no seventh contact"))
}

pub fn run(real: bool) -> io::Result<()> {
    let histories = [history(false), history(true)];
    assert_eq!(histories[0].world.pair.rule, histories[1].world.pair.rule);
    let mut out = io::stdout().lock();
    writeln!(out,"mode,branch,turn,right,left,to_left,to_right,right_reply,left_reply,target_right,target_left")?;
    for branch in [0, 1] {
        let [right, left] = [
            arrivals(&histories[0], branch)?,
            arrivals(&histories[1], branch)?,
        ];
        let truth = [0, 1].map(|i| {
            let h = &histories[i];
            let (old, s) = twin_inputs(h, branch);
            let data = if i == 0 { &right } else { &left };
            assert_eq!(data[..6], old);
            code(h.prior.changes(s))
        });
        for mode in ["held", "fresh"] {
            let mut a = Endpoint::new(real)?;
            let mut b = Endpoint::new(real)?;
            for k in 0..7 {
                if mode == "fresh" && k > 0 {
                    a.close()?;
                    b.close()?;
                    a = Endpoint::new(real)?;
                    b = Endpoint::new(real)?;
                }
                let (r, l) = (encode(right[k]), encode(left[k]));
                let x = a.ask(&r, true)?;
                let y = b.ask(&l, true)?;
                let first = a.ask(&y, false)?;
                let second = b.ask(&x, false)?;
                let (tr, tl) = if k == 5 {
                    (&truth[0][..], &truth[1][..])
                } else {
                    ("_", "_")
                };
                writeln!(
                    out,
                    "{mode},{branch},{},{r},{l},{x},{y},{first},{second},{tr},{tl}",
                    k + 1
                )?;
            }
            a.close()?;
            b.close()?;
        }
    }
    Ok(())
}
