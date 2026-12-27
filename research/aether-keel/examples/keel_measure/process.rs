use super::{f, table, Fallible, Path};
use std::{
    env,
    io::Write,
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
pub fn run(dir: &Path) -> Fallible {
    let exe = env::current_exe()?;
    let build = exe
        .parent()
        .and_then(Path::parent)
        .ok_or("missing binary directory")?;
    let program = |name: &str| build.join(format!("{name}{}", env::consts::EXE_SUFFIX));
    let bin = program("keel");
    let ebb = program("ebb");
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
        let stream = run_one(&bin, &["probe", name, e], "")?;
        let tag = run_one(&bin, &["listen"], &stream)?;
        let cmd = run_one(&ebb, &["standby", "1"], &tag)?;
        let report = run_one(&bin, &["retry", name, e], &cmd)?;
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
