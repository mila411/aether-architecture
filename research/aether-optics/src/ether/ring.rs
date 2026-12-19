//! A ring of slabs in one, two or three dimensions over trusted, private byte streams.
//! Each worker owns one contiguous slab. Twice per step it exchanges only
//! its two boundary layers. No cuts in the force law, and no local wraparound.
//! The CLI uses child processes connected by pipes.
use super::dynamics::{self, Kernel};
use super::snapshot::{numbers, CELL_WORDS, LAW_WORDS};
use super::{buffer, Amplifier, Cell, Constitution, Mesh, World};
use std::io::{self, Error, Read, Write};

const HELLO: &[u8; 8] = b"ETHERsl2";
const SIZE: usize = 8 * CELL_WORDS;
const LIMIT: usize = 65_536;
const MAX_STEPS: usize = 1_000_000;

fn send(out: &mut impl Write, cells: &[Cell], buf: &mut Vec<u8>) -> io::Result<()> {
    buf.clear();
    for c in cells {
        c.write_to(buf);
    }
    out.write_all(buf)?;
    out.flush()
}

fn receive(input: &mut impl Read, dest: &mut [Cell]) -> io::Result<()> {
    let mut bytes = [0; SIZE];
    for c in dest {
        input.read_exact(&mut bytes)?;
        *c = Cell::from_words(numbers(&bytes));
    }
    Ok(())
}

fn exchange(
    input: &mut impl Read,
    output: &mut impl Write,
    cells: &mut [Cell],
    width: usize,
    buf: &mut Vec<u8>,
) -> io::Result<()> {
    let end = cells.len() - width;
    buf.clear();
    for cell in cells[width..2 * width]
        .iter()
        .chain(&cells[end - width..end])
    {
        cell.write_to(buf);
    }
    output.write_all(buf)?;
    output.flush()?;
    receive(input, &mut cells[..width])?;
    receive(input, &mut cells[end..])
}

/// Run one slab for one finite batch. The two ghost layers are never
/// integrated. Loss of either stream invalidates this batch.
pub fn serve(mut input: impl Read, mut output: impl Write) -> io::Result<()> {
    let mut header = [0; 8 + (7 + LAW_WORDS) * 8];
    input.read_exact(&mut header)?;
    if !header.starts_with(HELLO) {
        return Err(Error::other("invalid slab protocol"));
    }
    let mut shape = [0; 3];
    for (n, bytes) in shape.iter_mut().zip(header[8..32].chunks_exact(8)) {
        *n =
            usize::try_from(u64::from_le_bytes(bytes.try_into().unwrap())).map_err(Error::other)?;
    }
    let steps = u64::from_le_bytes(header[32..40].try_into().unwrap());
    let [h, dt, gain] = numbers(&header[40..64]);
    let drive = Amplifier::new(gain).map_err(Error::other)?;
    let law = Constitution::from_words(numbers(&header[64..]));
    law.validate().map_err(Error::other)?;
    let mesh = Mesh::new(shape, h).map_err(Error::other)?;
    let width = mesh.count / mesh.shape[mesh.dim - 1];
    let owned = width..mesh.count - width;
    if owned.len() > LIMIT || steps > MAX_STEPS as u64 {
        return Err(Error::other("invalid slab size or duration"));
    }
    let kernel = Kernel::new(mesh, law, dt).map_err(Error::other)?;
    let mut cells = buffer(mesh.count).map_err(Error::other)?;
    let mut half = buffer(mesh.count).map_err(Error::other)?;
    let mut buf = Vec::new();
    receive(&mut input, &mut cells[owned.clone()])?;
    let mut bath = 0.;
    for _ in 0..steps {
        exchange(&mut input, &mut output, &mut cells, width, &mut buf)?;
        dynamics::validate_range(mesh, law, &cells, owned.clone()).map_err(Error::other)?;
        for i in owned.clone() {
            let neighbours = mesh.neighbours(i).map(|pair| pair.map(|j| &cells[j]));
            let (mid, loss) = kernel
                .relax(&cells[i], &neighbours[..mesh.dim])
                .map_err(Error::other)?;
            half[i] = mid;
            bath += loss;
        }
        exchange(&mut input, &mut output, &mut half, width, &mut buf)?;
        for i in owned.clone() {
            let neighbours = mesh.neighbours(i).map(|pair| pair.map(|j| &half[j]));
            cells[i] = kernel
                .kick(&half[i], &neighbours[..mesh.dim], drive)
                .map_err(Error::other)?;
        }
    }
    output.write_all(&bath.to_le_bytes())?;
    send(&mut output, &cells[owned], &mut buf)
}

