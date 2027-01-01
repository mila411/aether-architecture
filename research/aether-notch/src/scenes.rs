//! Selected histories for the instrument and the public replays.
//! These are initial conditions, never special cases in a force.
use crate::{
    study::{old, write},
    Design, Machine, World, TEMP,
};

#[derive(Clone, Copy)]
pub enum Chamber {
    Old(u64, i32),
    Bath(u64),
    Ready(u64),
    Cold,
}
#[derive(Clone, Copy)]
pub struct Scene {
    pub d: Design,
    pub chamber: Chamber,
    pub source: &'static str,
}
impl Scene {
    pub fn prepare(self, w: &Machine) -> World {
        match self.chamber {
            Chamber::Old(seed, phase) => old(w, seed, phase),
            Chamber::Bath(seed) => w.warm(seed, TEMP, false),
            Chamber::Ready(seed) => w.warm(seed, TEMP, true),
            Chamber::Cold => w.cold(),
        }
    }
    pub fn release(self, w: &Machine) -> World {
        write(w, &self.prepare(w), self.source)
    }
}
pub fn scene(name: &str) -> Option<Scene> {
    use Chamber::*;
    let (lever, omega, ridge, chamber, source) = match name {
        "edge" => (0.75, 0.75, 0.75, Old(159, 1), "blank"),
        "other" => (0.75, 0.75, 0.75, Old(402, 1), "blank"),
        "deep" => (0.375, 0.5, 0.5, Old(159, 11), "blank"),
        "late" => (0.375, 0.5, 0.75, Old(159, 5), "blank"),
        "born" => (0.5, 1., 0.5, Old(159, 11), "blank"),
        "dust" => (0.5, 1., 0.75, Bath(1978), "blank"),
        "past" => (0.5, 1., 0.75, Bath(1206), "blank"),
        "ink" => (0.5, 1., 0.75, Ready(470), "like"),
        "cold" => (0.5, 1., 0.75, Cold, "blank"),
        "lit" => (0.5, 1., 0.75, Cold, "like"),
        _ => return None,
    };
    Some(Scene {
        d: Design {
            lever,
            omega,
            ridge,
            ..Design::default()
        },
        chamber,
        source,
    })
}
pub fn loads(d: Design) -> [(&'static str, Design); 3] {
    [("bare", d.detached()), ("plain", d.middle()), ("record", d)]
}
