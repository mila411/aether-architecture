//! Laboratory choices. These are never passed to the dynamics by name.
use crate::{End, Material, Span};
use aether_harp::Result;

pub const DEVICES: [&str; 15] = [
    "echo",
    "uniform",
    "reverse",
    "sink",
    "fixed",
    "free",
    "ring",
    "slow",
    "short",
    "short-sink",
    "phantom",
    "drag",
    "duet",
    "short-pin",
    "pure",
];
pub fn setup(name: &str) -> Result<Material> {
    let mut d = Material::default();
    match name {
        "echo" => (),
        "uniform" => d.spans[1] = Span::new(0.5, 8., 1.),
        "drag" | "short" | "short-sink" | "short-pin" | "pure" => {
            // Keep the physical slip resistance G=24 when removing the step.
            if name != "drag" {
                d.spans[0] = Span::new(13. / 16., 8., 1.);
            }
            d.spans[1] = Span::new(0.5, 8., 1.);
            d.receiver.grip = 0.75;
            if name == "pure" {
                d.receiver.grip = 0.5;
            }
            if name == "short-pin" {
                d.end = End::Pinned;
            }
            if name == "short-sink" {
                d.end = End::Matched
            }
        }
        // Follow-up to the archived fifteen, outside the initial sweep.
        "phase" => {
            d = setup("cross")?;
            d.receiver = crate::Spring {
                mass: 24.,
                stiffness: 24.,
                grip: 0.525,
            };
        }
        "cross" => {
            d.spans = [Span::new(1., 8., 1.), Span::new(5. / 16., 8., 1.)];
            d.receiver = crate::Spring {
                mass: 48.,
                stiffness: 8.,
                grip: 0.51,
            };
        }
        "duet" => {
            d.spans[1] = Span::new(11. / 8., 6.75, 1.);
            d.receiver.mass = 48.;
            d.receiver.stiffness = 24.;
        }
        "phantom" => {
            d.spans = [Span::new(11. / 8., 8., 1.), Span::new(5. / 8., 8., 1.)];
            d.receiver.mass = 16.;
            d.receiver.stiffness = 24.;
        }
        "reverse" => d.spans[1] = Span::new(0.5, 8. / 3., 1.),
        "sink" => d.end = End::Matched,
        "fixed" => d.end = End::Fixed,
        "free" => d.end = End::Free,
        "ring" => d.end = End::Ringing,
        "slow" => d.spans = d.spans.map(|s| Span::new(s.length, s.impedance(), 0.5)),
        _ => return Err("unknown termination or line"),
    }
    Ok(d)
}
