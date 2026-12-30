//! Fixed choices made before launch. Names do not enter the update.
use crate::{Layout, Mount};
use aether_felt::{setups::setup, Span};
use aether_harp::Result;

pub fn felt(name: &str, feet: [f64; 3], half: Span) -> Result<Layout> {
    let old = setup(name)?;
    if old.tip.is_some() {
        return Err("requires a uniform direct span");
    }
    Ok(Layout {
        mounts: std::array::from_fn(|i| Mount {
            pair: old.sites[i],
            foot: feet[i],
        }),
        primary: old.primary,
        direct: Some(old.branch),
        half,
        shared: true,
    })
}
pub fn initial() -> Layout {
    felt("shed", [1., 0.5, 0.125], Span::new(64, 4.)).unwrap()
}

/// Row 848 of the short survey. No later outcome enters the mechanics.
pub fn selected() -> Layout {
    let mut d = initial();
    d.mounts[1].foot = 0.125;
    d.mounts[1].pair.spring[0] = 16.;
    d.mounts[1].pair.link = 2.;
    d.mounts[2].foot = 0.03125;
    d.mounts[2].pair.mass[0] = 1.;
    d.mounts[2].pair.drag = [6. * 1e-5, 4e-5];
    d
}
