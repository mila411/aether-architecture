//! A fixed little-endian, versioned material image. Laboratory time,
//! reservoir counters, scratch arrays and observing equipment are omitted.
use super::{Cell, Constitution, Law, Mesh, Result, Site, Structure, World};

const MAGIC: &[u8; 8] = b"ETHER\0\x01\0";
pub(super) const LAW_WORDS: usize = 22;
pub(super) const CELL_WORDS: usize = 19;
const HEADER: usize = MAGIC.len() + (4 + LAW_WORDS) * 8;

fn checksum(bytes: &[u8]) -> u64 {
    // FNV-1a, only for accidental corruption.
    bytes.iter().fold(0xcbf29ce484222325, |v, b| {
        (v ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

impl Constitution {
    pub(super) fn words(self) -> [f64; LAW_WORDS] {
        let l = self.internal;
        let s = self.structure;
        [
            l.light_speed,
            l.bond_speed,
            l.binding,
            l.cohesion,
            l.coupling,
            self.mass,
            self.stiffness,
            self.strain,
            self.viscosity,
            self.shear,
            self.friction,
            self.capacity,
            self.diffusion,
            self.ambient,
            self.cooling,
            self.creep,
            self.yield_stress,
            s.barrier,
            s.transition,
            s.entropy,
            s.contrast,
            s.mobility,
        ]
    }

    pub(super) fn from_words(w: [f64; LAW_WORDS]) -> Self {
        let [light_speed, bond_speed, binding, cohesion, coupling, mass, stiffness, strain, viscosity, shear, friction, capacity, diffusion, ambient, cooling, creep, yield_stress, barrier, transition, entropy, contrast, mobility] =
            w;
        Self {
            internal: Law {
                light_speed,
                bond_speed,
                binding,
                cohesion,
                coupling,
            },
            mass,
            stiffness,
            strain,
            viscosity,
            shear,
            friction,
            capacity,
            diffusion,
            ambient,
            cooling,
            creep,
            yield_stress,
            structure: Structure {
                barrier,
                transition,
                entropy,
                contrast,
                mobility,
            },
        }
    }
}

impl Cell {
    pub(super) fn write_to(&self, dest: &mut Vec<u8>) {
        let s = self.site;
        for x in
            s.q.into_iter()
                .chain(s.p)
                .chain([s.w, s.rate])
                .chain(self.displacement)
                .chain(self.velocity)
                .chain(self.rest)
                .chain([self.heat, self.disorder])
        {
            dest.extend(x.to_le_bytes());
        }
    }

    pub(super) fn from_words(w: [f64; CELL_WORDS]) -> Self {
        let [x, y, z, a, b, c, w, rate, dx, dy, dz, vx, vy, vz, rx, ry, rz, heat, disorder] = w;
        Self {
            site: Site {
                q: [x, y, z],
                p: [a, b, c],
                w,
                rate,
            },
            displacement: [dx, dy, dz],
            velocity: [vx, vy, vz],
            rest: [rx, ry, rz],
            heat,
            disorder,
        }
    }
}

fn word(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("fixed-size word"))
}

pub(super) fn numbers<const N: usize>(bytes: &[u8]) -> [f64; N] {
    std::array::from_fn(|i| f64::from_bits(word(&bytes[8 * i..8 * i + 8])))
}

impl World {
    /// Exact representation of the current medium, shape and material law.
    /// Does not contain diagnostics, clock readings, or the actions that led
    /// to this state. Not an authentication or confidentiality mechanism.
    pub fn freeze(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(HEADER + self.cells.len() * CELL_WORDS * 8 + 8);
        data.extend(MAGIC);
        for n in self.mesh.shape {
            data.extend((n as u64).to_le_bytes());
        }
        data.extend(self.mesh.h.to_le_bytes());
        for value in self.law.words() {
            data.extend(value.to_le_bytes());
        }
        for c in &self.cells {
            c.write_to(&mut data);
        }
        data.extend(checksum(&data).to_le_bytes());
        data
    }

    /// Resume motion. Elapsed time and the bath ledger start a new interval.
    /// Length and integrity are checked before any mesh allocation.
    pub fn thaw(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER + 8 || !bytes.starts_with(MAGIC) {
            return Err("invalid or unsupported medium image");
        }
        let (data, check) = bytes.split_at(bytes.len() - 8);
        if checksum(data) != word(check) {
            return Err("damaged medium image");
        }
        let mut shape = [0; 3];
        for (n, raw) in shape.iter_mut().zip(data[8..32].chunks_exact(8)) {
            *n = word(raw).try_into().map_err(|_| "invalid dimensions")?;
        }
        let h = f64::from_bits(word(&data[32..40]));
        let mesh = Mesh::new(shape, h)?;
        if mesh.count.checked_mul(CELL_WORDS * 8) != Some(data.len() - HEADER) {
            return Err("wrong image length");
        }
        let k = Constitution::from_words(numbers(&data[40..HEADER]));
        let mut cells = data[HEADER..].chunks_exact(CELL_WORDS * 8);
        Self::new(shape, h, k, |_| {
            Cell::from_words(numbers(cells.next().expect("verified length")))
        })
    }
}
