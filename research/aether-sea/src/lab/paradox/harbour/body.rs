//! Keep a *single* calibration bank from the original two-clock world.
//! Rotate or translate the entire preparation, including support velocity.
//! The baseline itself is resubstitution, never a held-out success.
use super::{atlas, drift_along, Check, Dials, Schedule, Trial, COUNT, PER_TURN};
use aether_sea::instruments::Exposure;

const WINDS: [f64; 3] = [-0.25, 0., 0.25];
const QUANTUM: f64 = 1e-8;

#[derive(Clone, Copy)]
struct Setting {
    trial: Trial,
    axis: [f64; 2],
    shift: f64,
    schedule: Schedule,
}
impl Setting {
    // A subcell translation samples the compact impulse at new
    // radii. At launch w and its gradients vanish, so the optical
    // energy is exactly rho h^2 sum(p_w^2)/2, independent of wind.
    fn flash_energy(self) -> Check<f64> {
        Ok(self
            .trial
            .placed(false, self.axis, self.shift)?
            .sea()
            .budget()
            .wave)
    }

    fn matched(mut self, reference: Self) -> Check<Self> {
        let target = reference.flash_energy()?;
        self.trial.amplitude *= (target / self.flash_energy()?).sqrt();
        if (self.flash_energy()? / target - 1.).abs() > 1e-12 {
            return Err("flash energy mismatch".into());
        }
        Ok(self)
    }

    fn run(self) -> Check<Vec<Dials>> {
        let mut logs = Vec::new();
        for wind in WINDS {
            let t = Trial { wind, ..self.trial };
            let mut w = t.placed(false, self.axis, self.shift)?;
            // The quarter-turn places A in the negative x half.
            let axis = usize::from(self.axis[0] != 0.);
            let (log, _) = drift_along(
                &mut w,
                t.ticks * 16,
                1. / t.ticks as f64,
                self.schedule,
                None,
                axis,
            )?;
            logs.push(log);
        }
        Ok(logs)
    }
}

fn both(x: &Exposure) -> Vec<[i64; 2]> {
    x.a.iter().chain(&x.b).copied().collect()
}
fn expose(d: &Dials) -> aether_sea::Result<Exposure> {
    d.expose(QUANTUM, PER_TURN, COUNT)
}

fn score(name: &str, s: Setting, bank: &[Exposure], records: &[Dials]) -> Check {
    let [u, v] = s.axis;
    let templates = bank.iter().map(both).collect::<Vec<_>>();
    let t = s.trial;
    let energy = s.flash_energy()?;
    let prefix = format!(
        "{name},{},{},{u},{v},{},{},{},{energy:.10e},{}",
        t.n, t.ticks, s.shift, t.offset, t.amplitude, QUANTUM
    );
    let signs = expose(&records[0]).ok().zip(expose(&records[2]).ok());
    for (i, d) in records.iter().enumerate() {
        let wind = WINDS[i];
        let (Some((a, b)), Ok(query)) = (&signs, expose(d)) else {
            println!("{prefix},{wind},false,,,,,,,,");
            continue;
        };
        let delta = a.compare(b)?;
        let remote = a.b.iter().zip(&b.b).filter(|(l, r)| l != r).count();
        let change = query.compare(&bank[i])?;
        let nearest = atlas::nearest(&templates, &both(&query));
        let prediction = if let [index] = nearest.as_slice() {
            WINDS[*index].to_string()
        } else {
            "tie".to_owned()
        };
        println!(
            "{prefix},{wind},true,{},{},{remote},{},{},{},{prediction},{}",
            delta.compared,
            delta.differing,
            delta.maximum,
            change.differing,
            change.maximum,
            nearest == [i]
        );
    }
    Ok(())
}

pub(in crate::lab::paradox) fn experiment() -> Check {
    println!("case,n,ticks,axis_x,axis_y,shift_h,offset,flash,flash_energy,quantum,wind,available,compared,opposite_changed,remote_changed,opposite_max_bins,same_wind_changed,same_wind_max_bins,prediction,correct");
    let t = Trial {
        offset: 6.,
        ..Trial::default()
    };
    let base = Setting {
        trial: t,
        axis: [1., 0.],
        shift: 0.,
        schedule: Schedule::Even,
    };
    let initial = base.run()?;
    let bank = initial
        .iter()
        .map(expose)
        .collect::<aether_sea::Result<Vec<_>>>()?;
    score("training", base, &bank, &initial)?;
    let fine = Trial {
        ticks: 32,
        n: 64,
        ..t
    };
    let tilt = Setting {
        axis: [0.8, 0.6],
        ..base
    };
    let shifted = Setting {
        shift: 0.375,
        ..base
    };
    let finer = Setting {
        trial: fine,
        ..base
    };
    let mut missing = t;
    missing.k.shear.as_mut().unwrap().thinning = None;
    for (name, s) in [
        (
            "quarter",
            Setting {
                axis: [0., -1.],
                ..base
            },
        ),
        ("tilt", tilt),
        ("tilt_matched", tilt.matched(base)?),
        ("whole_cell", Setting { shift: 1., ..base }),
        ("translate", shifted),
        ("translate_matched", shifted.matched(base)?),
        (
            "time",
            Setting {
                trial: Trial { ticks: 32, ..t },
                ..base
            },
        ),
        ("fine", finer),
        ("fine_matched", finer.matched(base)?),
        (
            "translate_fine",
            Setting {
                trial: fine,
                shift: 0.375,
                ..base
            },
        ),
        (
            "tilt_fine",
            Setting {
                trial: fine,
                axis: [0.8, 0.6],
                ..base
            },
        ),
        (
            "audit_211",
            Setting {
                schedule: Schedule::Audit(211),
                ..base
            },
        ),
        (
            "audit_37",
            Setting {
                schedule: Schedule::Audit(37),
                ..base
            },
        ),
        #[cfg(unix)]
        (
            "peers_211",
            Setting {
                schedule: Schedule::Peers(211),
                ..base
            },
        ),
        (
            "carried",
            Setting {
                trial: t.carried(),
                ..base
            },
        ),
        (
            "normal",
            Setting {
                trial: Trial { offset: 0., ..t },
                ..base
            },
        ),
        (
            "dark",
            Setting {
                trial: Trial { amplitude: 0., ..t },
                ..base
            },
        ),
        (
            "linear",
            Setting {
                trial: missing,
                ..base
            },
        ),
    ] {
        score(name, s, &bank, &s.run()?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translating_by_a_fraction_of_one_cell_can_change_the_launch_energy() -> Check {
        let base = Setting {
            trial: Trial {
                offset: 6.,
                ..Trial::default()
            },
            axis: [1., 0.],
            shift: 0.,
            schedule: Schedule::Even,
        };
        let shifted = Setting {
            shift: 0.375,
            ..base
        };
        let whole = Setting { shift: 1., ..base };
        let energy = base.flash_energy()?;
        assert_eq!(whole.flash_energy()?, energy);
        assert!(shifted.flash_energy()? > 1.009 * energy);
        let calibrated = shifted.matched(base)?;
        assert!((calibrated.flash_energy()? / energy - 1.).abs() < 1e-12);
        assert!(calibrated.trial.amplitude < base.trial.amplitude);
        Ok(())
    }
}
