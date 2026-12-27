//! Invoke the three actual binaries. Capture the boundary to compare
//! identical samples. A reader receives no source arguments or truth.
use super::{save, Result, ROUTES, SIGNS};
use std::{
    fmt::Write as _,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn pipe(path: &Path, args: &[&str], data: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new(path)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    // Only short event streams come back from children with nonempty input.
    child.stdin.take().ok_or("missing pipe")?.write_all(data)?;
    let r = child.wait_with_output()?;
    if !r.status.success() {
        return Err(format!("child failed with {args:?}").into());
    }
    Ok(r.stdout)
}
fn events(bytes: &[u8]) -> Result<String> {
    let s = std::str::from_utf8(bytes)?
        .lines()
        .collect::<Vec<_>>()
        .join("+");
    Ok(if s.is_empty() { "none".into() } else { s })
}
pub fn run(dir: &Path) -> Result<()> {
    let here = std::env::current_exe()?;
    let executables = here
        .parent()
        .and_then(Path::parent)
        .ok_or("missing binary directory")?;
    let bin = executables.join(format!("chime{}", std::env::consts::EXE_SUFFIX));
    let ebb = executables.join(format!("ebb{}", std::env::consts::EXE_SUFFIX));
    let mut clients = "n,mode,rule,pitch,rows,identical,wire,client\n".to_string();
    let mut pair = "n,signs,gap,gain,rows,signal\n".to_string();
    let mesh = "2048";
    let mut reference = None;
    for mode in ROUTES {
        let film = pipe(&bin, &["expose", "tuned", mode, mesh], &[])?;
        let rows = film.iter().filter(|&&b| b == b'\n').count();
        let identical = reference.get_or_insert_with(|| film.clone()) == &film;
        for rule in ["echo", "bill", "need", "budget", "change"] {
            for pitch in ["4", "5"] {
                let wire = pipe(&bin, &["read", "tuned", mesh, rule, pitch], &film)?;
                let output = pipe(&ebb, &["standby", "1"], &wire)?;
                writeln!(
                    clients,
                    "{mesh},{mode},{rule},{pitch},{rows},{identical},{},{}",
                    events(&wire)?,
                    events(&output)?
                )?;
            }
        }
    }
    for signs in SIGNS {
        for (gap, gain) in [
            ("2.25", "1"),
            ("2.25", "0.25"),
            ("2.25", "0.5"),
            ("1.5", "1"),
            ("2.5", "1"),
            ("3", "1"),
        ] {
            let stream = pipe(&bin, &["line", signs, gap, gain, mesh], &[])?;
            let rows = stream.iter().filter(|&&b| b == b'\n').count();
            let output = pipe(&bin, &["catch"], &stream)?;
            writeln!(
                pair,
                "{mesh},{signs},{gap},{gain},{rows},{}",
                events(&output)?
            )?;
        }
    }
    save(dir, "ebb", clients)?;
    save(dir, "catch", pair)
}
