//! Preparations and disposable arrangements. These are supplied experiments.
//! None of the route choices or labels enter Material::meet.
use crate::{Encounter, Material, Pool, NORMAL};

pub const QUESTION: f64 = -1.5;
pub const START: [f64; 4] = [QUESTION, 1., 1., 1.];

pub fn flash() -> f64 {
    53.0_f64.sqrt() / 2.0 - 0.75
}

pub fn split(x: f64) -> [f64; 4] {
    [x, 0., 0., 0.]
}

pub fn transpose(rays: [[f64; 4]; 4]) -> [[f64; 4]; 4] {
    std::array::from_fn(|j| rays.map(|row| row[j]))
}

/// Each group receives one outgoing front from each branch.
pub fn spread(material: Material, ray: f64) -> [[f64; 4]; 4] {
    material
        .meet(split(ray))
        .light()
        .map(|x| material.meet(split(x)).light())
}

/// Prepare one act that leaves four nearly equal fronts. The exceptional
/// outgoing residual can be offset to let the old motion keep mixing.
pub fn pour(sign: f64, carrier: f64, offset: f64) -> [f64; 4] {
    assert!(sign.abs() == 1.0);
    let fast = (NORMAL.price() + (carrier + offset).powi(2)).sqrt();
    // Inverse of the lossless reflection. No cost is refunded.
    let a = sign * (3. * carrier - fast) / 2.;
    let b = sign * (carrier + fast) / 2.;
    [a, b, b, b]
}

pub fn cloud(sign: f64, carrier: f64, offset: f64) -> (Encounter, Pool) {
    let e = NORMAL.meet(pour(sign, carrier, offset));
    (e, Pool::new(e.light().to_vec()))
}

/// Independent arrivals with no earlier turn. Each unit front comes
/// from a separate input. They never shared the original meeting.
pub fn unconnected() -> [[f64; 4]; 4] {
    [-1., 1., 1., 1.].map(|x| NORMAL.meet(split(x)).light())
}

/// Twenty-eight travelling fronts. The independent control starts with
/// seven unrelated inputs. It never calls the old rotating encounter.
pub fn spray(independent: bool, price: f64) -> Vec<f64> {
    let kind = NORMAL.with_report(price);
    let (main, side) = if independent {
        let a = (4. - price).sqrt() / 2.;
        (
            [a, a, a, -a].map(|v| kind.meet(split(v)).light()),
            [-0.25; 3],
        )
    } else {
        let [u, x, y, z] = kind.meet(START).light();
        (spread(kind, u), [x, y, z])
    };
    let mut moving: Vec<_> = main.into_iter().flatten().collect();
    for v in side {
        moving.extend(kind.meet(split(v)).light());
    }
    moving
}

/// A deliberately chosen four-front preparation. The four inverse steps
/// are an optical design calculation. Only the returned light enters the gas.
pub fn launch(sign: f64) -> [f64; 4] {
    assert!(sign.abs() == 1.);
    let mut desired = [0.4_f64; 4];
    for mask in [0b0001, 0b0001, 0b0111, 0b0001] {
        desired.sort_unstable_by(f64::total_cmp);
        for (i, v) in desired.iter_mut().enumerate() {
            if mask & (8 >> i) != 0 {
                *v = ((*v) * (*v) + NORMAL.price()).sqrt().copysign(*v);
            } else {
                assert!(v.abs() < NORMAL.threshold());
            }
        }
        desired = NORMAL.meet(desired).0.map(|mode| mode.speed);
    }
    desired.sort_unstable_by(f64::total_cmp);
    desired.map(|x| sign * x)
}
