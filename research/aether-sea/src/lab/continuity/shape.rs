//! Is the double peak in the medium itself? No brightness threshold,
//! aperture, peak tracking or colour is involved in this measurement.
use super::*;

struct Axis {
    angle: f64,
    first: f64,
    second: f64,
    curvature: f64,
    asymmetry: f64,
}

impl Axis {
    fn measure(f: &Motion, law: Law) -> Result<Self> {
        let angle = f.mean_phase();
        let (mut curvature, mut asymmetry) = (0., 0_f64);
        let mut r = [0.; 3];
        for (m, [x, y]) in f.moments().into_iter().enumerate().skip(1) {
            let k = m as f64;
            let (s, c) = (k * angle).sin_cos();
            let real = x * c + y * s;
            if m < 3 {
                r[m] = real;
            }
            asymmetry = asymmetry.max((y * c - x * s).abs());
            curvature -= 2. * k * k * real;
        }
        let response = match law.response {
            Response::Constant => 1.,
            Response::Instant => r[1].powi(4),
            Response::Delayed(_) => f.strain().ok_or("missing response")?.powi(2),
        };
        Ok(Self {
            angle,
            first: law.first * r[1],
            second: law.second * response * r[2],
            curvature,
            asymmetry,
        })
    }

    fn slope(&self) -> f64 {
        -self.first - 2. * self.second
    }

    // Candidate zero-current profile for the measured moments, also
    // evaluated far from equilibrium as a falsifiable comparison.
    fn write(&self, name: &str, why: &str, run: &Run) -> Result {
        const N: usize = 2048;
        if self.asymmetry > 1e-10 {
            return Err("zero-current comparison requires reflection symmetry");
        }
        let f = &run.field;
        let d = run.setup.law.diffusion;
        let (a, b) = (self.first, self.second);
        let phase = |i: usize| i as f64 * TAU / N as f64;
        let weight = |x: f64| ((a * x.cos() + 0.5 * b * (2. * x).cos()) / d).exp();
        let mean = (0..N).map(|i| weight(phase(i))).sum::<f64>() / N as f64;
        let (mut current, mut advect, mut error) = (0_f64, 0_f64, 0_f64);
        let mut high = (0., 0.);
        for i in 0..N {
            let x = phase(i);
            let p = f.intensity(self.angle + x);
            let drift = -p * (a * x.sin() + b * (2. * x).sin());
            let j = drift - d * f.gradient(self.angle + x);
            current = current.max(j.abs());
            advect = advect.max(drift.abs());
            error = error.max((p - weight(x) / mean).abs());
            if i <= N / 2 && p > high.1 {
                high = (x, p);
            }
        }
        let expected = if self.slope() > 0. && b < 0. {
            Some((-a / (2. * b)).acos())
        } else {
            None
        };
        let actual = (f.coherence() > 0.).then_some(high.0);
        println!("{name},{why},{},{},{},{a:.12},{b:.12},{:.12},{:.12},{:.12},{:.12},{},{},{advect:.8e},{current:.8e},{error:.8e},{:.4e}",
            f.order(),1./run.setup.rate as f64,run.time(),self.slope(),self.curvature,
            f.intensity(self.angle),high.1,value(actual),value(expected),self.asymmetry);
        Ok(())
    }
}

pub(super) fn run() -> Result {
    println!("case,sample,order,dt,t,first,second,slope,curvature,centre,max,offset,stationary_offset,drift,current,profile_error,odd");
    for name in ["instant", "fine", "single", "delayed", "wash", "flat"] {
        let mut cfg = bare::setup(Quiet);
        match name {
            "fine" => {
                cfg.order = 64;
                cfg.rate = 400;
                cfg.phase = 0.73;
                cfg.law.spin = -2.;
            }
            "single" => cfg.law.second = 0.,
            "delayed" => cfg.law = Law::delayed(),
            _ => {}
        }
        let mut run = cfg.start()?;
        let mut last = Axis::measure(&run.field, cfg.law)?;
        last.write(name, "start", &run)?;
        for k in 1..=96 * cfg.rate {
            // One controlled remix. Even the valley and dim regions are
            // included. No sign, chosen successor or reference angle.
            run.field.step(1. / cfg.rate as f64, Drive::default())?;
            run.step = k;
            if k == 12 * cfg.rate && matches!(name, "wash" | "flat") {
                Axis::measure(&run.field, cfg.law)?.write(name, "before", &run)?;
                let keep = if name == "flat" { 0. } else { 0.01 };
                let mut z = run.field.moments();
                for v in &mut z[1..] {
                    *v = [v[0] * keep, v[1] * keep];
                }
                run.field = Motion::from_moments(cfg.law, &z, None)?;
                last = Axis::measure(&run.field, cfg.law)?;
                last.write(name, "after", &run)?;
                continue;
            }
            let axis = Axis::measure(&run.field, cfg.law)?;
            let reason = if (last.curvature > 0.) != (axis.curvature > 0.) {
                Some("curvature")
            } else if (last.slope() > 0.) != (axis.slope() > 0.) {
                Some("slope")
            } else if [
                4.5, 5., 5.25, 5.3, 5.45, 6., 8., 10., 12., 12.5, 13., 14., 15., 16., 17., 18.,
                20., 24., 32., 64., 96.,
            ]
            .contains(&run.time())
            {
                Some("fixed")
            } else {
                None
            };
            if let Some(why) = reason {
                axis.write(name, why, &run)?;
            }
            last = axis;
        }
    }
    Ok(())
}
