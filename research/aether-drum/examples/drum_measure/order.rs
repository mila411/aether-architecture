//! A clockless two-number outlet observer. Times and fields are retained
//! only by the surrounding laboratory.
use super::csv::{table, Check, Table};
use aether_drum::{
    apparatus::{Exposure, BIN, DOSE},
    drum::{Bridge, Profile},
    field::Grid,
    lab::{pair, read, trial},
};
use std::path::Path;
const HEADER:&str="n,length,distance,gap,dose,bend,bias,left,right,contrast,first_loss,order,coarse,fine,front,price,de,dp";

fn sweep(
    out: &mut Table,
    g: Grid,
    dist: f64,
    gap: f64,
    dose: f64,
    profile: Profile,
    bias: f64,
) -> Check {
    let source = if bias == 0. {
        pair(g, dist / 2., gap, dose, 1.)?
    } else {
        assert_eq!(dose, DOSE);
        Exposure {
            half: dist / 2.,
            gap,
            shift: 0.,
            bias,
        }
        .light(g, 0.)?
    };
    let r = trial(source, profile, Bridge::default(), gap.abs() + 1.)?;
    let first = usize::from(gap < 0.);
    let loss =
        (dose * (1. + if first == 0 { bias } else { -bias }) - r.ports[first]) / dose.powi(2);
    let bend = match profile {
        Profile::Cosine => "cosine",
        Profile::Linear => "linear",
    };
    row!(
        out,
        g.rate(),
        g.length(),
        dist,
        gap,
        dose,
        bend,
        bias,
        r.ports[0],
        r.ports[1],
        r.contrast() / dose.powi(2),
        loss,
        read(r.ports, BIN)?,
        read(r.ports, 2_f64.powi(-12))?,
        read(r.ports, 2_f64.powi(-36))?,
        r.stores.front,
        r.charge.price,
        r.de,
        r.dp
    );
    Ok(())
}
pub fn core(dir: &Path) -> Check {
    let g = Grid::new(64)?;
    let mut out = table(dir, "order", HEADER)?;
    for i in -32..=32 {
        sweep(&mut out, g, 2., i as f64 / 8., DOSE, Profile::Cosine, 0.)?;
    }
    for gap in [0., 1., 1.5, 2., 4.] {
        for bias in [-0.01, -0.005, -0.0005, 0.0005, 0.005, 0.01] {
            sweep(&mut out, g, 2., gap, DOSE, Profile::Cosine, bias)?;
        }
    }
    let mut out = table(dir, "return", HEADER)?;
    for length in [12, 16, 20] {
        let grid = Grid::ring(32, length)?;
        for gap in [2., 4., 6., 8., 10., 12., 14., 16., 18., 20., 22., 24.] {
            sweep(&mut out, grid, 2., gap, DOSE, Profile::Cosine, 0.)?;
        }
    }
    Ok(())
}

pub fn extend(dir: &Path) -> Check {
    let mut out = table(dir, "refinement", HEADER)?;
    for n in [16, 32, 64, 128, 256, 512] {
        let g = Grid::new(n)?;
        for dose in [DOSE, 1. / 64., 1. / 1024.] {
            for gap in [
                0., 0.5, 0.75, 1., 1.25, 1.5, 1.75, 2., 2.25, 2.5, 2.75, 3., 3.25, 4.,
            ] {
                if n < 512 || [0., 1., 1.5, 2., 2.5].contains(&gap) {
                    sweep(&mut out, g, 2., gap, dose, Profile::Cosine, 0.)?;
                }
            }
        }
    }
    let mut side = table(dir, "routes", HEADER)?;
    for n in [32, 64, 128] {
        for (length, dist) in [(12, 1.), (12, 4.), (16, 2.), (16, 4.), (16, 8.), (20, 3.)] {
            let g = Grid::ring(n, length)?;
            for profile in [Profile::Cosine, Profile::Linear] {
                let mut points = Vec::new();
                for centre in [dist, g.length() - dist, g.length() + dist] {
                    for d in [-1.25, -0.5, 0., 0.5, 1.25] {
                        let t = centre + d;
                        if t >= 0. && !points.contains(&t) {
                            points.push(t);
                        }
                    }
                }
                for gap in points {
                    sweep(&mut side, g, dist, gap, DOSE, profile, 0.)?;
                }
            }
        }
    }
    Ok(())
}
