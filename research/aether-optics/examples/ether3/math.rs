//! Vectors are ordinary Cartesian coordinates. No global mesh is assumed.
pub type V = [f64; 3];

#[inline]
pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
pub fn mul(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline]
pub fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
pub fn cross([x, y, z]: V, [a, b, c]: V) -> V {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}
pub fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

pub fn edges(p: &[V]) -> impl Iterator<Item = (V, V)> + '_ {
    p.iter().copied().zip(p.iter().copied().cycle().skip(1))
}

pub fn geometry(p: &[V]) -> (f64, V) {
    let mut length = 0.;
    let mut first = [0.; 3];
    for (a, b) in edges(p) {
        let ds = norm(sub(a, b));
        length += ds;
        first = add(first, mul(add(a, b), ds / 2.));
    }
    (length, mul(first, 1. / length))
}

#[derive(Clone, Copy)]
pub struct Ring {
    pub centre: V,
    pub normal: V,
    pub radius: f64,
}

impl Ring {
    pub fn point(self, angle: f64) -> V {
        let local = if self.normal[0].abs() > 0.5 {
            [0., 1., 0.]
        } else {
            [1., 0., 0.]
        };
        let (s, c) = angle.sin_cos();
        add(
            self.centre,
            mul(
                add(mul(local, c), mul(cross(self.normal, local), s)),
                self.radius,
            ),
        )
    }
}

// Same radius, centre separation and closest approach. Both centre
// lines have the same arclength and carry unit circulation.
pub fn rings(case: &str, r: f64) -> Vec<Ring> {
    let ring = |x: f64, normal: V| Ring {
        centre: [r * x, 0., 0.],
        normal,
        radius: r,
    };
    let x = [1., 0., 0.];
    let z = [0., 0., 1.];
    match case {
        "ring" => vec![ring(0., z)],
        "parallel" => vec![ring(-0.5, x), ring(0.5, x)],
        "linked" => vec![ring(-0.5, z), ring(0.5, [0., 1., 0.])],
        "reversed" => vec![ring(-0.5, z), ring(0.5, [0., -1., 0.])],
        "empty" => Vec::new(),
        _ => unreachable!("unknown preparation"),
    }
}

/// Cubic weights for samples at -1, 0, 1, 2. Unit coordinate in [0,1].
pub fn cubic(t: f64) -> [f64; 4] {
    [
        -0.5 * t * (1. - t).powi(2),
        1. - t * t * (2.5 - 1.5 * t),
        t * (0.5 + t * (2. - 1.5 * t)),
        -0.5 * t * t * (1. - t),
    ]
}
