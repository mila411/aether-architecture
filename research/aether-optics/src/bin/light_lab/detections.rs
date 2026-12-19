//! A reproducible classical count model, conditional on a fixed number of
//! detections. It samples the screen response, not a trajectory through a slit.
use crate::slits::Screen;
pub const COUNT: usize = 32_768;

/// One draw with shared random numbers for the three experimental settings.
pub struct Event {
    pub z: u16, // uniform across the translationally invariant direction
    pub row: [usize; 3],
}

// SplitMix64 for reproducible sampling, never used for keys or transport.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub fn sample(screen: &Screen) -> Vec<Event> {
    let mut rng = 0x616574686572;
    let mut sum = [0.; 3];
    let cdf: Vec<_> = screen
        .profile
        .iter()
        .map(|p| {
            for i in 0..3 {
                sum[i] += p[i];
            }
            sum
        })
        .collect();
    assert!(sum.iter().all(|x| x.is_finite() && *x > 0.));
    (0..COUNT)
        .map(|_| {
            let z = (next(&mut rng) >> 48) as u16;
            let u = (next(&mut rng) >> 11) as f64 / (1u64 << 53) as f64;
            let row = std::array::from_fn(|i| cdf.partition_point(|v| v[i] / sum[i] <= u));
            Event { z, row }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_follow_the_profile_and_dark_pixels_stay_dark() {
        let screen = Screen {
            ppw: 8,
            profile: vec![[1., 0., 1.], [3., 1., 0.], [0., 1., 0.]],
            maps: vec![],
            frames: vec![],
        };
        let hits = sample(&screen);
        let mut count = [0; 3];
        for e in hits {
            for (i, bin) in count.iter_mut().enumerate() {
                assert!(screen.profile[e.row[i]][i] > 0.);
                if e.row[i] == i {
                    *bin += 1;
                }
            }
        }
        assert!((count[0] as f64 / COUNT as f64 - 0.25).abs() < 0.01);
        assert!((count[1] as f64 / COUNT as f64 - 0.5).abs() < 0.01);
        assert_eq!(count[2], 0);
    }
}
