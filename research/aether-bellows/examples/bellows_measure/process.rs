//! Keep the same faces alive across an external standby decision.
use super::{table, Check, Path};
use aether_bellows::press::{deliver, listen};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
};

fn pipe(exe: &Path, args: &[&str], input: &str) -> Check<String> {
    let mut p = Command::new(exe)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    p.stdin.take().ok_or("stdin")?.write_all(input.as_bytes())?;
    let out = p.wait_with_output()?;
    if !out.status.success() {
        return Err("client failed".into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

struct Exchange {
    light: [f64; 2],
    tag: String,
    choice: String,
    report: String,
}

fn live(bin: &Path, ebb: &Path, args: &[String]) -> Check<Exchange> {
    let mut p = Command::new(bin)
        .arg("exchange")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let cycle = (|| -> Check<Exchange> {
        let mut read = BufReader::new(p.stdout.take().ok_or("stdout")?);
        let mut line = String::new();
        read.read_line(&mut line)?;
        let values = line
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<f64>, _>>()?;
        let light = values
            .try_into()
            .map_err(|_| "expected only two energies")?;
        let tag = pipe(bin, &["listen"], &line)?;
        let choice = pipe(ebb, &["standby", "1"], &tag)?;
        p.stdin
            .take()
            .ok_or("stdin")?
            .write_all(choice.as_bytes())?;
        let mut report = String::new();
        read.read_to_string(&mut report)?;
        Ok(Exchange {
            light,
            tag,
            choice,
            report,
        })
    })();
    drop(p.stdin.take());
    if !p.wait()?.success() {
        return Err("apparatus failed".into());
    }
    cycle
}

pub fn run(dir: &Path, build: &Path) -> Check {
    let exe = |s: &str| build.join(format!("{s}{}", std::env::consts::EXE_SUFFIX));
    let (bin, ebb) = (exe("bellows"), exe("ebb"));
    if !pipe(&bin, &["listen"], "")?.is_empty() || !pipe(&ebb, &["standby", "1"], "")?.is_empty() {
        return Err("empty input made a receipt".into());
    }
    let mut out=table(dir,"standby","gap,zeta,depth,path,left,right,tag,decision,release_work,first,quiet,extra,cost,loss,de,dp")?;
    for (g, z, d, path) in [
        (0., 0., 0.95, 1.),
        (0.5, 0., 0.95, 1.),
        (1., 0., 0.95, 1.),
        (1.5, 0., 0.95, 1.),
        (1.5, 0., 0.95, 2.),
        (1.5, 0., 1.25, 1.),
        (1.5, 0., 1.25, 2.),
        (2., 0.05, 1.25, 1.),
        (0., 0.2, 0.95, 1.),
        (1.5, 0.05, 0.95, 2.),
    ] {
        let depth = d * 1e-6;
        let args = [g, z, depth, path].map(|x: f64| x.to_string());
        let x = live(&bin, &ebb, &args)?;
        let choice = x.choice.trim();
        let a = deliver(g, z, depth, 256)?;
        let b = a.finish_at(choice, path)?;
        let quiet = a.finish("original")?;
        let fields: BTreeMap<_, _> = x
            .report
            .split_whitespace()
            .map(|f| f.split_once('='))
            .collect::<Option<_>>()
            .ok_or("bad report")?;
        assert_eq!(x.light, a.first.outgoing);
        assert_eq!(x.tag.trim(), listen(x.light)?);
        assert_eq!(
            choice,
            if x.tag.trim() == "W" {
                "original"
            } else {
                "copy"
            }
        );
        let w = b.ledger;
        for (key, value) in [
            ("first", a.first.end.ledger.work),
            ("extra", w.work),
            ("cost", b.cost),
            ("loss", w.loss),
            ("de", w.max_de),
            ("dp", w.max_dp),
        ] {
            assert_eq!(fields[key].parse::<f64>()?, value);
        }
        row!(
            out,
            g,
            z,
            depth,
            path,
            x.light[0],
            x.light[1],
            x.tag.trim(),
            choice,
            a.first.release.ledger.work,
            a.first.end.ledger.work,
            quiet.ledger.work,
            w.work,
            b.cost,
            w.loss,
            w.max_de,
            w.max_dp
        );
    }
    Ok(())
}
