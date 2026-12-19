//! Active control experiments and the much less informative, unseparated sky.
use super::optical::FLOOR;
use super::*;
use aether_sea::origin::{Exposure, Reading};
pub(super) const INTERVALS: usize = 16;
#[derive(Default)]
struct Sky {
    data: Vec<Exposure>,
    possible: Option<usize>,
    launch: usize,
    // All accepted contacts and source participations from launch to
    // the first causally possible return, counted outside the reader.
    steps: Option<[usize; 2]>,
}

// First positive emitter, with no intervention at all, from before the
// first bond. Its record need not identify *whose* flash was converted.
fn dawn() -> Result<(usize, Vec<Exposure>)> {
    early(None, &[false; N])
}

fn early(mut selected: Option<usize>, mute: &[bool; N]) -> Result<(usize, Vec<Exposure>)> {
    let mut t = Trial::new(N, UNITS, Rule::Bind, RECALL, SEED)?;
    let mut trace = Vec::new();
    for _ in 0..N * 8192 {
        let (pair, hit) = t.next(|i| {
            if mute[i] {
                Device::Dial
            } else {
                Device::Natural
            }
        })?;
        if let Some(hit) = hit {
            for (i, e) in pair.into_iter().zip(hit.flashes) {
                if let Some(e) = e {
                    if e.sent[1] > 0. {
                        selected.get_or_insert(i);
                    }
                    if selected == Some(i) {
                        trace.push(e);
                        if trace.len() > INTERVALS {
                            return Ok((i, trace));
                        }
                    }
                }
            }
        }
    }
    Err("no complete natural record")
}

// Replay a birth, selectively closing only the probe shutter on positive
// rotors. The set is known only to the external experimenter, after the run.
pub(super) fn voices() -> Result {
    let (base, ids) = specimen(SEED)?;
    let mut sources = [false; N];
    for &i in &ids {
        sources[i] = base.cloud.rotor(i).ok_or("missing source")?.spin() > 0.;
    }
    println!("source,interval,together,self_only,others_only,cross");
    for i in ids.into_iter().filter(|&i| sources[i]) {
        let mut rest = sources;
        rest[i] = false;
        let mut own = [false; N];
        own[i] = true;
        let (_, all) = early(Some(i), &[false; N])?;
        let (_, alone) = early(Some(i), &rest)?;
        let (_, silent) = early(Some(i), &own)?;
        for k in 0..=INTERVALS {
            let (a, b, c) = (
                all[k].received[2],
                alone[k].received[2],
                silent[k].received[2],
            );
            println!("{i},{k},{a:.12e},{b:.12e},{c:.12e},{:.12e}", a - b - c);
        }
    }
    Ok(())
}

// Identical continuation in all active trials. Only the optical shutters
// change. The boolean cone in the lab overestimates possible propagation,
// never sets the field and has no input into the instrument.
fn sound(base: &Trial, source: usize, mirrors: &[usize]) -> Result<Sky> {
    let mut t = base.clone();
    let mut devices = [Device::Dark; N];
    for &i in mirrors {
        devices[i] = Device::Mirror;
    }
    devices[source] = Device::Sound;
    let mut out = [false; N];
    let mut back = [false; N];
    let mut sky = Sky::default();
    let (mut total, mut own) = (0, 0);
    for _ in 0..(N * 8192) {
        let ([a, b], hit) = t.next(|i| devices[i])?;
        let Some(hit) = hit else { continue };
        total += 1;
        if sky.launch > 0 && (a == source || b == source) {
            own += 1;
        }
        let blue = out[a] || out[b];
        let red = back[a] || back[b];
        for (i, flash) in [a, b].into_iter().zip(hit.flashes) {
            out[i] = blue;
            back[i] = red || (blue && devices[i] == Device::Mirror);
            if back[i] && i == source && sky.steps.is_none() {
                sky.steps = Some([total - sky.launch, own]);
            }
            if let Some(e) = flash {
                if e.sent[1] > 0. {
                    sky.launch = total;
                }
                if back[i] {
                    sky.possible.get_or_insert(sky.data.len());
                } else if e.received[2] != 0. {
                    return Err("return outside causal cone");
                }
                out[i] |= e.sent[1] > 0.;
                sky.data.push(e);
                if sky.data.len() > INTERVALS {
                    return Ok(sky);
                }
            }
        }
    }
    Err("incomplete exposure at the offer cap")
}

pub(super) fn radar() -> Result {
    let (base, ids) = specimen(SEED)?;
    let steps = growth::steps(&base.cloud);
    println!(
        "source,mirror,hops,earliest,first_low,first,first_high,red,launch,contacts,participations"
    );
    for &i in &ids {
        for &j in &ids {
            if i == j {
                continue;
            }
            let sky = sound(&base, i, &[j])?;
            let reading = Reading::listen(&sky.data, FLOOR)?;
            let at = |f| Reading::listen(&sky.data, f).map(|r| num(r.first));
            println!(
                "{i},{j},{},{},{},{},{},{:.12e},{},{},{}",
                num(steps[i][j]),
                num(sky.possible),
                at(1e-10)?,
                num(reading.first),
                at(1e-3)?,
                reading.integrated,
                sky.launch,
                num(sky.steps.map(|v| v[0])),
                num(sky.steps.map(|v| v[1]))
            );
        }
    }
    Ok(())
}

