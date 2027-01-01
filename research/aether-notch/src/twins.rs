//! Construct counterhistories at a common date. No mask is used during a run.
use crate::{Machine, World, END};
use aether_cradle::{lab::Draw, Cradle, B, F, L, U, V};

/// Change only signs of buried speeds. Positive guard protects this
/// many masses at the mouth of each column. A negative guard releases
/// the road speeds too, except the hand B.
pub fn twin(w: &Machine, z: &World, guard: i32, seed: u64) -> (World, usize) {
    let old = Cradle::tuned();
    let mut data = z.line.values().to_vec();
    let mut signs = vec![0.; data.len() / 2];
    Draw::new(seed).fill(&mut signs);
    let mut n = 0;
    let mut flip = |i: usize| {
        if signs[i] < 0. {
            data[2 * i + 1] = -data[2 * i + 1];
            n += 1;
        }
    };
    for j in 0..9 {
        if guard < 0 && j != B {
            flip(j);
        }
        for i in old.branch(j).step_by(2).skip(guard.max(0) as usize) {
            flip(i / 2);
        }
    }
    let mut x = z.clone();
    x.line = w.design().line().unwrap().state(data).unwrap();
    assert_eq!(x.energy(w.design()), z.energy(w.design()));
    assert_eq!(local(&x), local(z));
    (x, n)
}

pub fn local(x: &World) -> [f64; 12] {
    let mut a = [0.; 12];
    for (j, i) in [B, L, U, V, F].into_iter().enumerate() {
        a[2 * j] = x.line.spring(i);
        a[2 * j + 1] = x.line.speed(i);
    }
    a[10] = x.ink.q;
    a[11] = x.ink.p;
    a
}
pub fn rewind(w: &Machine, x: &World) -> World {
    let mut a = x.clone();
    a.reverse();
    for _ in 0..END * w.design().rate {
        w.step(&mut a);
    }
    a.reverse();
    a
}
pub fn distance(x: &World, y: &World) -> f64 {
    x.line
        .values()
        .iter()
        .zip(y.line.values())
        .map(|(a, b)| (a - b).abs())
        .fold(0., f64::max)
        .max((x.ink.q - y.ink.q).abs())
        .max((x.ink.p - y.ink.p).abs())
        .max((x.output.q - y.output.q).abs())
        .max((x.output.p - y.output.p).abs())
}
