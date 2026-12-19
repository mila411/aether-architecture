//! Common material, optical footprint and physical units. Body properties
//! are integrated totals. A grid refinement keeps the same physical patch.
use super::{
    phase::Specimen,
    plastic::{Result, Setup},
};
use aether_optics::{ElasticSheet, EmbeddedBody};

pub const OPTIONS: &str = "[--mass M] [--absorption Z] [--capacity C] [--contact G] [--heat Q] \
[--work W] [--passive] [--no-phase] [--locked] [--elastic] [--grid] [--refine]";

pub const STANDARD: EmbeddedBody = EmbeddedBody {
    mass: 4.,
    capacity: 0.4,
    absorption: 4.,
    conductance: 0.08,
};

pub struct Experiment {
    pub specimen: Specimen,
    pub body: EmbeddedBody,
    pub heat: f64,
}

impl Experiment {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut body = STANDARD;
        let mut settings = Vec::new();
        let mut heat = 0.;
        while let Some(flag) = args.next() {
            let mut number = || -> Result<f64> {
                let v: f64 = args.next().ok_or("missing body parameter")?.parse()?;
                if v.is_finite() && v >= 0. {
                    Ok(v)
                } else {
                    Err("expected finite nonnegative input".into())
                }
            };
            match flag.as_str() {
                "--mass" => body.mass = number()?,
                "--capacity" => body.capacity = number()?,
                "--absorption" => body.absorption = number()?,
                "--contact" => body.conductance = number()?,
                "--heat" => heat = number()?,
                "--join" | "--work" => {
                    settings.push(flag);
                    settings.push(args.next().ok_or("missing setting")?);
                }
                "--locked" | "--elastic" | "--passive" | "--no-phase" | "--grid" | "--refine" => {
                    settings.push(flag)
                }
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        if body.capacity == 0. {
            return Err("positive body capacity required".into());
        }
        let specimen = Specimen::parse(settings.into_iter())?;
        Ok(Self {
            specimen,
            body,
            heat,
        })
    }

    pub fn setup(&self) -> Setup {
        self.specimen.protocol.setup
    }

    pub fn sheet<const N: usize>(&self, sites: &[[usize; 2]]) -> Result<ElasticSheet<N>> {
        let t = self.setup();
        let s = t.scale as f64;
        let body = EmbeddedBody {
            mass: self.body.mass * s * s,
            capacity: self.body.capacity * s * s,
            absorption: self.body.absorption * s,
            conductance: self.body.conductance * s,
        };
        let mut sheet = self.specimen.sheet()?;
        for &site in sites {
            sheet = sheet.with_body(site, body, |p| hat(t, site, p))?;
        }
        Ok(sheet)
    }
}

pub fn hat(t: Setup, center: [usize; 2], point: [usize; 2]) -> f64 {
    let ramp =
        |i: usize| (1. - point[i].abs_diff(center[i]) as f64 / (2. * t.scale as f64)).max(0.);
    ramp(0) * ramp(1)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Patch {
    pub rise: f64,
    pub ring: f64,
    pub area: f64,
    pub disorder: f64,
}

// Follow host material, even at a site where the inclusion has vanished.
// Core is a 2×2 square. The 6×6 minus 4×4 ring starts outside the support.
pub fn patch<const N: usize>(sheet: &ElasticSheet<N>, site: [usize; 2], t: Setup) -> Patch {
    let mut p = Patch::default();
    let s = t.scale as f64;
    let area = s * s;
    let distance = |[x, y]: [usize; 2]| {
        let d = |i: usize, c: usize| (i as f64 + 0.5 - c as f64).abs();
        d(x, site[0]).max(d(y, site[1])) / s
    };
    for f in sheet.flow_elements() {
        let d = distance(f.cell);
        if d < 1. {
            p.rise += f.temperature_rise / (8. * area);
            p.area += f.area / (4. * area);
        } else if (2.0..3.0).contains(&d) {
            p.ring += f.temperature_rise / (40. * area);
        }
    }
    for phase in sheet.phase_cells() {
        if distance(phase.cell) < 1. {
            p.disorder += phase.disorder / (4. * area);
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolution_scales_totals_without_changing_host_density() -> Result<()> {
        for flags in ["", "--grid"] {
            let e = Experiment::parse(flags.split_whitespace().map(str::to_owned))?;
            let t = e.setup();
            let s = t.scale;
            let site = [10 * s, 7 * s];
            let sheet = e.sheet::<1>(&[site])?;
            let balance = sheet.balance();
            let area = (s * s) as f64;
            assert!((balance.mass / area - 340.).abs() < 1e-10);
            assert_eq!(balance.body_mass / area, 4.);
            assert_eq!(sheet.body(site).unwrap().body.absorption / s as f64, 4.);
            assert!((patch(&sheet, site, t).area - 1.).abs() < 1e-10);
            assert!((sheet.node_mass(site[0], site[1]).unwrap() - 2.).abs() < 1e-12);
        }
        Ok(())
    }
}