pub(super) fn sky() -> Result {
    let (base, ids) = specimen(SEED)?;
    let (first, trace) = dawn()?;
    println!("case,source,reflectors,interval,probe_sent,pilot,probe,red");
    let show = |name: &str, i: usize, count: Option<usize>, trace: &[Exposure]| {
        for (k, e) in trace.iter().enumerate() {
            let [a, b, c] = e.received;
            println!(
                "{name},{i},{},{k},{},{a:.12e},{b:.12e},{c:.12e}",
                num(count),
                e.sent[1]
            );
        }
    };
    show("dawn", first, None, &trace);
    for &i in &ids {
        show("sky", i, Some(ids.len() - 1), &sound(&base, i, &ids)?.data);
        show("bare", i, Some(0), &sound(&base, i, &[])?.data);
    }
    Ok(())
}

pub(super) fn trace(case: &str) -> Result {
    let (source, trace) = dawn()?;
    let data = match case {
        "dawn" => trace,
        "sky" | "bare" => {
            let (base, ids) = specimen(SEED)?;
            sound(&base, source, if case == "sky" { &ids } else { &[] })?.data
        }
        _ => return Err("expected dawn, double, muted, sky or bare"),
    };
    optical::emit(data);
    Ok(())
}

// A common multiplicative rate per observer would require, for every
// closed triple, product(k_ij - 1) < product(k_ji). The unknown positive
// rates cancel. Use integers to test the open lower endpoints exactly.
type Matrix = [[Option<usize>; N]; N];

fn cycles(schedule: usize, unit: &str, d: &Matrix) {
    let (mut both, mut different, mut triples, mut blocked) = (0, 0, 0, 0);
    let mut worst = None;
    for i in 0..N {
        for j in i + 1..N {
            let (Some(x), Some(y)) = (d[i][j], d[j][i]) else {
                continue;
            };
            both += 1;
            different += usize::from(x != y);
            for k in j + 1..N {
                let (Some(_), Some(_), Some(_), Some(_)) = (d[j][k], d[k][j], d[i][k], d[k][i])
                else {
                    continue;
                };
                triples += 1;
                for [a, b, c] in [[i, j, k], [i, k, j]] {
                    let factors = |p: usize, q: usize, r: usize| {
                        [d[p][q].unwrap(), d[q][r].unwrap(), d[r][p].unwrap()]
                    };
                    let lo = factors(a, b, c)
                        .map(|n| (n - 1) as u128)
                        .into_iter()
                        .product::<u128>();
                    let hi = factors(a, c, b)
                        .map(|n| n as u128)
                        .into_iter()
                        .product::<u128>();
                    if lo >= hi {
                        blocked += 1;
                        if worst.is_none_or(|(_, _, _, l, h)| lo * h > hi * l) {
                            worst = Some((a, b, c, lo, hi));
                        }
                        break;
                    }
                }
            }
        }
    }
    let witness = worst
        .map(|(i, j, k, lo, hi)| format!("{i},{j},{k},{lo},{hi}"))
        .unwrap_or_else(|| ",,,,".into());
    println!("{schedule},{unit},{both},{different},{triples},{blocked},{witness}");
}

pub(super) fn clocks() -> Result {
    println!("schedule,unit,both,different,triples,blocked,i,j,k,lo,hi");
    let (base, ids) = specimen(SEED)?;
    for schedule in 0..4 {
        let mut t = base.clone();
        if schedule > 0 {
            t.seed = 10_000 + schedule as u64;
        }
        let mut measures = [[[None; N]; N]; 5];
        for &i in &ids {
            for &j in &ids {
                if i == j {
                    continue;
                }
                let sky = sound(&t, i, &[j])?;
                for (m, floor) in [1e-10, FLOOR, 1e-3].into_iter().enumerate() {
                    measures[m][i][j] = Reading::listen(&sky.data, floor)?.first;
                }
                measures[3][i][j] = sky.steps.map(|s| s[0]);
                measures[4][i][j] = sky.steps.map(|s| s[1]);
            }
        }
        for (name, m) in ["low", "normal", "high", "events", "own"]
            .into_iter()
            .zip(&measures)
        {
            cycles(schedule, name, m);
        }
    }
    Ok(())
}

// Intervene only after formation. Identical stored bonds, launch state
// and opportunities. Can a probe reach another component?
pub(super) fn leak() -> Result {
    println!("units,seed,case,source,targets,within,within_hits,outside,outside_hits,outside_red");
    for units in [1, 2, UNITS] {
        for seed in 1..=8 {
            let (base, ids) = prepare(units, seed)?;
            if !base.cloud.settled() {
                return Err("associations still changing");
            }
            let i = *ids.first().ok_or("missing observer")?;
            let map = growth::steps(&base.cloud);
            for case in ["bind", "open"] {
                let mut trial = base.clone();
                if case == "open" {
                    trial.cloud.open()?;
                }
                let mut total = [0; 2];
                let mut hits = [0; 2];
                let mut outside = 0.;
                for &j in &ids[1..] {
                    let sky = sound(&trial, i, &[j])?;
                    let reading = Reading::listen(&sky.data, FLOOR)?;
                    let group = usize::from(map[i][j].is_none());
                    total[group] += 1;
                    hits[group] += usize::from(reading.first.is_some());
                    if group == 1 {
                        outside += reading.integrated;
                    }
                }
                println!(
                    "{units},{seed},{case},{i},{},{},{},{},{},{outside:.10e}",
                    ids.len() - 1,
                    total[0],
                    hits[0],
                    total[1],
                    hits[1]
                );
            }
        }
    }
    Ok(())
}
