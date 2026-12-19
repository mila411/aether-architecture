//! Reduce one later illumination at a time. Works with rustc alone.
//! No simulation, calibration set, timestamps, positions or history labels.
#![forbid(unsafe_code)]
#[path = "ether_eye/record.rs"]
mod record;
// Only tests can compare a completed reading against laboratory data.
#[cfg(test)]
#[path = "ether_eye/archive.rs"]
mod archive;
use record::{rms, Film, SAMPLES};
use std::io::{self, BufRead};

type Result<T = ()> = std::result::Result<T, &'static str>;

fn parse(line: &str) -> Result<Film> {
    let mut fields = line.split(',');
    let mut film = [None; 3];
    for mark in &mut film {
        let mut trace = [0.; SAMPLES];
        let mut missing = 0;
        for sample in &mut trace {
            let s = fields.next().ok_or("short record")?;
            if s.is_empty() {
                missing += 1;
                continue;
            }
            *sample = s.parse::<f64>().map_err(|_| "bad tilt")?;
            if !(-1.0..=1.0).contains(sample) {
                return Err("tilt out of bounds");
            }
        }
        match missing {
            0 => *mark = Some(trace),
            SAMPLES => (),
            _ => return Err("partial record"),
        }
    }
    if fields.next().is_some() {
        return Err("extra fields");
    }
    Ok(film)
}

fn summary(film: Film, quantum: f64) -> [Option<f64>; 8] {
    let measured = film.map(|mark| {
        mark.map(|mut s| {
            if quantum > 0. {
                for x in &mut s {
                    *x = (*x / quantum).round() * quantum;
                }
            }
            s
        })
    });
    let [a, m, b] = measured.map(|mark| mark.map(rms));
    let mut parity_error = None;
    let mut contrast = None;
    let mut middle = None;
    if let ([Some(left), _, Some(right)], Some(a), Some(b)) = (measured, a, b) {
        let mean = 0.5 * (a + b);
        if mean > 0. {
            contrast = Some((b - a) / mean);
            middle = m.map(|m| m / mean);
            // Test both mirror parities. The reader need not be told
            // which kind of illumination was sent.
            let diff = |sign: f64| rms(std::array::from_fn(|i| left[i] - sign * right[i]));
            parity_error = Some(diff(1.).min(diff(-1.)) / mean);
        }
    }
    let peak = measured[1].map(|s| {
        s.into_iter()
            .fold(0_f64, |p, x| if x.abs() > p.abs() { x } else { p })
    });
    // Four steps of 1/32 turn after this receiver's own threshold crossing.
    let m4 = measured[1].map(|s| s[4]);
    [a, m, b, contrast, middle, parity_error, peak, m4]
}

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let quantum = args
        .next()
        .map_or(Ok(0.), |s| s.parse::<f64>())
        .map_err(|_| "bad quantisation step")?;
    if args.next().is_some() || !(quantum == 0. || (1e-16..=1.).contains(&quantum)) {
        return Err("usage: eye_read [tilt_step]");
    }
    let mut lines = io::stdin().lock().lines();
    if lines
        .next()
        .ok_or("missing header")?
        .map_err(|_| "header")?
        != record::header()
    {
        return Err("expected only the three local traces");
    }
    println!("a_rms,m_rms,b_rms,contrast,relative_middle,parity_error,signed_middle_peak,m4");
    for line in lines {
        let row = summary(parse(&line.map_err(|_| "read error")?)?, quantum);
        println!(
            "{}",
            row.map(|x| x.map_or(String::new(), |x| format!("{x:.12e}")))
                .join(",")
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_mark_is_not_zero_and_the_arms_are_exchangeable() {
        let a = [0.001; SAMPLES];
        let b = [0.003; SAMPLES];
        let absent = summary([Some(a), None, Some(b)], 0.);
        assert!((absent[3].unwrap() - 1.).abs() < 1e-14);
        assert!((absent[5].unwrap() - 1.).abs() < 1e-14);
        let odd = summary([Some(a), None, Some(a.map(|x| -x))], 0.);
        assert_eq!(odd[5], Some(0.));
        assert_eq!(absent[1], None);
        assert_eq!(absent[4], None);
        assert_eq!(absent[7], None);
        let present = summary([Some(b), Some([1e-7; SAMPLES]), Some(a)], 1e-5);
        assert!((present[3].unwrap() + 1.).abs() < 1e-14);
        assert_eq!(present[4], Some(0.));
        assert_eq!(present[7], Some(0.));
        let mut trace = [-0.3; SAMPLES];
        trace[4] = 0.15;
        let signed = summary([None, Some(trace), None], 0.);
        assert_eq!(signed[6], Some(-0.3));
        assert_eq!(signed[7], Some(0.15));
        let lost = summary([None, Some(a), Some(b)], 0.);
        assert!(lost[1].is_some() && lost[3].is_none() && lost[4].is_none());
    }

    #[test]
    fn never_accept_lab_columns_partial_traces_or_impossible_tilts() {
        let line = ["0.1"; 3 * SAMPLES].join(",");
        assert_eq!(parse(&line).unwrap(), [Some([0.1; SAMPLES]); 3]);
        assert_eq!(parse(&[""; 3 * SAMPLES].join(",")).unwrap(), [None; 3]);
        assert!(parse(&format!("{line},0")).is_err());
        for invalid in ["", "NaN", "-inf", "1.02", "old"] {
            assert!(parse(&line.replacen("0.1", invalid, 1)).is_err());
        }
    }
}
