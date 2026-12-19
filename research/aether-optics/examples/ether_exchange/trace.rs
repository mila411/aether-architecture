//! The only data carried from the two instruments into the reader.
pub const RATE: usize = 32;
pub const LEN: usize = 2 * RATE;
pub type Trace = [f64; LEN];

pub fn single_header() -> String {
    (1..=LEN)
        .map(|i| format!("s{i}"))
        .collect::<Vec<_>>()
        .join(",")
}
