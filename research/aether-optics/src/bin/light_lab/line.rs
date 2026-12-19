use aether_optics::{Detector, Field, Line, C};
use std::f64::consts::{PI, SQRT_2, TAU};

pub const PPW: usize = 24;
pub const WAVELENGTH_NM: f64 = 600.0;
pub const DX_NM: f64 = WAVELENGTH_NM / PPW as f64;
pub const TICK_FS: f64 = DX_NM * 1.0e6 / C;
pub const LAST: usize = PPW * 24;
pub const WIDTH: usize = PPW * 6;
pub const CROSSING: usize = (LAST + WIDTH) / 2;
pub const X: usize = 180;
pub const Y: usize = 396;
pub const PROBE: usize = 432;
pub const GATES: usize = 15;

fn pulse(t: usize) -> f64 {
    if t >= WIDTH {
        return 0.;
    }
    let window = (PI * t as f64 / WIDTH as f64).sin().powi(2);
    window * (TAU * (t as f64 - WIDTH as f64 / 2.) / PPW as f64).cos()
}

pub struct Crossing {
    // Exact translation permits lossless animation from a single profile.
    pub pulse: Vec<f64>,
    /// tick, E_y at midpoint, cB_z, normalized global energy, E_right,y at X, E_right,y at Y.
    pub trace: Vec<[f64; 6]>,
}

pub fn crossing() -> Crossing {
    let mut line = Line::new(LAST + 1).unwrap();
    let mut shape = Vec::new();
    let mut trace = Vec::new();
    for t in 0..=LAST + WIDTH {
        if t > 0 {
            let input = Field { y: pulse(t), z: 0. };
            line.step(input, input.scaled(-1.)).unwrap();
        }
        if t == WIDTH {
            shape = (0..=WIDTH)
                .rev()
                .map(|x| line.at(x).unwrap().right.y)
                .collect();
        }
        for x in 0..=LAST {
            let s = line.at(x).unwrap();
            assert_eq!(s.right.y, pulse(t.saturating_sub(x)));
            assert_eq!(s.right.y, -line.at(LAST - x).unwrap().left.y);
        }
        let mid = line.at(LAST / 2).unwrap();
        trace.push([
            t as f64,
            mid.electric().y,
            mid.magnetic_c().z,
            line.energy(),
            line.at(X).unwrap().right.y,
            line.at(Y).unwrap().right.y,
        ]);
    }
    // Both sources are off by WIDTH. Neither wave exits before LAST.
    let e = trace[WIDTH][3];
    assert!(e > 0. && trace[WIDTH..=LAST].iter().all(|v| (v[3] - e).abs() < 1e-11));
    assert_eq!(trace[CROSSING][1], 0.);
    assert_eq!(trace[CROSSING][2], 2.);
    assert_eq!(trace[LAST + WIDTH][3], 0.);
    Crossing {
        pulse: shape,
        trace,
    }
}

/// Compare mixed illumination and a separate control with only source B active.
#[derive(Debug)]
pub struct Gate {
    pub tick: usize,
    pub ideal: f64,
    pub bare: f64,
    pub control: f64,
    pub filtered: f64,
    pub saturated: bool,
    pub contributions: [[f64; 2]; PPW],
}

pub struct Trial {
    pub ratio: f64,
    pub mode: &'static str,
    pub gates: Vec<Gate>,
}

pub fn trials() -> Vec<Trial> {
    let mut trials = Vec::new();
    for ratio in [10., 1.] {
        for (mode, axis) in [
            ("orthogonal", Field { y: 0., z: 1. }),
            ("aligned", Field { y: 1., z: 0. }),
            ("opposite", Field { y: -1., z: 0. }),
        ] {
            trials.push(Trial {
                ratio,
                mode,
                gates: glare(ratio, axis),
            });
        }
    }
    trials
}

fn glare(ratio: f64, axis: Field) -> Vec<Gate> {
    let mut both = Line::new(PROBE + 1).unwrap();
    let mut bright_only = Line::new(PROBE + 1).unwrap();
    let mut bare = Detector::new(PPW, None, 4.).unwrap();
    let mut control = bare.clone();
    let mut filtered = Detector::new(PPW, Some(0.), 4.).unwrap();
    let mut result = Vec::new();
    let mut contributions = [[0.; 2]; PPW];
    for t in 1..=PROBE + GATES * PPW {
        // Finite trains with zero crossings at the switches. Both sources
        // have stopped before even the front reaches the detector.
        let cycle = (t - 1) / PPW;
        let amp = SQRT_2 * (TAU * (t % PPW) as f64 / PPW as f64).sin();
        let weak = if cycle < GATES { amp } else { 0. };
        let strong = if (5..10).contains(&cycle) {
            ratio * amp
        } else {
            0.
        };
        let input_b = axis.scaled(strong);
        both.step(Field { y: weak, z: 0. } + input_b, Field::ZERO)
            .unwrap();
        bright_only.step(input_b, Field::ZERO).unwrap();
        if t <= PROBE {
            continue;
        }
        let e = both.at(PROBE).unwrap().electric();
        let reference = bright_only.at(PROBE).unwrap().electric();
        contributions[(t - PROBE - 1) % PPW] = [e.y - reference.y, reference.y + reference.z];
        let a = bare.observe(e).unwrap();
        let b = control.observe(reference).unwrap();
        let c = filtered.observe(e).unwrap();
        if let (Some(a), Some(b), Some(c)) = (a, b, c) {
            result.push(Gate {
                tick: t,
                ideal: a.mean_square,
                bare: a.reading,
                control: b.reading,
                filtered: c.reading,
                saturated: a.saturated,
                contributions,
            });
        }
    }
    assert_eq!(result.len(), GATES);
    for (i, g) in result.iter().enumerate() {
        let bright = (5..10).contains(&i);
        let k = if bright { ratio } else { 0. };
        let projection = (1. + k * axis.y).powi(2);
        let expected = 1. + k * k + 2. * k * axis.y;
        assert!((g.ideal - expected).abs() < 1e-12);
        assert!((g.bare - expected.min(4.)).abs() < 1e-12);
        assert!((g.filtered - projection.min(4.)).abs() < 1e-12);
        assert!((g.control - (k * k).min(4.)).abs() < 1e-12);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pulse_at_a_remote_point_is_the_delayed_source_even_after_crossing() {
        let exp = crossing();
        for (i, v) in exp.trace.iter().enumerate() {
            for (x, actual) in [(X, v[4]), (Y, v[5])] {
                let expected = i
                    .checked_sub(x)
                    .and_then(|t| exp.pulse.get(t))
                    .copied()
                    .unwrap_or_default();
                assert_eq!(expected, actual);
            }
        }
    }

    #[test]
    fn filtered_and_bare_probes_are_compared_on_the_same_exposures() {
        let all = trials();
        let records = &all[0].gates;
        for (exp, expected) in all.iter().zip([101., 121., 81., 2., 4., 0.]) {
            assert!((exp.gates[7].ideal - expected).abs() < 1e-12);
        }
        assert_eq!(records[0].tick, PROBE + PPW);
        assert_eq!(records.last().unwrap().tick, PROBE + GATES * PPW);
    }
}
