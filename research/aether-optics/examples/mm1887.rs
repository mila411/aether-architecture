//! Replay the published, already averaged readings alongside synthetic turns.
//! The endpoint drift removal and Fourier estimate are our own extra steps.
use aether_optics::{ArmLaw, Material, Michelson, Wind};
use std::f64::consts::TAU;

// Michelson & Morley, Am. J. Sci. 34 (1887), p. 340, "Mean in w. l.".
// https://en.wikisource.org/wiki/Page:On_the_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether.djvu/8
// Thousandths of a fringe. The 17th mark repeats the first after one turn.
const NOON: [u16; 17] = [
    862, 832, 824, 788, 754, 762, 758, 756, 706, 692, 686, 688, 688, 678, 672, 628, 616,
];
const EVENING: [u16; 17] = [
    1026, 1038, 1050, 1078, 1076, 1082, 1086, 1074, 1068, 1086, 1076, 1084, 1100, 1136, 1144, 1154,
    1172,
];

fn angle(j: usize, direction: f64) -> f64 {
    direction * TAU * j as f64 / 16.
}

fn synthetic(wind: Wind, law: ArmLaw) -> Result<[f64; 17], &'static str> {
    let mm = Michelson::new(Material::REFERENCE, wind, 11., 550e-9, law)?;
    let mut samples = [0.; 17];
    for (j, sample) in samples.iter_mut().enumerate() {
        *sample = mm.observe(angle(j, 1.))?.fringes;
    }
    Ok(samples)
}

struct Reduction {
    folded: [f64; 9],
    residual: [f64; 9],
    cosine: f64,
    sine: f64,
}

impl Reduction {
    fn peak_to_peak(&self) -> f64 {
        2. * self.cosine.hypot(self.sine)
    }

    fn component(&self, theta: f64) -> f64 {
        self.cosine * (2. * theta).cos() + self.sine * (2. * theta).sin()
    }
}

fn reduce(samples: [f64; 17], direction: f64) -> Reduction {
    // The published "Final mean" pairs opposite positions.
    let folded: [f64; 9] = std::array::from_fn(|j| (samples[j] + samples[j + 8]) * 0.5);
    let residual =
        std::array::from_fn(|j| folded[j] - folded[0] - (folded[8] - folded[0]) * j as f64 / 8.);
    // Two cycles per full turn. Do not count the repeated endpoint twice.
    let (mut cosine, mut sine) = (0., 0.);
    for (j, r) in residual[..8].iter().enumerate() {
        let (s, c) = (2. * angle(j, direction)).sin_cos();
        cosine += r * c / 4.;
        sine += r * s / 4.;
    }
    Reduction {
        folded,
        residual,
        cosine,
        sine,
    }
}

fn main() -> Result<(), &'static str> {
    let wind = Wind::new(1e-4, 0.)?;
    let readings = |row: [u16; 17]| row.map(|m| m as f64 / 1000.);
    println!("series,angle_deg,first,opposite,folded,residual,second_harmonic,peak_to_peak");
    for (name, direction, samples) in [
        ("noon", 1., readings(NOON)),
        ("evening", -1., readings(EVENING)),
        ("rigid", 1., synthetic(wind, ArmLaw::Rigid)?),
        ("still", 1., synthetic(Wind::STILL, ArmLaw::Rigid)?),
        ("contracted", 1., synthetic(wind, ArmLaw::Contracted)?),
    ] {
        let data = reduce(samples, direction);
        for j in 0..=8 {
            let theta = angle(j, direction);
            println!(
                "{name},{:.1},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                theta.to_degrees(),
                samples[j],
                samples[j + 8],
                data.folded[j],
                data.residual[j],
                data.component(theta),
                data.peak_to_peak()
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_pairs_reproduce_both_printed_final_means() {
        for (data, dir, printed, span) in [
            (
                NOON,
                1.,
                [784, 762, 755, 738, 721, 720, 715, 692, 661],
                0.023133905984,
            ),
            (
                EVENING,
                -1.,
                [1047, 1062, 1063, 1081, 1088, 1109, 1115, 1114, 1120],
                0.012505375104,
            ),
        ] {
            let r = reduce(data.map(|x| x as f64 / 1000.), dir);
            for (value, reference) in r.folded.into_iter().zip(printed) {
                assert!((value - reference as f64 / 1000.).abs() < 1e-14);
            }
            assert!((r.peak_to_peak() - span).abs() < 1e-12);
        }
    }

    #[test]
    fn recover_both_quadratures_in_the_presence_of_drift_and_a_first_harmonic() {
        for dir in [1., -1.] {
            let r = reduce(
                std::array::from_fn(|j| {
                    let t = angle(j, dir);
                    4. + 0.1 * j as f64 + t.cos() + 0.12 * (2. * t).cos() - 0.16 * (2. * t).sin()
                }),
                dir,
            );
            assert!((r.cosine - 0.12).abs() < 1e-14);
            assert!((r.sine + 0.16).abs() < 1e-14);
            assert!((r.peak_to_peak() - 0.4).abs() < 1e-14);
        }
    }

    #[test]
    fn identical_estimator_for_rigid_and_null_controls() {
        let w = Wind::new(1e-4, 0.).unwrap();
        for (wind, law, span) in [
            (w, ArmLaw::Rigid, 0.400000005),
            (w, ArmLaw::Contracted, 0.),
            (Wind::STILL, ArmLaw::Rigid, 0.),
        ] {
            let result = reduce(synthetic(wind, law).unwrap(), 1.);
            assert!((result.peak_to_peak() - span).abs() < 1e-14);
        }
    }
}
