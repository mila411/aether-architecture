//! The entire optical interface. Marks A and B label the two ends of
//! the ruler. M is the middle. Their clocks need no common zero.
pub const MARKS: [&str; 3] = ["a", "m", "b"];
pub const SAMPLES: usize = 25;
pub type Trace = [f64; SAMPLES];
pub type Film = [Option<Trace>; 3];

pub fn header() -> String {
    MARKS
        .into_iter()
        .flat_map(|m| (0..SAMPLES).map(move |i| format!("{m}{i}")))
        .collect::<Vec<_>>()
        .join(",")
}

/// Root mean square over a fixed interval of the local dial. Both
/// endpoints get half weight. An absent trace is never a measured zero.
pub fn rms(s: Trace) -> f64 {
    let sum: f64 = s.windows(2).map(|w| w[0] * w[0] + w[1] * w[1]).sum();
    (sum / (2 * (SAMPLES - 1)) as f64).sqrt()
}
