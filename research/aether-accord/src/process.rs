//! The two children own only their local motion. As in Vigil, the
//! comparison byte is written before any state is returned to the bench.
use aether_accord::{bench::*, service::*, *};
use aether_vigil::{
    optics::TOLL,
    returning::{bytes, decode, shine, Link, Local, B_WIDTH},
};
use std::{
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
};

pub fn actor(mode: Option<Mode>) -> io::Result<()> {
    let mut receiver = mode.map(Receiver::new);
    let mut lamp = Witness::default();
    let (mut input, mut output) = (io::stdin().lock(), io::stdout().lock());
    loop {
        let mut field = [0; 32];
        if input.read(&mut field[..1])? == 0 {
            return Ok(());
        }
        input.read_exact(&mut field[1..])?;
        let x = decode(&field)[0];
        if let Some(a) = &mut receiver {
            let reply = a.contact(x);
            output.write_all(&[(reply[2].energy() >= TOLL) as u8])?;
            output.write_all(&bytes(&reply))?;
        } else {
            output.write_all(&bytes(&shine(&mut lamp, x)))?;
        }
        output.flush()?;
    }
}

struct Port(Option<Child>);
impl Port {
    fn new(arg: &str) -> io::Result<Self> {
        Ok(Self(Some(
            Command::new(std::env::current_exe()?)
                .arg(arg)
                .env_clear()
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?,
        )))
    }
    fn contact(&mut self, mouth: Ray, expected: Vec<Ray>, is_a: bool) -> (Vec<Ray>, u8) {
        let c = self.0.as_mut().expect("no contact after process exit");
        let pin = c.stdin.as_mut().unwrap();
        pin.write_all(&bytes(&[mouth])).unwrap();
        pin.flush().unwrap();
        let pout = c.stdout.as_mut().unwrap();
        let mut signal = [0u8];
        if is_a {
            pout.read_exact(&mut signal).unwrap();
        }
        let mut frame = vec![0; 32 * if is_a { WIDTH } else { B_WIDTH }];
        pout.read_exact(&mut frame).unwrap();
        assert!(
            frame == bytes(&expected),
            "child disagrees with the local optical kernel"
        );
        let answer = decode(&frame);
        if is_a {
            assert_eq!(signal[0], u8::from(answer[2].energy() >= TOLL));
        }
        (answer, signal[0])
    }
    fn stop(&mut self) {
        let c = self.0.as_mut().unwrap();
        c.kill().unwrap();
        let status = c.wait().unwrap();
        assert!(!status.success());
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(status.signal(), Some(9));
        }
        self.0 = None;
    }
    fn close(&mut self) {
        if let Some(c) = self.0.as_mut() {
            // The complete run was observed before this point. EOF is never a pulse.
            drop(c.stdin.take());
            assert_eq!(c.stdout.as_mut().unwrap().read(&mut [0; 1]).unwrap(), 0);
            assert!(c.wait().unwrap().success());
            self.0 = None;
        }
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        if let Some(c) = self.0.as_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}
struct Children {
    a: Port,
    b: Port,
    effects: Vec<u8>,
}
impl Link for Children {
    fn a(&mut self, mouth: Ray, model: Vec<Ray>) -> Vec<Ray> {
        let (q, flag) = self.a.contact(mouth, model, true);
        self.effects.push(flag);
        q
    }
    fn b(&mut self, mouth: Ray, model: Vec<Ray>) -> Vec<Ray> {
        self.b.contact(mouth, model, false).0
    }
    fn stop_b(&mut self) {
        self.b.stop();
    }
}

fn execute(t: Trial, period: usize, native: bool) -> io::Result<Record> {
    let length = if period == COUNT { COUNT } else { 1024 + COUNT };
    if !native {
        return Ok(repeat(t, &mut Local, period, length));
    }
    let mut c = Children {
        a: Port::new(t.mode.name())?,
        b: Port::new("--lamp")?,
        effects: Vec::new(),
    };
    let r = repeat(t, &mut c, period, length);
    assert_eq!(r.actions(), c.effects);
    assert_eq!(c.b.0.is_none(), matches!(t.peer, Peer::Exit | Peer::Dead));
    c.b.close();
    c.a.close();
    Ok(r)
}

pub fn processes(native: bool) -> io::Result<()> {
    println!("stream,period,{HEADER}");
    for mode in Mode::ALL {
        for (name, period, scale, gap, history) in [
            ("single", COUNT, 1., 4, 0.),
            ("scar", COUNT, 1., 4, 4.),
            ("train", 16, 8., 4, 0.),
            ("burst", 8, 8., 1, 0.),
        ] {
            if name == "scar" && mode == Mode::Straight {
                continue;
            }
            let mut rows = Vec::new();
            for peer in Peer::ALL {
                let t = Trial {
                    gap,
                    history,
                    ..Trial::new(mode, peer, scale)
                };
                rows.push((t, execute(t, period, native)?));
            }
            let dead = &rows[0].1;
            let exit = &rows[2].1;
            assert_eq!(exit.audit, rows[3].1.audit);
            for (t, r) in &rows {
                let gap = if period == COUNT {
                    String::new()
                } else {
                    period.to_string()
                };
                print!("{name},{gap},");
                print(*t, r, dead, exit);
            }
        }
    }
    Ok(())
}
