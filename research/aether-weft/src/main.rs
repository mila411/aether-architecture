#![forbid(unsafe_code)]
use aether_weft::{
    elastic::{twin, Branch},
    evidence::{initial, Eye, Lab},
    gaps::{Memory, Onset, Record},
    harvest, relay,
    string::StringField,
    Cell, Material, Result, Ring, Site, EMPTY,
};
use std::io::{self, BufRead, Write};

fn count(s: &str) -> Result<usize> {
    let n = s.parse::<usize>().map_err(|_| "invalid count")?;
    if n > 4096 {
        return Err("maximum count 4096");
    }
    Ok(n)
}
fn level(s: &str) -> Result<Vec<i32>> {
    s.split_whitespace()
        .map(|x| x.parse().map_err(|_| "invalid reading"))
        .collect()
}
fn point(s: &str) -> Result<i32> {
    s.trim().parse().map_err(|_| "expected one level")
}
fn list<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    items
        .into_iter()
        .map(|a| a.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}
fn reply(out: &mut impl Write, s: &str) -> Result<()> {
    writeln!(out, "{s}")
        .and_then(|_| out.flush())
        .map_err(|_| "write failed")
}
fn listen(mut f: impl FnMut(&str) -> Result<()>) -> Result<()> {
    for line in io::stdin().lock().lines() {
        let s = line.map_err(|_| "read failed")?;
        if s.trim().is_empty() {
            return Err("empty record");
        }
        f(&s)?;
    }
    Ok(())
}
fn show(mut s: Ring, n: usize, local: bool, work: bool, out: &mut impl Write) -> Result<()> {
    if !work {
        reply(out, "step,light,active,tied2,pocket,product2,total2,cells")?
    }
    let mut last = 0;
    for t in 0..=n {
        if work {
            for _ in last..s.work() {
                reply(out, "W")?
            }
            last = s.work();
        } else {
            let active = s.active();
            let send = if active.is_empty() {
                "none".to_owned()
            } else {
                list(active)
            };
            reply(
                out,
                &format!(
                    "{t},{},{send},{},{},{},{},{}",
                    list(s.light()),
                    s.tied2(),
                    list(s.sites().iter().map(|n| n.pocket().code())),
                    s.work(),
                    s.energy2(),
                    list(s.sites().iter().map(|n| n.mobile()))
                ),
            )?;
        }
        if t == n {
            break;
        }
        if local {
            match s.active().len() {
                0 => {
                    reply(out, "stopped")?;
                    break;
                }
                1 => s = s.contact()?,
                _ => {
                    reply(out, "ambiguous")?;
                    break;
                }
            }
        } else {
            s = s.step()
        }
    }
    Ok(())
}
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let mut out = io::stdout().lock();
    match args.as_slice() {
        [cmd @ ("flight" | "contact"), law, word, n] => show(
            Ring::prepare(word, law.parse()?)?,
            count(n)?,
            *cmd == "contact",
            false,
            &mut out,
        ),
        [cmd @ ("take" | "work"), word, mask, n] => show(
            Ring::take(word, mask)?,
            count(n)?,
            false,
            *cmd == "work",
            &mut out,
        ),
        ["shine", word, view, n] => {
            let mut x = Ring::prepare(word, Material::Free)?;
            let eye: Eye = view.parse()?;
            for _ in 0..count(n)? {
                x = x.step();
                reply(&mut out, &list(eye.see(&x)))?;
            }
            Ok(())
        }
        ["judge", n, view] => {
            let eye: Eye = view.parse()?;
            let lab = Lab::new(count(n)?)?;
            let mut state = lab.start();
            listen(|text| {
                state = lab.observe(&state, eye, &level(text)?)?;
                let (p, q) = state.masses();
                let label = if p == 0 {
                    "fresh-only"
                } else if p == q {
                    "tie"
                } else if p > q {
                    "leans-closed"
                } else {
                    "leans-fresh"
                };
                reply(&mut out, &format!("{label} {p} {q} {}", state.total()))
            })
        }
        ["rises"] => {
            let mut edge = Onset::default();
            listen(|text| {
                if let Some(v) = edge.sample(point(text)?)? {
                    reply(&mut out, &v.to_string())?;
                }
                Ok(())
            })
        }
        ["gaps", kind @ ("levels" | "rises")] => {
            let record = if *kind == "levels" {
                Record::Level
            } else {
                Record::Rise
            };
            let mut memory = Memory::Empty;
            listen(|text| {
                memory = memory.hear(record, point(text)?)?;
                reply(&mut out, memory.verdict())
            })
        }
        ["receipt"] => listen(|text| {
            let r = harvest::read(&level(text)?)?;
            reply(&mut out, &format!("{} {}", r.payments, r.residue))
        }),
        ["peer", c] => {
            let initial: Cell = c.parse()?;
            if initial.light() != 0 {
                return Err("a peer starts from a dark cell");
            }
            let mut node = Site::new(initial, Material::Clasp);
            let mut emit = |v: Cell| {
                let p = relay::node(node, v)?;
                node = p.site;
                reply(
                    &mut out,
                    &format!(
                        "{} {} {} {} {}",
                        p.side,
                        p.capture,
                        u8::from(p.release),
                        node.mobile(),
                        node.pocket().code()
                    ),
                )
            };
            emit(EMPTY)?;
            listen(|text| {
                let v: Cell = text.parse()?;
                if v == EMPTY {
                    return Err("empty packet");
                }
                emit(v)
            })
        }
        ["twins", x, t] => {
            let x = x.parse().map_err(|_| "invalid position")?;
            let t = t.parse().map_err(|_| "invalid time")?;
            for branch in [Branch::First, Branch::Second] {
                let f = twin(branch, x, t)?;
                reply(
                    &mut out,
                    &format!(
                        "{branch:?} light {:.12} energy {:.12} current {:.12}",
                        f.light(),
                        f.energy(),
                        f.flux()
                    ),
                )?;
            }
            Ok(())
        }
        ["string", word, n] => {
            let v = word
                .chars()
                .map(|b| match b {
                    'a' => Ok(1),
                    'b' => Ok(-1),
                    _ => Err("expected a or b"),
                })
                .collect::<Result<Vec<_>>>()?;
            let string = StringField::new(&v)?;
            reply(&mut out, &list((1..=count(n)?).map(|i| string.light(i))))
        }
        ["drift", n] => {
            let width = count(n)?;
            if width > 10 {
                return Err("drift audit through ten sites");
            }
            let worlds = initial(width)?;
            reply(&mut out, "word,entry,period,delay,shift")?;
            for s in worlds {
                let orbit = s.orbit(2048)?;
                let (d, k) = orbit.drift().unwrap_or_default();
                let name: String = s
                    .sites()
                    .iter()
                    .map(|a| {
                        if a.mobile() == aether_weft::A {
                            'a'
                        } else {
                            'b'
                        }
                    })
                    .collect();
                reply(
                    &mut out,
                    &format!("{name},{},{},{d},{k}", orbit.entry(), orbit.period()),
                )?;
            }
            Ok(())
        }
        _ => Err("unknown command or arguments, see docs/weft/README.md"),
    }
}
fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        std::process::exit(2)
    }
}
