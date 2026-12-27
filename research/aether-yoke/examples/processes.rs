//! The waiting process receives only letters. The catch receives
//! only motion on its own line. No child receives the laboratory log.
use super::{named, save, side, Path, Result};
use aether_ebb::{Standby, Stroke};
use aether_yoke::{
    order::{self, Source, PROGRAMS},
    wire::ADAPTERS,
};
use std::{
    env,
    fmt::Write as _,
    io::Write,
    process::{Command, Stdio},
};

fn execute(name: &str, args: &[&str], data: &[u8]) -> Result<Vec<u8>> {
    let exe = env::current_exe()?
        .parent()
        .and_then(|p| p.parent())
        .ok_or("missing profile")?
        .join(format!("{name}{}", env::consts::EXE_SUFFIX));
    let mut p = Command::new(exe)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    p.stdin.take().ok_or("no input pipe")?.write_all(data)?;
    let output = p.wait_with_output()?;
    if !output.status.success() || !output.stderr.is_empty() {
        return Err(format!("failed child {name} {args:?}").into());
    }
    Ok(output.stdout)
}

pub fn run(out: &Path) -> Result<()> {
    let mut table = String::from("case,n,side,tick,adapter,wire,decision\n");
    for key in [
        "reed-empty",
        "reed",
        "empty",
        "one-percent",
        "full",
        "loop",
        "travel",
        "held",
    ] {
        let r = named(key, 128)?.run()?;
        for i in 0..2 {
            for tick in [3, 4] {
                for &mode in ADAPTERS {
                    let data = execute(
                        "yoke",
                        &["wire", key, side(i), mode, &tick.to_string(), "128"],
                        b"",
                    )?;
                    let letters = r.wire(i, mode, tick)?;
                    assert_eq!(
                        data,
                        letters
                            .chars()
                            .map(|x| format!("{x}\n"))
                            .collect::<String>()
                            .as_bytes()
                    );
                    let heard = String::from_utf8(execute("ebb", &["standby", "1"], &data)?)?;
                    let answers = heard.lines().collect::<Vec<_>>().join("+");
                    let mut client = Standby::new(Some(1))?;
                    let expected = letters
                        .chars()
                        .map(|x| client.receive(if x == 'T' { Stroke::Tick } else { Stroke::Work }))
                        .collect::<Vec<_>>()
                        .join("+");
                    assert_eq!(answers, expected);
                    writeln!(
                        table,
                        "{key},128,{},{tick},{mode},{letters},{answers}",
                        side(i)
                    )?;
                }
            }
        }
    }
    let mut loads = String::from("program,n,strips,work,energy,position\n");
    for &key in PROGRAMS {
        let data = execute("yoke", &["line", key, "256"], b"")?;
        let trip = execute("yoke", &["trip"], &data)?;
        let report = String::from_utf8(execute("yoke", &["catch"], &data)?)?;
        let p = order::run(Source::Named(key), 256, |_, _| {})?
            .last
            .delivered;
        assert_eq!(
            trip,
            if p.paid() {
                b"W\n".as_slice()
            } else {
                b"".as_slice()
            }
        );
        assert_eq!(
            report,
            format!(
                "{} {:.11} {:.11}\n",
                if p.paid() { "paid" } else { "waiting" },
                p.energy,
                p.position
            )
        );
        writeln!(
            loads,
            "{key},256,{},{},{:.11},{:.11}",
            std::str::from_utf8(&data)?.lines().count(),
            if trip.is_empty() { "none" } else { "W" },
            p.energy,
            p.position
        )?;
    }
    save(out, "processes", table)?;
    save(out, "outlet", loads)
}
