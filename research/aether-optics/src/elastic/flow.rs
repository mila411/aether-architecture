//! Local diagnostics on the current geometry of a moving elastic sheet.
//! A nonzero curl can also be produced by pure shear. Use the velocity
//! gradient and follow a material patch over time before inferring rotation.

use super::{feedback::mean_rise, ElasticSheet, Gradient, Node, Triangle};

/// Rows are the spatial derivatives of each velocity component in the
/// laboratory, `[[∂x vx, ∂y vx], [∂x vy, ∂y vy]]`. Units are inverse time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VelocityGradient(pub [[f64; 2]; 2]);

impl VelocityGradient {
    pub fn divergence(self) -> f64 {
        self.0[0][0] + self.0[1][1]
    }

    /// Signed out-of-plane curl. A rigid rotation at Ω gives 2Ω.
    pub fn vorticity(self) -> f64 {
        self.0[1][0] - self.0[0][1]
    }

    /// Magnitude of the imaginary part of either eigenvalue of ∇v.
    /// Positive when rotation dominates the traceless strain at this
    /// instant. Simple shear gives zero.
    pub fn swirling_strength(self) -> f64 {
        let [[a, b], [c, d]] = self.0;
        (-b * c - (0.5 * (a - d)).powi(2)).max(0.).sqrt()
    }
}

/// One material triangle, measured in current laboratory coordinates.
/// The mean velocity of a linear element is its centroid velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowElement {
    /// Lower material corner of the parent reference square.
    pub cell: [usize; 2],
    pub center: [f64; 2],
    pub velocity: [f64; 2],
    /// Exact area mean of |v|² for a linear velocity field.
    pub mean_square_speed: f64,
    /// Area mean relative to the initial temperature. Zero on an unheated sheet.
    pub temperature_rise: f64,
    pub area: f64,
    pub gradient: VelocityGradient,
}

/// Follow the same material rectangle as it deforms. The gradient is
/// averaged over its current area before computing any swirl criterion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowPatch {
    pub area: f64,
    pub gradient: VelocityGradient,
    /// Rotation angle of the mean deformation gradient (polar factor),
    /// in radians relative to the initial lattice, wrapped at ±π.
    /// None if that mean has no unique closest planar rotation.
    pub angle: Option<f64>,
}

impl FlowPatch {
    /// Counterclockwise line integral of the laboratory velocity.
    pub fn circulation(self) -> f64 {
        self.area * self.gradient.vorticity()
    }
}

impl Triangle {
    pub(super) fn velocity_gradient<const N: usize>(
        self,
        g: Gradient,
        nodes: &[Node<N>],
    ) -> VelocityGradient {
        let [a, b, c, d] = g.inv_t;
        let [i, j, k] = self.nodes.map(|idx| &nodes[idx].v);
        let derivative =
            |u: f64, v: f64| [self.sign * (a * u + b * v), self.sign * (c * u + d * v)];
        VelocityGradient([
            derivative(j.x - i.x, k.x - i.x),
            derivative(j.y - i.y, k.y - i.y),
        ])
    }
}

impl<const N: usize> ElasticSheet<N> {
    /// Inspect each triangle once, without point searches or grid resampling.
    /// There are two triangles per reference square, in row-major order.
    pub fn flow_elements(&self) -> impl ExactSizeIterator<Item = FlowElement> + '_ {
        self.mesh.iter().enumerate().map(|(index, &tri)| {
            let g = tri
                .gradient(&self.state)
                .expect("validated material triangle");
            let [mut center, mut velocity] = [[0.; 2]; 2];
            let mut sum_squares = 0.;
            for i in tri.nodes {
                let p = self.position(i);
                let v = &self.state[i].v;
                center[0] += p[0] / 3.;
                center[1] += p[1] / 3.;
                velocity[0] += v.x / 3.;
                velocity[1] += v.y / 3.;
                sum_squares += (v.x * v.x + v.y * v.y) / 12.;
            }
            let parent = index / 2;
            let width = self.width - 1;
            // A barycentric weight has mean square 1/6, and the product
            // of two distinct weights has mean 1/12 on a triangle.
            let mean_square_speed =
                sum_squares + 0.75 * (velocity[0].powi(2) + velocity[1].powi(2));
            let temperature_rise = self
                .thermal
                .as_ref()
                .map_or(0., |t| mean_rise(tri, &t.energy, &t.capacity));
            FlowElement {
                cell: [parent % width, parent / width],
                mean_square_speed,
                temperature_rise,
                center,
                velocity,
                area: 0.5 * g.j,
                gradient: tri.velocity_gradient(g, &self.state),
            }
        })
    }

    /// Integrate ∇v over triangles bounded by the material node indices
    /// lo and hi (both corners inclusive). The contour travels with
    /// the nodes. Its circulation equals the area integral of the curl.
    /// This measurement never changes forces or velocities.
    pub fn flow_patch(&self, lo: [usize; 2], hi: [usize; 2]) -> Option<FlowPatch> {
        let [x0, y0] = lo;
        let [x1, y1] = hi;
        let [w, h] = self.dimensions();
        if x0 >= x1 || y0 >= y1 || x1 >= w || y1 >= h {
            return None;
        }
        let mut area = 0.;
        let mut gradient = VelocityGradient::default();
        let (mut cosine, mut sine) = (0., 0.);
        for y in y0..y1 {
            let offset = (w - 1) * y;
            for &tri in &self.mesh[2 * (offset + x0)..2 * (offset + x1)] {
                let g = tri.gradient(&self.state)?;
                let da = 0.5 * g.j;
                area += da;
                let v = tri.velocity_gradient(g, &self.state);
                for (sum, term) in gradient
                    .0
                    .iter_mut()
                    .flatten()
                    .zip(v.0.into_iter().flatten())
                {
                    *sum += da * term;
                }
                // Equal reference areas for the deformation gradient.
                let [a, b, c, d] = g.f;
                cosine += a + d;
                sine += c - b;
            }
        }
        for sum in gradient.0.iter_mut().flatten() {
            *sum /= area;
        }
        Some(FlowPatch {
            area,
            gradient,
            angle: (sine != 0. || cosine != 0.).then(|| sine.atan2(cosine)),
        })
    }
}
