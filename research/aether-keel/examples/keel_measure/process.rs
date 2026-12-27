use super::{f, table, Fallible, Path};
use std::{
    env,
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
};

fn run_one(bin: &Path, args: &[&str], input: &str) -> Fallible<String> {
    let mut p = Command::new(bin)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    p.stdin
        .take()
        .ok_or("no stdin")?
        .write_all(input.as_bytes())?;
    let x = p.wait_with_output()?;
    if !x.status.success() {
        return Err("child process failed".into());
    }
    Ok(String::from_utf8(x.stdout)?)
}

/// Keep the apparatus alive across the decision. A separate deterministic
/// replay below checks that the one-way shell pipeline gives the same result.
fn cycle(
    bin: &Path,
    ebb: &Path,
    name: &str,
    energy: &str,
) -> Fallible<(String, String, String, String)> {
    let mut machine = Command::new(bin)
        .args(["exchange", name, energy])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = (|| -> Fallible<_> {
        let mut lamp = BufReader::new(machine.stdout.take().ok_or("missing lamp")?);
        let mut stream = String::new();
        if lamp.read_line(&mut stream)? == 0 {
            return Err("empty lamp".into());
        }
        let tag = run_one(bin, &["listen"], &stream)?;
        let cmd = run_one(ebb, &["standby", "1"], &tag)?;
        machine
            .stdin
            .take()
            .ok_or("no decision input")?
            .write_all(cmd.as_bytes())?;
        let mut report = String::new();
        lamp.read_to_string(&mut report)?;
        Ok((stream, tag, cmd, report))
    })();
    drop(machine.stdin.take());
    let status = machine.wait()?;
    let (stream, tag, cmd, report) = result?;
    if !status.success()
        || report != run_one(bin, &["retry", name, energy], &cmd)?
        || stream != run_one(bin, &["probe", name, energy], "")?
    {
        return Err("exchange disagrees with replay".into());
    }
    Ok((stream, tag, cmd, report))
}
pub fn run(dir: &Path) -> Fallible {
    let exe = env::current_exe()?;
    let build = exe
        .parent()
        .and_then(Path::parent)
        .ok_or("missing binary directory")?;
    let program = |name: &str| build.join(format!("{name}{}", env::consts::EXE_SUFFIX));
    let bin = program("keel");
    let ebb = program("ebb");
    let silence = run_one(&bin, &["listen"], "")?;
    if !silence.is_empty() || !run_one(&ebb, &["standby", "1"], &silence)?.is_empty() {
        return Err("silence made a receipt".into());
    }
    let mut w = table(
        dir,
        "standby",
        "case,sent,returned,tag,decision,prior,probe,copy,tail,total,extra_cost",
    )?;
    for (name, e) in [
        ("toward", "0.000244140625"),
        ("away", "0.000244140625"),
        ("drift", "0.000244140625"),
        ("aligned", "0.000244140625"),
        ("away", "0.5"),
    ] {
        let (stream, tag, cmd, report) = cycle(&bin, &ebb, name, e)?;
        let light: Vec<_> = stream.split_whitespace().collect();
        let fields: Vec<_> = report
            .split_whitespace()
            .map(|s| s.split_once('='))
            .collect::<Option<_>>()
            .ok_or("malformed result")?;
        if light.len() != 2
            || fields.iter().map(|x| x.0).collect::<Vec<_>>()
                != ["prior", "probe", "copy", "tail", "total", "extra_cost"]
        {
            return Err("invalid pipe shape".into());
        }
        row!(w;name,f(light[0].parse()?),f(light[1].parse()?),tag.trim(),cmd.trim(),fields[0].1,fields[1].1,fields[2].1,fields[3].1,fields[4].1,fields[5].1);
    }
    w.finish()
}
