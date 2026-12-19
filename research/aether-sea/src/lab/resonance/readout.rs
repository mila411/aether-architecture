//! Compare measured photons alone. No grain, schedule or seed is available.
use crate::{lab::origin::optical, Check};
use aether_sea::origin::Exposure;

fn extra(trace: &[Exposure]) -> Check<Option<usize>> {
    let mut second = None;
    for (k, e) in trace.iter().enumerate() {
        if e.sent[0] != 1.
            || e.sent[2] != 0.
            || !matches!(e.sent[1], 0. | 1.)
            || !e.received.iter().all(|v| v.is_finite() && *v >= 0.)
        {
            return Err("invalid optical exposure".into());
        }
        if k == 0 && e.sent[1] != 1. {
            return Err("missing launch".into());
        }
        if k > 0 && e.sent[1] == 1. && second.replace(k).is_some() {
            return Err("more than one extra probe".into());
        }
    }
    Ok(second)
}

fn present<T: ToString>(v: Option<T>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}

pub(super) fn compare() -> Check {
    let [a, b] = optical::pair()?;
    let (ka, kb) = (extra(&a)?, extra(&b)?);
    let both = a.iter().zip(&b);
    let shared = both.clone().take_while(|(x, y)| x == y).count();
    let sent = both.clone().position(|(x, y)| x.sent != y.sent);
    let seen = both.clone().position(|(x, y)| x.received != y.received);
    let equal = sent.map(|k| seen.is_none_or(|j| j > k));
    println!("intervals,second_a,second_b,same_records,first_out_difference,first_in_difference,same_input_at_split");
    println!(
        "{},{},{},{shared},{},{},{}",
        a.len() - 1,
        present(ka),
        present(kb),
        present(sent),
        present(seen),
        present(equal)
    );
    Ok(())
}
