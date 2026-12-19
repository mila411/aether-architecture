//! Can two different connected worlds have the same optical histories?
//! A matched counterfactual, *not* a second independent random sample.
//! No bonds are inserted. Each realized contact offers two disjoint
//! pairs to fresh, identical grains. Make a one-bit choice of pairing
//! at the first encounter of a pair and remember it only in the lab.
use super::*;
use aether_sea::{origin::Exposure, prepare::draw};
use std::collections::BTreeMap;

struct Double {
    base: Cloud,
    lifted: Cloud,
    source: usize,
    compared: usize,
    crossed: usize,
    original: Vec<Exposure>,
    twin: Vec<Exposure>,
    altered: Vec<Exposure>,
    ask: Vec<Exposure>,
    reply: Vec<Exposure>,
}

fn lift(seed: u64, interlace: bool) -> Result<Double> {
    let mut t = Trial::new(N, UNITS, Rule::Bind, RECALL, seed)?;
    let mut lifted = Cloud::new(2 * N, UNITS, Rule::Bind)?;
    let mut altered = lifted.clone();
    let mut small = t.cloud.clone();
    let mut large = lifted.clone();
    let mut both = lifted.clone();
    let (mut ask, mut reply) = (Vec::new(), Vec::new());
    let mut choices = BTreeMap::new();
    let mut rng = seed ^ 0x761d_14c2;
    let mut observer = None;
    let mut compared = 0;
    let (mut x, mut y, mut z) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..run_in(N, UNITS) {
        let (pair, hit) = t.next(|_| Device::Natural)?;
        let Some(hit) = hit else { continue };
        if observer.is_none() {
            observer = pair
                .into_iter()
                .zip(hit.flashes)
                .find(|(_, e)| e.is_some_and(|m| m.sent[1] > 0.))
                .map(|(i, _)| i);
        }
        let [i, j] = pair;
        // Make the same local intervention at the selected source in
        // each world. It uses its own first emission to request the next.
        let again = x.len() == 1;
        let request = |id| {
            if again && observer == Some(id) {
                Device::Repeat
            } else {
                Device::Natural
            }
        };
        let small_hit = small
            .meet(pair, pair.map(request))?
            .ok_or("refused probe")?;
        let swap = *choices
            .entry([i.min(j), i.max(j)])
            .or_insert_with(|| interlace && draw(&mut rng) < 0.);
        for layer in [0, 1] {
            let ids = [i + N * layer, j + N * (layer ^ usize::from(swap))];
            let copy = lifted.meet(ids, NATURAL)?.ok_or("refused lifted contact")?;
            if hit != copy {
                return Err("local optical history diverged");
            }
            compared += copy.flashes.iter().flatten().count();
            // The counterpart of the first sounder still emits every
            // pilot, but never sends its once-in-a-lifetime blue probe.
            let devices = ids.map(|id| {
                if observer.is_some_and(|s| id == s + N) {
                    Device::Dial
                } else {
                    Device::Natural
                }
            });
            let changed = altered
                .meet(ids, devices)?
                .ok_or("refused altered contact")?;
            let large_hit = large
                .meet(ids, ids.map(request))?
                .ok_or("refused second probe")?;
            // In the control its counterpart also repeats independently.
            if both.meet(ids, pair.map(request))? != Some(small_hit) {
                return Err("a symmetric second probe diverged");
            }
            for (pos, id) in ids.into_iter().enumerate() {
                if observer == Some(id) {
                    if let Some(e) = hit.flashes[pos] {
                        x.push(e);
                        ask.push(small_hit.flashes[pos].ok_or("missing small exposure")?);
                        reply.push(large_hit.flashes[pos].ok_or("missing large exposure")?);
                        y.push(copy.flashes[pos].ok_or("missing copy")?);
                        z.push(changed.flashes[pos].ok_or("missing emission")?);
                    }
                }
            }
        }
    }
    Ok(Double {
        base: t.cloud,
        lifted,
        source: observer.ok_or("no sounding observer")?,
        compared,
        crossed: choices.values().filter(|&&v| v).count(),
        original: x,
        twin: y,
        altered: z,
        ask,
        reply,
    })
}

fn extent(c: &Cloud, source: usize) -> (usize, usize) {
    let map = growth::steps(c);
    let row = &map[source];
    (
        row.iter().flatten().count(),
        row.iter().flatten().copied().max().unwrap(),
    )
}

pub(super) fn compare() -> Result {
    println!("case,seed,source,home,reach,radius,larger_radius,bonds,crossed,compared,records,same,first_change,first_red,max_red_delta,first_request,first_request_red,max_request_delta");
    for seed in 1..=8 {
        for (name, cross) in [("separate", false), ("joined", true)] {
            let d = lift(seed, cross)?;
            let (home, radius) = extent(&d.base, d.source);
            let (reach, far) = extent(&d.lifted, d.source);
            let samples = || d.original.iter().zip(&d.altered);
            let first = samples().position(|(x, z)| x != z);
            let delta = || samples().map(|(x, z)| (x.received[2] - z.received[2]).abs());
            let red = delta().position(|v| v >= 1e-5);
            let peak = delta().fold(0., f64::max);
            let responses = || d.ask.iter().zip(&d.reply);
            let changed = responses().position(|(a, b)| a != b);
            let difference = || responses().map(|(a, b)| (a.received[2] - b.received[2]).abs());
            let above = difference().position(|v| v >= 1e-5);
            let max = difference().fold(0., f64::max);
            println!(
                "{name},{seed},{},{home},{reach},{radius},{far},{},{},{},{},{},{},{},{peak:.12e},{},{},{max:.12e}",
                d.source,
                d.lifted.bonds().count(),
                d.crossed,
                d.compared,
                d.original.len(),
                d.original == d.twin,
                num(first),
                num(red),num(changed),num(above)
            );
        }
    }
    Ok(())
}

pub(super) fn trace(mute: bool) -> Result {
    let d = lift(SEED, true)?;
    let data = if mute { d.altered } else { d.twin };
    optical::emit(data.into_iter().take(super::sounding::INTERVALS + 1));
    Ok(())
}

// Four readings of one observer. The additional launch is a local
// intervention. There is no comparison channel between the worlds.
pub(super) fn twins() -> Result {
    let d = lift(SEED, true)?;
    println!("interval,natural_24,natural_48,muted_48,active_24,active_48,extra_sent");
    for (k, e) in d.original.into_iter().enumerate() {
        let red = |m: Exposure| m.received[2];
        let a = d.ask[k];
        let b = d.reply[k];
        if a.sent != b.sent {
            return Err("unequal launch");
        }
        println!(
            "{k},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{}",
            red(e),
            red(d.twin[k]),
            red(d.altered[k]),
            red(a),
            red(b),
            a.sent[1] - e.sent[1]
        );
    }
    Ok(())
}
