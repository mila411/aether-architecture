//! Shared dimensionless units. The rim, source, aperture and observation
//! windows keep their physical sizes when the element size is halved.
use super::{
    phase::Specimen,
    plastic::{Result, Setup},
};
use aether_optics::{Dissipation, ElasticSheet, Material, MobileBody};

pub const OPTIONS: &str = "[--mass M] [--radius R] [--drag D] [--absorption Z] [--contact G] \
[--plain] [--no-phase] [--grid] [--refine]";
pub const LAW: MobileBody = MobileBody {
    mass: 0.8,
    radius: 2.4,
    absorption: 4.,
    drag: 0.04,
    capacity: 0.4,
    conductance: 0.08,
};

pub struct Medium {
    specimen: Specimen,
    pub law: MobileBody,
    plain: bool,
}

impl Medium {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut law = LAW;
        let mut plain = false;
        let mut settings = Vec::new();
        while let Some(key) = args.next() {
            let mut number = || -> Result<f64> {
                let n: f64 = args.next().ok_or("missing property")?.parse()?;
                if n >= 0. && n.is_finite() {
                    Ok(n)
                } else {
                    Err("invalid material property".into())
                }
            };
            match key.as_str() {
                "--mass" => law.mass = number()?,
                "--radius" => law.radius = number()?,
                "--drag" => law.drag = number()?,
                "--absorption" => law.absorption = number()?,
                "--contact" => law.conductance = number()?,
                "--grid" | "--refine" | "--no-phase" => settings.push(key),
                "--plain" => plain = true,
                _ => return Err(format!("unknown option {key}").into()),
            }
        }
        if law.mass == 0.
            || law.radius == 0.
            || (plain && settings.iter().any(|s| s == "--no-phase"))
        {
            return Err("incompatible medium or zero mass or radius".into());
        }
        let specimen = Specimen::parse(settings.into_iter())?;
        let s = specimen.protocol.setup.scale as f64;
        law.mass *= s * s;
        law.radius *= s;
        law.absorption *= s;
        law.drag *= s;
        law.capacity *= s * s;
        law.conductance *= s;
        Ok(Self {
            law,
            specimen,
            plain,
        })
    }

    pub fn setup(&self) -> Setup {
        self.specimen.protocol.setup
    }

    pub fn sheet<const N: usize>(&self) -> Result<ElasticSheet<N>> {
        if self.plain {
            let t = self.setup();
            let s = t.scale;
            // Symmetric bare host, no preferential absorption at one edge.
            Ok(
                ElasticSheet::uniform(
                    24 * s + 1,
                    14 * s + 1,
                    Material::REFERENCE,
                    t.dt * s as f64,
                )?
                .with_dissipation(Dissipation::default())?
                .with_two_stage_integrator()?,
            )
        } else {
            self.specimen.sheet()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refinement_preserves_area_units_and_velocity() -> Result<()> {
        let parse = |s: &str| Medium::parse(s.split_whitespace().map(str::to_string));
        let a = parse("")?;
        let b = parse("--grid")?;
        assert_eq!(b.law.radius, 2. * a.law.radius);
        assert_eq!(b.law.mass, 4. * a.law.mass);
        assert_eq!(b.law.absorption, 2. * a.law.absorption);
        assert_eq!(b.law.drag, 2. * a.law.drag);
        assert_eq!(b.law.capacity, 4. * a.law.capacity);
        assert_eq!(b.law.conductance, 2. * a.law.conductance);
        for s in [
            "--plain --no-phase",
            "--mass 0",
            "--radius 0",
            "--contact NaN",
            "--drag -1",
            "--grid --grid",
        ] {
            assert!(parse(s).is_err());
        }
        Ok(())
    }
}
