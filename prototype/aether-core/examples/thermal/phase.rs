//! All trials start with the same cold backbone and junctions as
//! anneal_loop. None of the material options refer to a receiver.
use super::{anneal::Protocol, plastic::Result};
use aether_optics::{ElasticSheet, PhaseTransition};

pub const LAW: PhaseTransition = PhaseTransition {
    quartic: 0.0003,
    mixing: 0.,
    entropy: 0.0025,
    reference_temperature: 1.08,
    interface: 0.00015,
    mobility: 400.,
};

pub struct Specimen {
    pub protocol: Protocol,
    pub phase: Option<PhaseTransition>,
}

impl Specimen {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut settings = Vec::new();
        let mut law = LAW;
        let (mut off, mut changed) = (false, false);
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--mix" => {
                    let mix: f64 = args.next().ok_or("missing mixing ratio")?.parse()?;
                    if !(0.0..=1.3).contains(&mix) {
                        return Err("expected mixing ratio in [0,1.3]".into());
                    }
                    law.mixing = mix * law.quartic;
                    changed = true;
                }
                "--no-interface" => {
                    law.interface = 0.;
                    changed = true;
                }
                "--no-phase" => off = true,
                "--locked" | "--passive" | "--refine" | "--grid" | "--elastic" => {
                    settings.push(flag)
                }
                "--work" | "--join" => {
                    settings.push(flag);
                    settings.push(args.next().ok_or("missing material parameter")?);
                }
                _ => return Err(format!("unsupported specimen option {flag}").into()),
            }
        }
        let protocol = Protocol::parse(settings.into_iter())?;
        if protocol.setup.scale > 2 || (off && changed) {
            return Err("incompatible phase or grid options".into());
        }
        Ok(Self {
            protocol,
            phase: (!off).then_some(law),
        })
    }

    pub fn sheet<const N: usize>(&self) -> Result<ElasticSheet<N>> {
        let s = self.protocol.medium()?;
        let scale = self.protocol.setup.scale as f64;
        // One time unit contains scale cell-crossings. Interface
        // stiffness multiplies a discrete Laplacian in reference cells.
        Ok(if let Some(law) = self.phase {
            s.with_phase_transition(PhaseTransition {
                interface: law.interface * scale * scale,
                mobility: law.mobility / scale,
                ..law
            })?
        } else {
            s
        })
    }
}
