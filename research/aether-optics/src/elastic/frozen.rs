//! Cold optical controls on a prescribed mesh. Change one of the actual
//! geometry or density fields without loading or moving the live sheet.

use super::{
    BondCell, BondExchange, Dof, ElasticSheet, Heat, LightDrag, LightProbes, ProbeReading,
};
use crate::Material;
use std::sync::Arc;

/// Instantaneous energy balance of one triangle on a fixed mesh. Stored
/// energy and internal dissipation are shared equally by its three nodes.
/// Transport is resolved onto the two reference edges meeting at the
/// right-angle vertex. Sum horizontal power over one column of cells to
/// measure net power into the nodes to its right. Backflow is negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpticalFlux<const M: usize> {
    /// Lower material indices of the containing square.
    pub cell: [usize; 2],
    /// Reference vertex shared by both directed edges.
    pub corner: [usize; 2],
    /// Signed power toward increasing material x on row `corner[1]`.
    pub horizontal: [f64; M],
    /// Signed power toward increasing material y on column `corner[0]`.
    pub vertical: [f64; M],
    /// Elastic and relaxing transverse spring energy of this triangle.
    pub stored: [f64; M],
    /// Internal viscous or relaxation loss rate, excluding nodal absorption.
    pub loss: [f64; M],
}

/// Additional transverse energy and signed power of a frozen diagonal.
/// Spring energy is shared equally by the two endpoints. Power is
/// positive toward the endpoint at larger material x.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondFlux<const M: usize> {
    pub from: [usize; 2],
    pub to: [usize; 2],
    pub stored: [f64; M],
    pub power: [f64; M],
}

/// A separate, stationary, cold specimen for M weak pulses. This is a
/// controlled measurement, never an operation on the live medium.
/// No drift, heating, random force or plastic strain is copied. Optical
/// junctions keep their instantaneous populations without further exchange.
/// The cold transverse modulus, optical friction, relaxation, absorption,
/// time step and integration scheme come from the source sheet. Attached
/// bodies keep their mass and absorption on top of the selected host density.
/// Mobile absorbers stay fixed in lab coordinates on this cold specimen.
///
/// For a given placement the selected spatial mass density is multiplied
/// by the new area before lumping onto nodes. For example, using the
/// original geometry and initial (uniform) density isolates the effect of
/// shape, including the moving rim and the displaced transducers.
///
/// ```
/// use aether_optics::{ElasticSheet, FrozenOptics, Material};
/// let mut s=ElasticSheet::<1>::uniform(7,5,Material::REFERENCE,0.08)?;
/// s.pluck([3.,2.],[0.2])?;
/// s.advance()?;
/// let mut reference=FrozenOptics::launch(&s,
///     |_,position| position, |_,cold,_| cold.density(), 0.5,
///     |[x,_],_| [if x==1 {1.} else {0.}])?;
/// reference.advance()?;
/// assert!(reference.at([1.,2.]).is_some());
/// assert_eq!(s.tick(),1);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug)]
pub struct FrozenOptics<const M: usize> {
    grid: ElasticSheet<1>,
    probes: LightProbes<M>,
}

