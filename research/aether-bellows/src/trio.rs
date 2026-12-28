//! A contact from both sides and a deliberately unphysical serial control.
use crate::{
    anvil::{Anvil, Cut},
    Body, Load, Result,
};

pub fn fixture() -> Anvil {
    Anvil {
        mass: [1., 2., 1.],
        rear: 128.,
        front: 128.,
        preload: 0.,
        spring: 0.,
        radiation: 0.,
        load: Load {
            depth: 3. / 32.,
            drag: 512.,
        },
    }
}

/// A positive lead delays the rear by moving the seat farther away.
/// There is no ordering condition at contact.
pub fn collide(solid: Anvil, lead: f64, step: f64) -> Result<Cut> {
    if !lead.is_finite() {
        return Err("invalid lead");
    }
    solid.press(
        [
            Body {
                x: -lead.max(0.),
                v: 1.,
            },
            Body::default(),
            Body {
                x: (-lead).max(0.),
                v: -1.,
            },
        ],
        1.,
        step,
        |_| {},
    )
}

#[derive(Debug)]
pub struct Serial {
    pub path: String,
    pub v: [f64; 3],
    pub work: f64,
    pub de: f64,
    pub dp: f64,
}

/// Throw away all gaps after each pair separates and admit only the next
/// closing pair. The third body coasts on a separate rail ten units away.
/// This isolates the consequences of assigning priority by hand.
pub fn serial(front_first: bool, loaded: bool, step: f64) -> Result<Serial> {
    let mut law = fixture();
    if !loaded {
        law.load.drag = 0.;
    }
    let mut v = [1., 0., -1.];
    let mut work = 0.;
    let mut front = front_first;
    let mut path = String::new();
    for _ in 0..12 {
        if v[0] <= v[1] && v[1] <= v[2] {
            return Ok(Serial {
                path,
                v,
                work,
                de: 0.5 * (v[0] * v[0] + 2. * v[1] * v[1] + v[2] * v[2]) + work - 1.,
                dp: v[0] + 2. * v[1] + v[2],
            });
        }
        let i = usize::from(front);
        if v[i] <= v[i + 1] {
            return Err("expected a closing pair");
        }
        let x = if front { [-10., 0., 0.] } else { [0., 0., 10.] };
        let start = std::array::from_fn(|j| Body { x: x[j], v: v[j] });
        let r = law.press(start, 0.5, step, |_| {})?;
        let [a, b, c] = r.end.bodies;
        if !(a.x < b.x && b.x < c.x && r.report.joint_duration == 0.) {
            return Err("pair experiment incomplete");
        }
        v = [a.v, b.v, c.v];
        work += r.end.ledger.work;
        path.push(if front { 'F' } else { 'B' });
        front = !front;
    }
    Err("unresolved serial contacts")
}
