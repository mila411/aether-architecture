//! A laboratory makes the choice of replacement. The load receives
//! exactly one byte per eligible crossing and has one bit of memory.
use aether_fathom::{bench::Setup, lamp::Sample, ruler::*, *};
use std::f64::consts::PI;
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};

const COST: f64 = 1. / 256.;

#[derive(Default)]
struct Latch {
    used: bool,
}
impl Latch {
    fn turn(&mut self, input: u8) -> u8 {
        assert!(matches!(input, b'+' | b'-'));
        if self.used {
            b'.'
        } else {
            self.used = true;
            b'!'
        }
    }
}
pub fn child() -> io::Result<()> {
    let mut latch = Latch::default();
    let mut out = io::stdout().lock();
    for input in io::stdin().lock().bytes() {
        out.write_all(&[latch.turn(input?)])?;
        out.flush()?;
    }
    Ok(())
}

enum Load {
    Inline(Latch),
    Pipe(Child),
}
impl Load {
    fn new(real: bool) -> io::Result<Self> {
        if real {
            let child = Command::new(std::env::current_exe()?)
                .arg("load")
                .env_clear()
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?;
            Ok(Self::Pipe(child))
        } else {
            Ok(Self::Inline(Latch::default()))
        }
    }
    fn ask(&mut self, sign: u8) -> io::Result<u8> {
        match self {
            Self::Inline(w) => Ok(w.turn(sign)),
            Self::Pipe(w) => {
                let mut response = [0];
                w.stdin.as_mut().unwrap().write_all(&[sign])?;
                w.stdout.as_mut().unwrap().read_exact(&mut response)?;
                if !matches!(response[0], b'!' | b'.') {
                    return Err(io::Error::other("invalid load response"));
                }
                Ok(response[0])
            }
        }
    }
    fn close(&mut self) -> io::Result<()> {
        if let Self::Pipe(w) = self {
            drop(w.stdin.take());
            if !w.wait()?.success() {
                return Err(io::Error::other("load exited abnormally"));
            }
        }
        Ok(())
    }
}
impl Drop for Load {
    fn drop(&mut self) {
        if let Self::Pipe(w) = self {
            drop(w.stdin.take());
            let _ = w.wait();
        }
    }
}

// Compare one excitation with two separated by complete removal of
// the first field. Neither the event labels nor the times enter the pipe.
fn trial(real: bool, lane: Lane, mode: &str) -> io::Result<()> {
    let s = Setup {
        half: 132.,
        until: 112.,
        ..Setup::default()
    };
    let (mut a, mut t, _) = s.start(lane);
    let tap = s.index(&a, 160);
    let mut prior = Sample::at(&a, tap);
    let mut load = Load::new(real)?;
    let mut incarnations = 1;
    let mut sources = 1;
    let mut input = String::new();
    let mut output = String::new();
    let mut spent = 0.;
    let mut removed = 0.;
    let mut rejected = 0;
    let (mut start, mut gap, mut last) = (-1, -1, -1);
    let mut epoch = 0;
    let mut margin = 0.;
    while t < s.steps() {
        t += 1;
        a.step();
        let now = Sample::at(&a, tap);
        if now.entered(prior) {
            let available = s.law.h * now.rate * now.rate / 2.;
            if available < COST {
                rejected += 1;
            } else {
                let sign = if now.q > 0. { b'+' } else { b'-' };
                let response = load.ask(sign)?;
                input.push(sign as char);
                output.push(response as char);
                if response == b'!' && mode != "open" {
                    let p = now.rate.signum() * (2. * (available - COST) / s.law.h).sqrt();
                    spent += a.set_rate(tap, p);
                }
                if start < 0 {
                    start = (epoch + t) as i64
                }
                if input.len() == 2 {
                    last = (epoch + t) as i64;
                    break;
                }
            }
        }
        prior = now;
        if input.len() == 1 && gap < 0 && a.sites.iter().all(|v| v.q.abs() < PI) {
            let clearance = a.clearance();
            if clearance <= 0. {
                continue;
            }
            // Cross one complete empty step before changing anything.
            t += 1;
            a.step();
            prior = Sample::at(&a, tap);
            gap = (epoch + t) as i64;
            margin = clearance;
            if matches!(mode, "replace" | "dark" | "twice" | "open") {
                load.close()?;
                load = Load::new(real)?;
                incarnations += 1;
            }
            if mode == "dark" || mode == "twice" || mode == "two_held" {
                removed = a.energy();
                if mode == "dark" {
                    a = Line::new(s.law, a.origin());
                } else {
                    sources += 1;
                    epoch += t;
                    (a, t, _) = s.start(lane);
                    // The second independent drive has the opposite face.
                    // Odd symmetry commutes with the two preparation steps.
                    for v in &mut a.sites {
                        v.q = -v.q;
                        v.p = -v.p;
                    }
                }
                prior = Sample::at(&a, tap);
            }
        }
    }
    load.close()?;
    let cost = 2. * lane.lamp.work * f64::from(sources);
    let rest = a.energy();
    let drift = rest + spent + removed - cost;
    println!("{},{mode},{sources},{incarnations},{start},{gap},{margin},{last},{},{rejected},{input},{output},{cost},{spent},{removed},{rest},{drift}",lane.id,epoch+t);
    Ok(())
}
pub fn experiments(real: bool) -> io::Result<()> {
    println!("lane,case,sources,loads,first,blank,margin,second,end,weak,requests,replies,drive,paid,discarded,rest,drift");
    for lane in [LANES[0], LANES[1], LANES[4]] {
        for name in ["held", "replace", "open", "dark", "twice", "two_held"] {
            trial(real, lane, name)?;
        }
    }
    Ok(())
}
