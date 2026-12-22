use aether_span::readout::*;
use std::io::{self, BufRead, Read};

pub fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}
pub fn line(r: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut buf = String::new();
    let n = r.take(1024).read_line(&mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if n >= 1024 {
        return Err(invalid("message too long"));
    }
    Ok(Some(buf.trim_end_matches(['\r', '\n']).to_owned()))
}
pub fn code(c: [Change; 2]) -> String {
    c.map(Change::code).into_iter().collect()
}
pub fn encode(i: Input) -> String {
    let part = |m: Option<Mark>| {
        m.map(|Mark([x, y, z])| format!("{x}|{y}|{z}"))
            .unwrap_or_else(|| "_".into())
    };
    format!("{}~{}", part(i.trace), part(i.now))
}
pub fn decode(s: &str) -> io::Result<Input> {
    fn triple(s: &str) -> io::Result<Option<Mark>> {
        if s == "_" {
            return Ok(None);
        }
        let mut a = s.split('|');
        let mut item = || {
            a.next()
                .and_then(|x| x.parse::<u16>().ok())
                .ok_or_else(|| invalid("bad bin"))
        };
        let m = Mark([item()?, item()?, item()?]);
        if a.next().is_some() {
            return Err(invalid("extra bin"));
        }
        Ok(Some(m))
    }
    let (t, n) = s
        .split_once('~')
        .ok_or_else(|| invalid("expected trace~now"))?;
    let input = Input {
        trace: triple(t)?,
        now: triple(n)?,
    };
    if encode(input) != s {
        return Err(invalid("noncanonical record"));
    }
    Ok(input)
}
