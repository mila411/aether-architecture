//! Put real process boundaries on either side of a line of W and T.
//! Check the input and the responses against the library calls.
use super::{named, save, side, Path, Result};
use aether_ebb::{Standby, Stroke};
use aether_reed::wire::ADAPTERS;
use std::{
    env,
    io::Write,
    process::{Command, Stdio},
};

fn child(name: &str) -> Result<Command> {
    let path = env::current_exe()?
        .parent()
        .and_then(|p| p.parent())
        .ok_or("build the two binaries alongside examples")?
        .join(format!("{name}{}", env::consts::EXE_SUFFIX));
    Ok(Command::new(path))
}
fn pipe(args: &[&str], wire: &str) -> Result<String> {
    let output = child("reed")?.args(args).output()?;
    let data = wire.chars().map(|c| format!("{c}\n")).collect::<String>();
    if !output.status.success() || !output.stderr.is_empty() || output.stdout != data.as_bytes() {
        return Err("unexpected process wire".into());
    }
    let mut standby = child("ebb")?
        .args(["standby", "1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    standby
        .stdin
        .take()
        .ok_or("stdin unavailable")?
        .write_all(&output.stdout)?;
    let response = standby.wait_with_output()?;
    if !response.status.success() {
        return Err("standby failed".into());
    }
    Ok(std::str::from_utf8(&response.stdout)?
        .lines()
        .collect::<Vec<_>>()
        .join("+"))
}
pub fn run(out: &Path) -> Result<()> {
    let mut table = String::from("case,n,hand,tick,word,adapter,wire,decision\n");
    for key in [
        "fixed", "split", "shared", "late", "early", "empty", "loop", "quiet", "separate",
    ] {
        let r = named(key, 128)?.run()?;
        for i in 0..2 {
            for tick in [3, 4] {
                let m = r.local(i, tick)?;
                for kind in ADAPTERS {
                    let wire = m.wire(kind)?;
                    let observed = pipe(
                        &["wire", key, side(i), kind, &tick.to_string(), "128"],
                        &wire,
                    )?;
                    let mut s = Standby::new(Some(1))?;
                    let expected = wire
                        .chars()
                        .map(|c| s.receive(if c == 'T' { Stroke::Tick } else { Stroke::Work }))
                        .collect::<Vec<_>>()
                        .join("+");
                    assert_eq!(observed, expected);
                    let word = m.word()?;
                    let hand = side(i);
                    table.push_str(&format!(
                        "{key},128,{hand},{tick},{word},{kind},{wire},{observed}\n"
                    ));
                }
            }
        }
    }
    save(out, "processes", &table)
}