impl<const M: usize> FrozenOptics<M> {
    /// `place` maps a node's material index and measured lab position to
    /// the desired lab position. `density` takes a reference square index,
    /// its initial material and the original triangle's measured J. Return
    /// a positive density per unit *new* area. With ρ₀/J on the measured
    /// geometry the original masses are recovered. `profiles` receives the
    /// node index and its new position. Each profile is normalized to work.
    pub fn launch<const N: usize>(
        source: &ElasticSheet<N>,
        place: impl FnMut([usize; 2], [f64; 2]) -> [f64; 2],
        density: impl FnMut([usize; 2], Material, f64) -> f64,
        work: f64,
        profiles: impl FnMut([usize; 2], [f64; 2]) -> [f64; M],
    ) -> Result<Self, &'static str> {
        Self::launch_with_bonds(source, place, density, |b| b.bound, work, profiles)
    }

    /// Like [Self::launch], prescribing the two bound populations per
    /// cell if optical junctions exist. Return [0.5, 0.5] everywhere
    /// for a fully repaired control on the same measured geometry.
    pub fn launch_with_bonds<const N: usize>(
        source: &ElasticSheet<N>,
        mut place: impl FnMut([usize; 2], [f64; 2]) -> [f64; 2],
        mut density: impl FnMut([usize; 2], Material, f64) -> f64,
        mut populations: impl FnMut(BondCell) -> [f64; 2],
        work: f64,
        mut profiles: impl FnMut([usize; 2], [f64; 2]) -> [f64; M],
    ) -> Result<Self, &'static str> {
        let [w, h] = source.dimensions();
        let mut grid =
            ElasticSheet::<1>::from_fn(w, h, source.lambda_ratio, source.time_step(), |x, y| {
                source.mesh[2 * (y * (w - 1) + x)].material
            })?;
        grid.mass.fill(0.);
        for (i, node) in grid.state.iter_mut().enumerate() {
            let xy = [i % w, i / w];
            let [x, y] = place(xy, source.position(i));
            node.q = Dof {
                x: x - xy[0] as f64,
                y: y - xy[1] as f64,
                ..Dof::ZERO
            };
        }
        let mesh = Arc::get_mut(&mut grid.mesh).expect("new topology");
        for (i, (tri, old)) in mesh.iter_mut().zip(source.mesh.iter()).enumerate() {
            let g = tri.gradient(&grid.state).ok_or("invalid frozen triangle")?;
            let original = old
                .gradient(&source.state)
                .ok_or("invalid source geometry")?;
            let rho = density([i / 2 % (w - 1), i / 2 / (w - 1)], old.material, original.j);
            let mu = old.material.shear_modulus();
            let unrelaxed = source
                .thermal
                .as_ref()
                .map_or(0., |t| t.cells[i / 2].relaxation_modulus());
            let [a, b, c, d] = g.inv_t;
            let stretch = 0.5 * ((a + d).hypot(b - c) + (a - d).hypot(b + c));
            let diagonal = source
                .thermal
                .as_ref()
                .and_then(|t| t.bonds.as_ref())
                .map_or(0., |b| b.law.moduli()[1]);
            let speed2 = stretch * stretch * ((mu + unrelaxed) / rho) + diagonal / (rho * g.j);
            if !(rho > 0. && rho.is_finite() && grid.dt * speed2.sqrt() <= 0.25) {
                return Err("invalid density or unresolved frozen optical wave");
            }
            tri.material = Material::new(rho * g.j, mu)?;
            for j in tri.nodes {
                grid.mass[j] += tri.material.density() / 6.;
            }
        }
        if grid
            .mass
            .iter()
            .any(|m| !m.is_finite() || !m.recip().is_finite())
        {
            return Err("unrepresentable frozen mass");
        }
        grid.scratch.copy_from_slice(&grid.state);
        if let Some(t) = &source.thermal {
            grid = grid.with_dissipation_fn(|x, y| {
                let p = t.cells[y * (w - 1) + x];
                super::Dissipation {
                    optical_viscosity: p.optical_viscosity,
                    optical_relaxation_time: p.optical_relaxation_time,
                    absorption_rate: p.absorption_rate,
                    ..Default::default()
                }
            })?;
        }
        if let Some(bonds) = source
            .thermal
            .as_ref()
            .and_then(|t| t.bonds.as_ref())
            .filter(|b| b.law.optical > 0.)
        {
            grid = grid.with_bond_exchange(BondExchange {
                mechanical: 0.,
                rate: 0.,
                ..bonds.law
            })?;
            let links = grid
                .thermal
                .as_mut()
                .and_then(|t| t.bonds.as_mut())
                .expect("configured frozen links");
            for (dst, cell) in links.state.iter_mut().zip(source.bond_cells()) {
                *dst = super::bonds::valid_population(populations(cell))?;
            }
            links.begin();
        }
        if let Some(time) = source.transverse_flow_time() {
            grid = grid.with_transverse_flow(time)?;
        }
        if source.stage.is_some() {
            grid = grid.with_two_stage_integrator()?;
        }
        if let Some(th) = &source.thermal {
            for body in &th.bodies {
                grid = body.freeze(grid)?;
            }
            for b in th.mobiles.states() {
                // The aperture is independent of material labels. A cold
                // specimen may no longer intersect its lab position.
                if grid.state.iter().enumerate().any(|(i, _)| {
                    let [x, y] = grid.position(i);
                    (b.position[0] - x).hypot(b.position[1] - y) < b.body.radius
                }) {
                    grid.spawn_mobile(b.body, b.position, [0.; 2])?;
                }
            }
        }
        let probes = LightProbes::launch_profiles(&grid, [LightDrag::FULL; M], work, |[x, y]| {
            profiles([x, y], grid.position(y * w + x))
        })?;
        Ok(Self { grid, probes })
    }

    pub fn tick(&self) -> u64 {
        self.grid.tick()
    }

    pub fn at(&self, point: [f64; 2]) -> Option<ProbeReading<M>> {
        self.probes.at(&self.grid, point)
    }

    pub fn absorption_power(&self, x: usize, y: usize) -> Option<[f64; M]> {
        self.probes.absorption_power(&self.grid, x, y)
    }

    /// Kinetic energy lumped at the selected node, for each pulse.
    pub fn node_kinetic(&self, x: usize, y: usize) -> Option<[f64; M]> {
        let mass = self.grid.node_mass(x, y)?;
        Some(
            self.probes
                .node_rate(&self.grid, x, y)?
                .map(|v| 0.5 * mass * v * v),
        )
    }

    /// Additional transport on the two optical diagonals of each cell.
    /// Add these contributions to [Self::flux_elements] across a cut.
    /// Empty for a sheet with no transverse links.
    pub fn bond_fluxes(&self) -> impl Iterator<Item = BondFlux<M>> + '_ {
        let w = self.grid.width;
        let links = self.grid.thermal.as_ref().and_then(|t| t.bonds.as_ref());
        links.into_iter().flat_map(move |b| {
            self.grid
                .mesh
                .chunks_exact(2)
                .zip(&b.state)
                .flat_map(move |(pair, weights)| {
                    super::bonds::diagonals(pair).into_iter().zip(weights).map(
                        move |([i, j], m)| {
                            let p = self.probes.field(i);
                            let q = self.probes.field(j);
                            let mut flux = BondFlux {
                                from: [i % w, i / w],
                                to: [j % w, j / w],
                                stored: [0.; M],
                                power: [0.; M],
                            };
                            for n in 0..M {
                                let du = q.0[n] - p.0[n];
                                let force = b.law.optical * m * du;
                                flux.stored[n] = 0.5 * force * du;
                                flux.power[n] = -0.5 * force * (p.1[n] + q.1[n]);
                            }
                            flux
                        },
                    )
                })
        })
    }

    /// Signed energy transport by the triangular elements, including
    /// both branches of the optical stress. For a complete balance add
    /// [Self::bond_fluxes]. A moving background can exchange additional work.
    pub fn flux_elements(&self) -> impl ExactSizeIterator<Item = OpticalFlux<M>> + '_ {
        let grid = &self.grid;
        grid.mesh.iter().enumerate().map(move |(k, tri)| {
            let g = tri
                .gradient(&grid.state)
                .expect("validated frozen geometry");
            let [a, b, c, d] = g.inv_t;
            let [i, j, l] = tri.nodes.map(|u| self.probes.field(u));
            let mu = tri.material.shear_modulus();
            let law = grid
                .thermal
                .as_ref()
                .map(|t| t.cells[k / 2])
                .unwrap_or_default();
            let (mu, h, tau) = if let Some(tau) = grid.transverse_flow_time() {
                (0., mu, tau)
            } else {
                (mu, law.relaxation_modulus(), law.optical_relaxation_time)
            };
            let eta = if law.optical_relaxation_time > 0. {
                0.
            } else {
                law.optical_viscosity
            };
            let w = grid.width;
            let mut out = OpticalFlux {
                cell: [k / 2 % (w - 1), k / 2 / (w - 1)],
                corner: [tri.nodes[0] % w, tri.nodes[0] / w],
                horizontal: [0.; M],
                vertical: [0.; M],
                stored: [0.; M],
                loss: [0.; M],
            };
            let area = 0.5 * g.j;
            let spatial = |x: f64, y: f64| [a * x + b * y, c * x + d * y];
            for m in 0..M {
                let [u, v, r] = [i.1[m], j.1[m], l.1[m]];
                let (dx, dy) = (j.0[m] - i.0[m], l.0[m] - i.0[m]);
                let [x, y] = spatial(dx, dy);
                let [vx, vy] = spatial(v - u, r - u);
                let [zx, zy] = self.probes.relaxed(k, m);
                let [ex, ey] = spatial(dx - tri.sign * zx, dy - tri.sign * zy);
                let branch = h * (ex * ex + ey * ey);
                out.stored[m] = 0.5 * area * (mu * (x * x + y * y) + branch);
                let relaxation = if tau > 0. { branch / tau } else { 0. };
                out.loss[m] = area * (relaxation + eta * (vx * vx + vy * vy));
                let tx = mu * x + eta * vx + h * ex;
                let ty = mu * y + eta * vy + h * ey;
                let fx = area * (a * tx + c * ty);
                let fy = area * (b * tx + d * ty);
                // Powers on i,j,l are (fx+fy)u, -fx v, -fy r.
                // Remove their mean, the local change in spring energy
                // plus loss with sign reversed. The rest sums to zero.
                let share = (fx * (v - u) + fy * (r - u)) / 3.;
                out.horizontal[m] = tri.sign * (share - fx * v);
                out.vertical[m] = tri.sign * (share - fy * r);
            }
            out
        })
    }

    /// Perform the sheet's weak optical update with fixed coordinates.
    /// Only probe buffers are committed. The dark background stays fixed.
    pub fn advance(&mut self) -> Result<(), &'static str> {
        let g = &mut self.grid;
        let p = &mut self.probes;
        let tick = g.tick.checked_add(1).ok_or("frozen clock exhausted")?;
        p.begin();
        let dt = g.dt;
        if let Some(t) = &mut g.thermal {
            t.sweep::<false, M>(
                &g.mesh,
                &g.mass,
                &mut g.scratch,
                0.5 * dt,
                &mut Heat::default(),
                Some(p),
            )?;
        }
        if g.stage.is_some() {
            let edge = super::edge_kick(dt);
            p.kick(g, edge)?;
            p.drift(0.5 * dt);
            p.kick(g, dt - 2. * edge)?;
            p.drift(0.5 * dt);
            p.kick(g, edge)?;
        } else {
            p.kick(g, 0.5 * dt)?;
            p.drift(dt);
            p.kick(g, 0.5 * dt)?;
        }
        if let Some(t) = &mut g.thermal {
            t.sweep::<true, M>(
                &g.mesh,
                &g.mass,
                &mut g.scratch,
                0.5 * dt,
                &mut Heat::default(),
                Some(p),
            )?;
        }
        if !p.finite() {
            return Err("non-finite frozen reference");
        }
        g.tick = tick;
        p.commit(g);
        Ok(())
    }
}
