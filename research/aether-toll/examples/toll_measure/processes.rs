//! Launch the actual programs. Do not synthesize Ebb's answers.
use super::{save, Path, Result};
use aether_toll::{instrument::WORDS, observer::Preparation};
use std::{
    fmt::Write,
    io::Write as IoWrite,
    process::{Command, Stdio},
};

fn tool(bin: &Path, args: &[&str], input: &[u8]) -> Result<String> {
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    // The field transducer can produce more than a pipeful before it
    // reaches the end of its input. Drain both directions concurrently.
    let mut sink = child.stdin.take().unwrap();
    let result = std::thread::scope(|scope| -> Result<_> {
        let sender = scope.spawn(move || sink.write_all(input));
        let output = child.wait_with_output()?;
        sender.join().map_err(|_| "source thread failed")??;
        Ok(output)
    })?;
    if !result.status.success() {
        return Err(format!("failed {args:?}").into());
    }
    Ok(String::from_utf8(result.stdout)?)
}
fn label(s: &str) -> String {
    if s.is_empty() {
        "-".to_owned()
    } else {
        s.lines().collect::<Vec<_>>().join("_")
    }
}

pub fn gather(dir: &Path) -> Result<()> {
    let exe = std::env::current_exe()?;
    let bin = exe
        .parent()
        .and_then(Path::parent)
        .ok_or("missing binaries")?;
    let toll = bin.join("toll");
    let ebb = bin.join("ebb");
    let mut data = String::from(
        "n,history,from,records,same_bytes,word,passive,live,blows,work,retries,light\n",
    );
    for start in ["0", "2.375", "2.75", "4"] {
        let mut reference = None;
        for p in Preparation::ALL {
            let history = p.name();
            let tape = tool(&toll, &["expose", history, "2048", start], &[])?;
            let same = reference.get_or_insert_with(|| tape.clone()) == &tape;
            let events = tool(&toll, &["listen"], tape.as_bytes())?;
            let standby = tool(&ebb, &["standby", "1"], events.as_bytes())?;
            let active = tool(&toll, &["retry", history, "2048", start], &[])?;
            let mut lines = active.lines();
            let last = lines.next_back().ok_or("missing process ledger")?;
            let vals = last
                .split_whitespace()
                .skip(1)
                .map(|s| s.split_once('=').unwrap().1)
                .collect::<Vec<_>>();
            let words = lines
                .map(|l| l.replace(' ', "-"))
                .collect::<Vec<_>>()
                .join("_");
            writeln!(
                data,
                "2048,{history},{start},{},{same},{},{},{words},{}",
                tape.lines().count(),
                label(&events),
                label(&standby),
                vals.join(",")
            )?;
        }
    }
    save(dir, "standby", data)?;

    let mut gate = String::from("n,history,delay,rows,energy,emissions,read\n");
    for n in ["256", "2048"] {
        for word in WORDS {
            for delay in ["8", "8.25", "8.40625", "8.65625"] {
                let tape = tool(&toll, &["launch", word, delay, n], &[])?;
                let hits = tool(&toll, &["strike", n], tape.as_bytes())?;
                let rays = tool(&toll, &["field", n], tape.as_bytes())?;
                let read = tool(&toll, &["arrest"], rays.as_bytes())?;
                let energy = tape
                    .lines()
                    .map(|s| s.parse::<f64>().unwrap().powi(2))
                    .sum::<f64>()
                    / n.parse::<f64>()?;
                writeln!(
                    gate,
                    "{n},{word},{delay},{},{energy:.12},{},{}",
                    tape.lines().count(),
                    label(&hits),
                    label(&read)
                )?;
            }
        }
    }
    save(dir, "pipes", gate)
}
