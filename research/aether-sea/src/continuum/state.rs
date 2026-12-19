use super::{Mesh, Model, World};
use crate::{Law, Result, Sea};

impl World {
    /// Current fields only. Original Sea bytes, then dx,dy,pi_x,pi_y in
    /// little-endian row order. Neither a schedule nor an observer log.
    pub fn freeze(&self) -> Vec<u8> {
        let mut bytes = self.sea.freeze();
        bytes.reserve(self.mesh.cells() * 32);
        for (d, p) in self.position.iter().zip(&self.canonical) {
            for x in d.iter().chain(p) {
                bytes.extend(x.to_le_bytes());
            }
        }
        bytes
    }
    pub fn thaw(mesh: Mesh, law: Law, model: Model, bytes: &[u8]) -> Result<Self> {
        let len = mesh.cells() * law.sample_bytes();
        if bytes.len() != len + 32 * mesh.cells() {
            return Err("wrong support file size");
        }
        let sea = Sea::thaw([mesh.side(); 2], mesh.h(), law, &bytes[..len])?;
        let mut d = Vec::with_capacity(mesh.cells());
        let mut p = Vec::with_capacity(mesh.cells());
        for row in bytes[len..].chunks_exact(32) {
            let v = |i: usize| f64::from_le_bytes(row[i..i + 8].try_into().unwrap());
            d.push([v(0), v(8)]);
            p.push([v(16), v(24)]);
        }
        if mesh.project(&mut d.clone(), model.constraint)? > 1e-18 * mesh.cells() as f64 {
            return Err("saved deformation violates constraint");
        }
        let w = Self {
            mesh,
            sea,
            model,
            position: d,
            canonical: p,
        };
        w.validate()?;
        Ok(w)
    }
}
