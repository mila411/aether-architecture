//! A causal control from a blank in holdout 71. The laboratory can make
//! two different preparations. All local readers run the ordinary law.
use crate::{bench::*, field::*, readout::*, witness::*};

pub const FORK: usize = 957;

#[derive(Clone)]
pub struct History {
    pub world: World,
    pub prior: Shape,
    pub visits: Vec<Input>,
}
/// Opposite biases give two counterposed eyes on one ruler. The ruler
/// evolves independently at zero cross coupling. Evolve its two copies
/// identically to give each eye its own separate recording modes.
pub fn history(left: bool) -> History {
    let mut setup = holdout()[71];
    assert_eq!(setup.rho, 0.);
    if left {
        setup.eye.bias *= -1.
    }
    let mut x = setup.world();
    let mut visits = vec![];
    let mut old = vec![];
    let mut prior = None;
    for _ in 0..FORK {
        for (j, e) in x.advance(&mut old) {
            check_site(&x, j);
            visits.push(e.input);
            prior = islands(&x.pair.rule).shape(j, setup.root);
        }
    }
    assert!(x.pair.margin() > 0. && visits.len() == 5);
    History {
        world: x,
        prior: prior.unwrap(),
        visits,
    }
}

/// The two counterposed taps are unique islands with unique peaks on
/// their own polarizations. This check belongs to the bench only.
pub fn check_site(world: &World, j: usize) {
    let eye = islands(&world.pair.eye);
    assert!(eye.count == 1 && !eye.tied && eye.at == j && eye.peak < 3. * std::f64::consts::PI);
}

/// Same new kinetic energy at every touched site in all sign arrangements.
pub fn drive(a: &mut Line, strength: f64, centre: i32, radius: i32) {
    let o = a.sites.len() / 2;
    let sign = a.sites[o].q.signum();
    for j in -18_i32..=18 {
        let p = &mut a.sites[(o as i32 + j) as usize].p;
        let s = if (j - centre).abs() <= radius {
            sign
        } else {
            -sign
        };
        *p = s * (*p * *p + strength * strength).sqrt();
    }
}

/// Branch 0 keeps an approximately constant width. Branch 1 keeps
/// approximately constant right-hand distance. Both cost the same.
pub fn fork(h: &History, branch: usize, sub: usize) -> World {
    let (centre, radius) = [(0, 13), (8, 8)][branch];
    let mut world = h.world.clone();
    assert!(sub > 0);
    world.pair.dt /= sub as f64;
    drive(&mut world.pair.rule, 5., centre, radius);
    world
}

pub fn twin_inputs(h: &History, branch: usize) -> (Vec<Input>, Shape) {
    let mut world = fork(h, branch, 1);
    let mut old = vec![];
    let mut visits = h.visits.clone();
    let mut target = None;
    for _ in 0..9 {
        for (j, event) in world.advance(&mut old) {
            check_site(&world, j);
            visits.push(event.input);
            target = islands(&world.pair.rule).shape(j, 8.);
        }
    }
    assert_eq!(visits.len(), 6);
    (visits, target.unwrap())
}
