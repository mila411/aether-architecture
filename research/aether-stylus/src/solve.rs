//! Solve A w + cap Sign(w) ∋ p in three coordinates. The elastic
//! stop is handled separately, outside this strictly convex system.
type M = [[f64; 3]; 3];

#[derive(Clone, Debug)]
pub(crate) struct Dry {
    a: M,
    inv: M,
    limit: [f64; 3],
}
fn shrink(x: f64, f: f64) -> f64 {
    x - x.clamp(-f, f)
}
pub(crate) fn dot(x: [f64; 3], y: [f64; 3]) -> f64 {
    x[0] * y[0] + x[1] * y[1] + x[2] * y[2]
}
impl Dry {
    pub(crate) fn new(a: M, limit: [f64; 3]) -> Self {
        let [[x, u, v], [_, y, z], [_, _, w]] = a;
        let i = y * w - z * z;
        let j = v * z - u * w;
        let k = u * z - y * v;
        let l = x * w - v * v;
        let m = u * v - x * z;
        let n = x * y - u * u;
        let det = x * i + u * j + v * k;
        let inv = [[i, j, k], [j, l, m], [k, m, n]].map(|r| r.map(|v| v / det));
        Self { a, inv, limit }
    }
    fn pair(&self, p: [f64; 3], i: usize, j: usize) -> [f64; 2] {
        let a = self.a[i][i];
        let b = self.a[j][j];
        let c = self.a[i][j];
        let f = self.limit[i];
        let g = self.limit[j];
        let x = shrink(p[i], f) / a;
        let py = p[j] - c * x;
        if py.abs() <= g {
            return [x, 0.];
        }
        let y = shrink(p[j], g) / b;
        let px = p[i] - c * y;
        if px.abs() <= f {
            return [0., y];
        }
        let u = p[i] - f.copysign(px);
        let v = p[j] - g.copysign(py);
        let det = a * b - c * c;
        [(b * u - c * v) / det, (a * v - c * u) / det]
    }
    pub(crate) fn solve(&self, p: [f64; 3]) -> [f64; 3] {
        if (0..3).all(|i| p[i].abs() <= self.limit[i]) {
            return [0.; 3];
        }
        let mut rhs = p;
        // The derivative of the reduced convex objective at w[k]=0
        // fixes the sign when this face cannot support the solution.
        for [i, j, k] in [[0, 1, 2], [0, 2, 1], [1, 2, 0]] {
            let [x, y] = self.pair(p, i, j);
            let r = p[k] - (self.a[k][i] * x + self.a[k][j] * y);
            if r.abs() <= self.limit[k] {
                let mut w = [0.; 3];
                w[i] = x;
                w[j] = y;
                return w;
            }
            rhs[k] -= self.limit[k].copysign(r);
        }
        self.inv.map(|row| dot(row, rhs))
    }
}
