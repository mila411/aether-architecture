//! Two ordinary child processes, two pairs of anonymous pipes. A child
//! reads only one field at a time. Even a zero field pays for one contact.
use aether_vigil::{
    circulation::ROUTE,
    optics::{Vigil, TOLL},
    returning::*,
    *,
};
use std::{
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
};

pub fn actor(is_a: bool) -> io::Result<()> {
    let mut a = Vigil::new(ROUTE);
    let mut b = Witness::default();
    let (mut input, mut out) = (io::stdin().lock(), io::stdout().lock());
    loop {
        let mut frame = [0; 32];
        if input.read(&mut frame[..1])? == 0 {
            return Ok(());
        }
        input.read_exact(&mut frame[1..])?;
        let x = decode(&frame)[0];
        let response = if is_a {
            let q = listen(&mut a, x);
            // The irreversible optical load has already absorbed this field.
            // Write its one-byte effect before sending any state to the auditor.
            out.write_all(&[u8::from(q[2].energy() >= TOLL)])?;
            q
        } else {
            shine(&mut b, x)
        };
        out.write_all(&bytes(&response))?;
        out.flush()?;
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
        let mut frame = vec![0; 32 * if is_a { A_WIDTH } else { B_WIDTH }];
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
fn execute(t: Trial, native: bool) -> io::Result<(TrialLog, Vec<u8>)> {
    if !native {
        let r = trial(t, &mut Local);
        let flags = r.events.iter().map(|e| u8::from(e.act())).collect();
        return Ok((r, flags));
    }
    let mut c = Children {
        a: Port::new("--eye")?,
        b: Port::new("--lamp")?,
        effects: vec![],
    };
    let r = trial(t, &mut c);
    assert_eq!(c.b.0.is_none(), r.exits > 0);
    assert_eq!(c.effects.len(), t.duration);
    assert!(c
        .effects
        .iter()
        .copied()
        .eq(r.events.iter().map(|e| u8::from(e.act()))));
    c.b.close();
    c.a.close();
    Ok((r, c.effects))
}

pub fn processes(native: bool) -> io::Result<()> {
    println!("pace,gap,case,a_contacts,b_contacts,exits,first_a,first_b,last_b,bytes,optical_equal,effect_equal,same_as_absent,relic_prefix,blackout,prompt,actions,with_peer,unbacked,after_exit,missed,b_input,paid_b,received_b,returning,removed,actuated,error");
    for (pace, lag, gap) in [
        ("even", DELAY, 4),
        ("even", DELAY, 25),
        ("stagger", DELAY + 5, 4),
        ("irregular", DELAY, 4),
    ] {
        let mut baseline = vec![];
        let mut effects = vec![];
        let mut absent = vec![];
        let mut absent_flags = vec![];
        let mut relic = vec![];
        for (label, base) in Trial::cases() {
            let t = Trial {
                pace,
                lag,
                gap,
                ..base
            };
            let (r, flags) = execute(t, native)?;
            let e = r.events.last().unwrap();
            if label == "dead" {
                baseline = r.local.clone();
                effects = flags.clone();
            }
            if label == "absent" {
                absent = r.local.clone();
                absent_flags = flags.clone();
            }
            let substitute = label == "eclipse" && r.local == absent && flags == absent_flags;
            if label == "relic" {
                relic = r.local.clone();
            }
            let shared = if matches!(label, "held" | "resume") {
                let contacts = relic
                    .iter()
                    .zip(&r.local)
                    .take_while(|(x, y)| x == y)
                    .count()
                    / (32 * (A_WIDTH + 1));
                if label == "held" {
                    assert_eq!(contacts, t.duration);
                }
                contacts.to_string()
            } else {
                "na".into()
            };
            if label == "replacement" && pace != "irregular" {
                assert!(r.from_b > 0. && baseline == r.local && flags == effects);
            }
            if label == "eclipse" && gap == 25 {
                assert!(substitute && r.blackouts == 13);
            }
            let cross = if label == "eclipse" {
                substitute.to_string()
            } else {
                "na".into()
            };
            println!("{pace},{gap},{label},{},{},{},{},{},{},{},{},{},{cross},{shared},{},{},{},{},{},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",e.j,e.b,r.exits,r.log.first,r.b_first,r.b_last,r.local.len(),baseline==r.local,flags==effects,r.blackouts,r.prompts,r.triggers,r.peer_acts,r.unsupported,r.after_death,r.missed,r.b_source,r.initially_paid,r.from_b,r.returned,r.removed,r.service_energy,r.meter.error);
        }
    }
    Ok(())
}
/// Export the actual A boundary in text so a reader can compare worlds
/// directly with cmp. No peer, clock, path name or inline-model data.
pub fn transcript(name: &str, gap: usize, pace: &'static str) -> io::Result<()> {
    let (_, base) = Trial::cases()
        .into_iter()
        .find(|x| x.0 == name)
        .ok_or_else(super::usage)?;
    let lag = if pace == "stagger" { DELAY + 5 } else { DELAY };
    let (r, flags) = execute(
        Trial {
            pace,
            gap,
            lag,
            ..base
        },
        true,
    )?;
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for (frame, flag) in r.local.chunks_exact(32 * (1 + A_WIDTH)).zip(flags) {
        write!(stdout, "{flag}")?;
        for group in frame.chunks_exact(32) {
            write!(stdout, " ")?;
            for byte in group {
                write!(stdout, "{byte:02x}")?;
            }
        }
        writeln!(stdout)?;
    }
    stdout.flush()
}