/// Send each process its own slab once, relay adjacent boundary cells,
/// assemble and validate a single candidate world. No state is committed
/// on a protocol or physics failure. The sum of bath losses can differ
/// by floating-point round-off from summing in site order.
pub fn advance(
    world: &mut World,
    streams: &mut [(impl Write, impl Read)],
    steps: usize,
    dt: f64,
) -> io::Result<()> {
    advance_with(world, streams, steps, dt, Amplifier::OFF)
}

/// Partition as in [advance]. A uniform actuator is specified once per
/// batch and needs no additional per-step boundary data.
pub fn advance_with(
    world: &mut World,
    streams: &mut [(impl Write, impl Read)],
    steps: usize,
    dt: f64,
    drive: Amplifier,
) -> io::Result<()> {
    let parts = streams.len();
    let n = world.cells.len();
    let axis = world.mesh.dim - 1;
    let layers = world.mesh.shape[axis];
    let width = n / layers;
    if parts == 0 || parts > layers || n > LIMIT || steps > MAX_STEPS {
        return Err(Error::other("invalid ring partition or duration"));
    }
    Kernel::new(world.mesh, world.law, dt).map_err(Error::other)?;
    let cut = |p: usize| (p * (layers / parts) + p.min(layers % parts)) * width;
    let range = |p: usize| cut(p)..cut(p + 1);
    let mut buf = Vec::new();
    for (p, (out, _)) in streams.iter_mut().enumerate() {
        let arc = &world.cells[range(p)];
        out.write_all(HELLO)?;
        let mut shape = world.mesh.shape;
        shape[axis] = arc.len() / width + 2;
        for n in shape {
            out.write_all(&(n as u64).to_le_bytes())?;
        }
        out.write_all(&(steps as u64).to_le_bytes())?;
        out.write_all(&world.mesh.h.to_le_bytes())?;
        out.write_all(&dt.to_le_bytes())?;
        out.write_all(&drive.gain().to_le_bytes())?;
        for v in world.law.words() {
            out.write_all(&v.to_le_bytes())?;
        }
        send(out, arc, &mut buf)?;
    }
    let len = SIZE * width;
    let mut faces = vec![vec![0u8; 2 * len]; parts];
    let mut time = world.time;
    for _ in 0..steps {
        for _ in 0..2 {
            for ((_, input), pair) in streams.iter_mut().zip(&mut faces) {
                input.read_exact(pair)?;
            }
            for (p, (out, _)) in streams.iter_mut().enumerate() {
                out.write_all(&faces[(p + parts - 1) % parts][len..])?;
                out.write_all(&faces[(p + 1) % parts][..len])?;
                out.flush()?;
            }
        }
        if !(time + dt > time && (time + dt).is_finite()) {
            return Err(Error::other("unresolved laboratory clock"));
        }
        time += dt;
    }
    let mut bath = world.bath;
    for (p, (_, input)) in streams.iter_mut().enumerate() {
        let mut loss = [0; 8];
        input.read_exact(&mut loss)?;
        bath += f64::from_le_bytes(loss) * world.mesh.measure();
        receive(input, &mut world.next[range(p)])?;
    }
    if !bath.is_finite() {
        return Err(Error::other("unresolved reservoir"));
    }
    dynamics::validate(world.mesh, world.law, &world.next).map_err(Error::other)?;
    std::mem::swap(&mut world.cells, &mut world.next);
    world.time = time;
    world.bath = bath;
    Ok(())
}
