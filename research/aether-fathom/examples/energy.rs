#![forbid(unsafe_code)]
//! Post hoc laboratory test. Never send these times, positions or energies to
//! the distance reader. The trajectory of the window depends on just the two
//! recorded endpoints, even when the largest energy moves somewhere else.
use aether_fathom::{bench::*, ruler::*};
use std::f64::consts::PI;

const LARGE: usize = 30;
const SMALL: usize = 10;

/// Prefix sums include the boundary half bonds. Only sampled sites inside
/// the guide contribute. A missing part of a boundary window contains zero.
fn share(sums: &[f64], x: usize, radius: usize) -> f64 {
    let n = sums.len() - 1;
    (sums[(x + radius + 1).min(n)] - sums[x.saturating_sub(radius)]) / sums[n]
}

struct Frame {
    empty: bool,
    wide: [f64; POINTS],
    narrow: [f64; POINTS],
}
struct End {
    step: usize,
    /// Fractions in all stationary windows at this endpoint.
    wide: Vec<f64>,
}
fn replay(lane: Lane) -> (Vec<Frame>, Vec<End>) {
    let setup = Setup::default();
    assert_eq!(setup.law.h, 0.1);
    let (mut a, start, _) = setup.start(lane);
    let base = a.origin() + FIRST;
    let mut ends: Vec<Option<End>> = (0..POINTS).map(|_| None).collect();
    let mut frames = vec![];
    let mut found = 0;
    let n = a.sites.len();
    let mut sums = vec![0.; n + 1];
    for t in start..=setup.steps() {
        if found == 0 && a.sites[base..base + POINTS].iter().all(|v| v.q.abs() < PI) {
            a.step();
            continue;
        }
        let mut empty = true;
        for j in 0..n {
            sums[j + 1] = sums[j] + a.energy_at(j);
            empty &= a.sites[j].q.abs() < PI;
        }
        for (j, end) in ends.iter_mut().enumerate() {
            if end.is_none() && a.sites[base + j].q.abs() >= PI {
                *end = Some(End {
                    step: t,
                    wide: (0..n).map(|x| share(&sums, x, LARGE)).collect(),
                });
                found += 1;
            }
        }
        frames.push(Frame {
            empty,
            wide: std::array::from_fn(|x| share(&sums, base + x, LARGE)),
            narrow: std::array::from_fn(|x| share(&sums, base + x, SMALL)),
        });
        if found == POINTS {
            break;
        }
        a.step();
    }
    (frames, ends.into_iter().map(Option::unwrap).collect())
}

/// A single fixed window must fit both endpoints. This maximum is an upper
/// bound for its worst fraction on the entire trip, even off the tap range.
fn fixed(a: &End, b: &End) -> f64 {
    a.wide
        .iter()
        .zip(&b.wide)
        .map(|(&x, &y)| x.min(y))
        .fold(0., f64::max)
}

fn main() {
    println!("lane,site_a,tenths,first_a,first_b,min_wide,min_narrow,weakest_step,empty_steps,min_empty,fixed_bound");
    for lane in LANES {
        let (frames, ends) = replay(lane);
        let origin = ends.iter().map(|r| r.step).min().unwrap();
        for x in (0..=40).step_by(5) {
            for d in 1..=120 {
                let a = &ends[x];
                let b = &ends[x + d];
                // True for these recorded endpoints. No assumption of a
                // monotone first crossing outside this measured grid.
                assert!(b.step > a.step);
                let span = b.step - a.step;
                let (mut wide, mut narrow, mut empty) = (1_f64, 1_f64, 1_f64);
                let (mut step, mut count) = (a.step, 0);
                for t in a.step..=b.step {
                    let frame = &frames[t - origin];
                    // Round to the nearest site. A tie goes to the right.
                    let j = x + (d * (t - a.step) + span / 2) / span;
                    if frame.wide[j] < wide {
                        step = t;
                        wide = frame.wide[j];
                    }
                    narrow = narrow.min(frame.narrow[j]);
                    if frame.empty {
                        count += 1;
                        empty = empty.min(frame.wide[j]);
                    }
                }
                if count == 0 {
                    empty = -1.
                }
                println!(
                    "{},{},{d},{},{},{wide},{narrow},{step},{count},{empty},{}",
                    lane.id,
                    FIRST + x,
                    a.step,
                    b.step,
                    fixed(a, b)
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_reader_cannot_chase_a_peak() {
        let a = End {
            step: 1,
            wide: vec![0.8, 0.45, 0.2],
        };
        let b = End {
            step: 2,
            wide: vec![0.2, 0.45, 0.8],
        };
        assert_eq!(fixed(&a, &b), 0.45);
        let sums = [0., 1., 2., 3., 4.];
        assert_eq!(share(&sums, 0, 1), 0.5);
        assert_eq!(share(&sums, 2, 1), 0.75);
        assert_eq!(share(&sums, 3, 1), 0.5);
    }
}
