#![forbid(unsafe_code)]
//! Run the old independent guides, a native retry and a reader that
//! receives the two reported positions with no access to the strip.
#[macro_use]
#[path = "support/csv.rs"]
mod csv;
use aether_bellows::{
    optics::{brighter, opposed, From, Front, Reader},
    press::{point, E},
    Load,
};
use aether_drum::{
    apparatus::{belt, Exposure, Waiting, BIN},
    field::Grid,
    marks::infer,
};
use csv::{table, Check};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
};
use std::{env, f64::consts::PI, fs, path::Path};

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

fn live(bin: &Path, ebb: &Path, flight: f64, policy: &str) -> Check<Exchange> {
    let mut p = Command::new(bin)
        .arg("exchange")
        .arg(flight.to_string())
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
        let choice = pipe(ebb, &["standby", policy], &tag)?;
        let reply = match choice.as_str() {
            "wait\n" | "original\n" => "original\n",
            "copy\n" => "copy\n",
            _ => return Err("unexpected standby answer".into()),
        };
        p.stdin.take().ok_or("stdin")?.write_all(reply.as_bytes())?;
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

fn guides(dir: &Path) -> Check {
    let mut split = table(
        dir,
        "guides",
        "case,n,force,energy,one_exit,two_exit,twice_exit,one_light,two_light,twice_light,de,dp",
    )?;
    let mut old = table(dir, "bellows", "case,n,delay,period,left,right,order,de,dp")?;
    let base = point();
    let period = base.period(E);
    let mode = |k| base.bind(k * PI / period, 0., Load::default());
    for (label, r) in [("point", base), ("loose", mode(0.)?), ("bound", mode(1.)?)] {
        for n in [128, 256, 512] {
            let dt = period / n as f64;
            let side = |energy| Front {
                from: From::Left,
                energy,
                gap: 0.,
            };
            let one = r.expose([side(2. * E)], dt, |_| {})?;
            let two = r.expose([side(E); 2], dt, |_| {})?;
            let twice = Reader {
                force: r.force * 2.,
                ..r
            }
            .expose([side(2. * E)], dt, |_| {})?;
            let [a, b, c] = [one.end.ledger, two.end.ledger, twice.end.ledger];
            row!(
                split,
                label,
                n,
                r.force,
                2. * E,
                one.release.t,
                two.release.t,
                twice.release.t,
                one.outgoing[0],
                two.outgoing.iter().sum::<f64>(),
                twice.outgoing[0],
                a.max_de.max(b.max_de).max(c.max_de),
                a.max_dp.max(b.max_dp).max(c.max_dp)
            );
            for delay in [-2., -1., -0.5, 0., 0.5, 1., 2.] {
                // Positive means left first here. Bellows used right first.
                let x = r.expose(opposed(E, -delay * r.c * period), dt, |_| {})?;
                let [l, h] = x.outgoing;
                row!(
                    old,
                    label,
                    n,
                    delay,
                    period,
                    l,
                    h,
                    brighter(x.outgoing, BIN)?,
                    x.end.ledger.max_de,
                    x.end.ledger.max_dp
                );
            }
        }
    }
    Ok(())
}

fn standby(dir: &Path, build: &Path) -> Check {
    let exe = |name: &str| build.join(format!("{name}{}", env::consts::EXE_SUFFIX));
    let (drum, ebb) = (exe("drum"), exe("ebb"));
    if !pipe(&drum, &["listen"], "")?.is_empty() || !pipe(&ebb, &["standby", "1"], "")?.is_empty() {
        return Err("empty input made a decision".into());
    }
    let init = Waiting::launch(Grid::new(64)?, Exposure::balanced(1., 0.), belt())?;
    let mut out=table(dir,"standby","flight,policy,left,right,stroke,decision,price,extra,marks,open,first,second,gap_hat,shift_hat,display,work,de,dp")?;
    let moved = pipe(&drum, &["marks", "0", "0.5"], "")?;
    let target = pipe(&drum, &["infer"], &moved)?;
    for (policy, flight) in [
        ("never", 6.),
        ("1", 0.25),
        ("1", 2.),
        ("1", 4.),
        ("1", 6.),
        ("1", 8.),
        ("1", 10.),
        ("1", 12.),
        ("1", 14.),
        ("1", 16.),
    ] {
        let x = live(&drum, &ebb, flight, policy)?;
        assert_eq!(x.light, init.run.ports);
        assert_eq!(x.tag, "T\n");
        let decision = x.choice.trim();
        assert_eq!(decision, if policy == "never" { "wait" } else { "copy" });
        let (r, rec) = init.finish(
            if decision == "wait" {
                "original"
            } else {
                decision
            },
            flight,
        )?;
        let fields: BTreeMap<_, _> = x
            .report
            .split_whitespace()
            .map(|s| s.split_once('='))
            .collect::<Option<_>>()
            .ok_or("bad exchange")?;
        assert_eq!(fields.len(), 8);
        assert_eq!(fields["count"].parse::<usize>()?, rec.marks.len());
        assert_eq!(fields["open"].parse::<bool>()?, rec.open());
        let [a, b] = [rec.marks[0].centre, rec.marks[1].centre];
        for (key, value) in [
            ("one", a),
            ("two", b),
            ("work", r.work),
            ("extra_cost", r.charge.price),
            ("de", r.de),
            ("dp", r.dp),
        ] {
            assert_eq!(fields[key].parse::<f64>()?, value);
        }
        let wire = format!("{} {}\n", fields["one"], fields["two"]);
        let text = pipe(&drum, &["infer"], &wire)?;
        let (u, v) = infer(a, b)?;
        assert_eq!(text, format!("gap={u:.6} shift={v:.6}\n"));
        let display = if wire == moved {
            "exact"
        } else if text == target {
            "rounded"
        } else {
            "other"
        };
        row!(
            out,
            flight,
            policy,
            x.light[0],
            x.light[1],
            x.tag.trim(),
            decision,
            init.run.charge.price,
            r.charge.price,
            rec.marks.len(),
            rec.open(),
            a,
            b,
            u,
            v,
            display,
            r.work,
            r.de,
            r.dp
        );
    }
    Ok(())
}
fn main() -> Check {
    let args: Vec<_> = env::args_os().collect();
    let [_, p] = &args[..] else {
        return Err("expected DIRECTORY".into());
    };
    let dir = Path::new(p);
    fs::create_dir_all(dir)?;
    let me = env::current_exe()?;
    let build = me
        .parent()
        .and_then(|p| p.parent())
        .ok_or("expected an example in the build tree")?;
    guides(dir)?;
    standby(dir, build)
}
