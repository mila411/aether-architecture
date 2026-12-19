//! The offline decoder accepts only ordered local readings. There is no
//! checkpoint path, material state or laboratory clock in this format.
use super::Result;
use aether_optics::ether::recorder::{Reception, Trace, SAMPLES};
use std::{fmt::Write, io::Read};

const HEADER: &str = "station,turn,tilt";
const LIMIT: u64 = 256 * 1024;

pub fn export(answer: &Reception) -> String {
    let mut text = HEADER.to_string();
    for (i, t) in answer.pilots.iter().chain(&answer.records).enumerate() {
        for j in 0..SAMPLES {
            write!(text, "\n{i},{:.3},", (j + 1) as f64 / 8.).unwrap();
            if let Some(trace) = t {
                write!(text, "{:.17e}", trace.0[j]).unwrap();
            }
        }
    }
    text
}

pub fn decode(input: impl Read) -> Result<Reception> {
    let mut text = String::new();
    input.take(LIMIT + 1).read_to_string(&mut text)?;
    if text.len() > LIMIT as usize {
        return Err("dial record too large".into());
    }
    let mut rows = text.lines();
    if rows.next() != Some(HEADER) {
        return Err("expected station,turn,tilt".into());
    }
    let mut traces = Vec::new();
    let mut sample = [0.; SAMPLES];
    let mut valid = 0;
    let mut pos = 0;
    for row in rows {
        let mut fields = row.split(',');
        if fields.next().and_then(|x| x.parse::<usize>().ok()) != Some(traces.len())
            || fields.next().and_then(|x| x.parse::<f64>().ok()) != Some((pos + 1) as f64 / 8.)
        {
            return Err("missing or unordered observation".into());
        }
        let raw = fields.next().ok_or("missing tilt")?;
        if fields.next().is_some() {
            return Err("unexpected observation column".into());
        }
        if !raw.is_empty() {
            let tilt: f64 = raw.parse()?;
            if !tilt.is_finite() {
                return Err("non-finite tilt".into());
            }
            sample[pos] = tilt;
            valid += 1;
        }
        pos += 1;
        if pos == SAMPLES {
            if valid != 0 && valid != SAMPLES {
                return Err("partial dial".into());
            }
            traces.push((valid == SAMPLES).then_some(Trace(sample)));
            valid = 0;
            pos = 0;
        }
    }
    if pos != 0 || !(4..=259).contains(&traces.len()) {
        return Err("incomplete observation".into());
    }
    let records = traces.split_off(3);
    Ok(Reception {
        pilots: traces.try_into().unwrap(),
        records,
    })
}
