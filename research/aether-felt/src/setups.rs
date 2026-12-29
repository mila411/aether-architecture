//! Materials chosen before launch. The simulation never sees their names.
use crate::{Layout, Shoe, Span};
use aether_harp::Result;

pub const ROUTES: [&str; 4] = ["step", "equal21", "unequal", "equal22"];
pub fn route(name: &str) -> Result<[Span; 2]> {
    Ok(match name {
        "step" => [Span::new(21, 8.), Span::new(8, 24.)],
        "equal21" => [Span::new(21, 8.), Span::new(21, 6.75)],
        "unequal" => [Span::new(21, 8.), Span::new(22, 6.75)],
        "equal22" => [Span::new(22, 8.), Span::new(22, 6.75)],
        _ => return Err("unknown primary path"),
    })
}

pub fn prototype() -> Layout {
    Layout {
        primary: route("equal21").unwrap(),
        branch: Span::new(128, 2.),
        tip: None,
        sites: [
            Shoe {
                mass: [1., 0.25],
                spring: [16., 8.],
                drag: [0.00004, 0.00008],
                link: 16.,
            },
            Shoe {
                mass: [1., 0.25],
                spring: [16., 8.],
                drag: [0.0001, 0.0001],
                link: 16.,
            },
            Shoe {
                mass: [0.25, 0.125],
                spring: [2., 1.],
                drag: [0.00004, 0.00004],
                link: 4.,
            },
        ],
    }
}

/// Two kinds of experiment and a joint test. All have the same
/// mechanical equations. A change of material precedes the strike.
pub fn setup(name: &str) -> Result<Layout> {
    let mut d = prototype();
    match name {
        "plain" => (),
        "echo" => return returned(1, 0.25),
        "fork" => {
            d = setup("shed")?;
            d.sites[1].drag = [6.25e-5, 4e-5];
            d.sites[2].drag[0] = 1e-5;
        }
        "hold" => {
            d.sites[1].spring = [4., 2.];
            d.sites[1].drag = [0.0006, 0.00015];
            d.branch.z = 8.;
        }
        "shed" | "pair" => {
            d.primary = [Span::new(21, 8.); 2];
            d.branch.z = 8.;
            d.sites = [
                Shoe {
                    mass: [1., 0.25],
                    spring: [0.4, 8.],
                    drag: [0.001, 0.0005],
                    link: 0.4,
                },
                Shoe {
                    mass: [0.5, 0.5],
                    spring: [8., 1.],
                    drag: [1e-5, 1e-5],
                    link: 8.,
                },
                Shoe {
                    mass: [0.03125, 0.125],
                    spring: [0.0625, 0.25],
                    drag: [3e-5, 1e-5],
                    link: 0.125,
                },
            ];
            if name == "pair" {
                d.sites[1].drag[1] = 9e-5;
            }
        }
        _ => return Err("unknown apparatus"),
    }
    Ok(d)
}

/// Preserve the total length and the resistance at the shoe. An
/// optional change in impedance is the only new source of reflection.
pub fn returned(first: usize, distal: f64) -> Result<Layout> {
    let mut d = setup("hold")?;
    if first == 0 || first >= d.branch.units {
        return Err("invalid join position");
    }
    d.tip = Some(Span::new(d.branch.units - first, distal));
    d.branch.units = first;
    Ok(d)
}
