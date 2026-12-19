//! Two prescribed openings on the x=0 plane. Only the upper opening needs a
//! numerical solve: reflection in y gives the lower one by linear symmetry.

use aether_optics::Plane;
use std::f64::consts::{PI, TAU};

pub const LENGTH: usize = 16; // wavelengths from aperture to screen
pub const SEPARATION: usize = 6;
pub const END: usize = 28; // periods
const GATE: usize = 4;
const X_END: usize = 30;
const Y_HALF: usize = 28;
pub const PIXELS_PER_WAVE: usize = 8;
pub const FRAMES_PER_PERIOD: usize = 8;

pub struct Screen {
    pub ppw: usize,
    /// Profiles at x=16λ. Columns: upper, both in phase, both out of phase.
    pub profile: Vec<[f64; 3]>,
    /// Time-averaged 2D response for the same three configurations.
    pub maps: Vec<[f64; 3]>,
    /// Upper aperture E_z, every 1/8 of a period. Quantized only for display.
    pub frames: Vec<u8>,
}

impl Screen {
    pub fn center(&self) -> [f64; 3] {
        self.profile[self.profile.len() / 2]
    }

    pub fn first_minimum(&self) -> (f64, f64) {
        let half = &self.profile[self.profile.len() / 2..];
        let index = half
            .windows(3)
            .position(|w| w[0][1] > w[1][1] && w[1][1] <= w[2][1])
            .expect("no first interference minimum on the screen")
            + 1;
        (index as f64 / self.ppw as f64, half[index][1] / half[0][1])
    }
}

// Smoothly illuminated opening, 2λ wide, centered 3λ above the axis.
fn opening(s: f64) -> f64 {
    if s.abs() < 1.0 {
        (PI * s * 0.5).cos().powi(2)
    } else {
        0.0
    }
}

fn response(top: f64, bottom: f64) -> [f64; 3] {
    [top, top + bottom, top - bottom].map(|x| x * x)
}

pub fn simulate(ppw: usize, capture: bool) -> Screen {
    propagate(ppw, capture, 0.)
}

// The test can also drive both openings directly. In that case only the
// unmixed (first) column is used, as an independent check of superposition.
fn propagate(ppw: usize, capture: bool, lower_drive: f64) -> Screen {
    assert!(ppw >= 8 && ppw.is_multiple_of(2));
    let period = 3 * ppw / 2; // Courant 2/3
    let last = END * period;
    let center = Y_HALF * ppw;
    let span = LENGTH * ppw;
    let height = center * 2 + 1;
    let start = center - span / 2;
    // Even moving one cell per stencil update, no return from the outer
    // boundaries can reach the cropped square by the end of the exposure.
    assert!(2 * X_END * ppw - span > last);
    assert!(2 * center - (SEPARATION / 2 + 1) * ppw - span / 2 > last);
    let mut world = Plane::new(X_END * ppw + 1, height).unwrap();
    let mask: Vec<_> = (0..height)
        .map(|y| {
            let pos = (center as f64 - y as f64) / ppw as f64;
            let offset = SEPARATION as f64 / 2.;
            opening(pos - offset) + lower_drive * opening(pos + offset)
        })
        .collect();
    let mut drive = vec![0.; height];
    let mut profile = vec![[0.; 3]; span + 1];
    let side = LENGTH * PIXELS_PER_WAVE + 1;
    let mut maps = Vec::new();
    let mut frames = Vec::new();
    if capture {
        assert!(ppw.is_multiple_of(PIXELS_PER_WAVE) && period.is_multiple_of(FRAMES_PER_PERIOD));
        maps.resize(side * side, [0.; 3]);
        frames.reserve((END * FRAMES_PER_PERIOD + 1) * side * side);
    }
    for n in 0..=last {
        if n > 0 {
            let t = n as f64 / period as f64;
            let amplitude = (TAU * t).cos() * (PI / 4. * t.min(2.)).sin().powi(2);
            for (v, m) in drive.iter_mut().zip(&mask) {
                *v = amplitude * m;
            }
            world.step(&drive).unwrap();
        }
        let expose = n > last - GATE * period;
        let snapshot = capture && n % (period / FRAMES_PER_PERIOD) == 0;
        if !expose && !snapshot {
            continue;
        }
        for (dy, point) in profile.iter_mut().enumerate() {
            let a = world.row(start + dy).unwrap();
            let b = world.row(start + span - dy).unwrap();
            if expose {
                for (total, v) in point.iter_mut().zip(response(a[span], b[span])) {
                    *total += v;
                }
            }
            if !capture {
                continue;
            }
            let stride = ppw / PIXELS_PER_WAVE;
            if !dy.is_multiple_of(stride) {
                continue;
            }
            for x in (0..=span).step_by(stride) {
                if snapshot {
                    // Signed square-root companding preserves fine structure.
                    let code = a[x].signum() * a[x].abs().sqrt() * 110.0;
                    frames.push((128.0 + code.round()).clamp(1., 255.) as u8);
                }
                if expose {
                    let pixel = dy / stride * side + x / stride;
                    for (total, v) in maps[pixel].iter_mut().zip(response(a[x], b[x])) {
                        *total += v;
                    }
                }
            }
        }
    }
    for cell in profile.iter_mut().chain(&mut maps) {
        for total in cell {
            *total /= (GATE * period) as f64;
        }
    }
    Screen {
        ppw,
        profile,
        maps,
        frames,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compare values at exactly coincident sample locations using the full
    // (unquantized) screen profiles, with no interpolation or peak fitting.
    #[test]
    #[ignore = "fine grid, run in release mode"]
    fn screen_refinement() {
        fn difference(a: &Screen, b: &Screen) -> f64 {
            assert_eq!(a.ppw * 2, b.ppw);
            let squared: f64 = a
                .profile
                .iter()
                .zip(b.profile.iter().step_by(2))
                .map(|(p, q)| (p[1] - q[1]).powi(2))
                .sum();
            (squared / a.profile.len() as f64).sqrt()
        }
        let [coarse, medium, fine] = [16, 32, 64].map(|ppw| simulate(ppw, false));
        for run in [&coarse, &medium, &fine] {
            println!(
                "{} cells per wavelength, center {:.9}, first minimum {:?}",
                run.ppw,
                run.center()[1],
                run.first_minimum()
            );
        }
        let a = difference(&coarse, &medium);
        let b = difference(&medium, &fine);
        println!("RMS difference {a:.9} to {b:.9}, ratio {:.4}", a / b);
        assert!(a > 3. * b && b < 0.001);
    }

    #[test]
    fn opening_the_second_slit_changes_the_center_and_forms_a_dark_fringe() {
        let screen = simulate(8, false);
        let direct = propagate(8, false, 1.);
        for (p, q) in screen.profile.iter().zip(&direct.profile) {
            assert!((p[1] - q[0]).abs() < 1e-12);
        }
        let [single, pair, opposite] = screen.center();
        assert!(single > 0. && (pair / single - 4.).abs() < 1e-12);
        assert_eq!(opposite, 0.);
        let (position, ratio) = screen.first_minimum();
        assert!((position - 1.36).abs() < 0.15 && ratio < 0.05);
        for (p, q) in screen.profile.iter().zip(screen.profile.iter().rev()) {
            assert_eq!(p[1], q[1]);
            assert_eq!(p[2], q[2]);
            assert!((p[1] + p[2] - 2. * (p[0] + q[0])).abs() < 1e-12);
        }
    }
}
