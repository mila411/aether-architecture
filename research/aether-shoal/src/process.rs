//! The lab owns the topology, lamps and actuator couplings. It also
//! evolves a reference sheet for each connected set of physical strips.
use super::strip::{Contact, Worker, UNIT};
use aether_shoal::{bench::*, light::*, *};
use std::{io, ops::Range};

const NEVER: usize = 0;
const END: usize = 60;

#[derive(Clone, Copy)]
struct Trial {
    name: &'static str,
    reverse: bool,
    lag: usize,
    join: usize,
    remove: usize,
    disconnect: usize,
    retry: usize,
    request: bool,
    bounds: [usize; 4],
}
impl Trial {
    fn new(reverse: bool) -> Self {
        Self {
            name: "late",
            reverse,
            lag: 2,
            join: 14,
            remove: NEVER,
            disconnect: NEVER,
            retry: 0,
            request: true,
            bounds: [0, 152, 169, SAMPLES],
        }
    }
    fn cells(self, i: usize) -> Range<usize> {
        self.bounds[i]..self.bounds[i + 1]
    }
    fn present(self, i: usize, t: usize) -> bool {
        match i {
            0 => self.remove == NEVER || t < self.remove,
            1 => t >= self.join,
            _ => true,
        }
    }
    fn front(self, t: usize) -> Vec<Beam> {
        let mut p = Lamps::standard(false, self.reverse);
        p.pairs[0].site = SAMPLES / 2 - 40;
        p.pairs[1].site = SAMPLES / 2 + 40;
        p.pairs[1].start = self.lag;
        p.front = if (self.request && t == 1) || (self.retry != NEVER && t == self.retry) {
            Beam::new(V * PILOT, false)
        } else {
            Beam::OFF
        };
        (0..SAMPLES)
            .map(p.input(t, SAMPLES, Boundary::Open))
            .collect()
    }
}

type Line = [Option<Worker>; 3];
type Beams = [Option<Contact>; 3];

fn neighbours(workers: &Line) -> Vec<Range<usize>> {
    let mut groups = vec![];
    let mut first = None;
    for (i, item) in workers.iter().enumerate() {
        if item.is_some() {
            first.get_or_insert(i);
        } else if let Some(k) = first.take() {
            groups.push(k..i);
        }
    }
    if let Some(k) = first {
        groups.push(k..3);
    }
    groups
}

struct Step {
    bill: Ledger,
    effects: [bool; 3],
    outputs: [f64; 3],
    signed: Vec<[u64; 8]>,
    edges: [Option<[[f64; 2]; 2]>; 3],
    // Auditor only. The full record is never broadcast to the workers.
    field: Vec<Motion>,
}
fn contact(
    c: Trial,
    workers: &mut Line,
    x: &[Beam],
    previous: &Sheet,
    coupled: bool,
) -> io::Result<Step> {
    let mut contacts: Beams = std::array::from_fn(|_| None);
    let mut bill = Ledger::default();
    let mut effects = [false; 3];
    let mut outputs = [0.; 3];
    for (i, worker) in workers.iter_mut().enumerate() {
        if let Some(w) = worker {
            let y = w.illuminate(&x[c.cells(i)], i != 0 || coupled)?;
            effects[i] = y.paid;
            outputs[i] = y.received;
            assert!(y.received <= y.bill.transmitted && (!y.paid || y.received >= UNIT));
            bill.add(y.bill);
            contacts[i] = Some(y);
        }
    }
    let mut field = vec![Motion::default(); SAMPLES];
    let mut expected = Ledger::default();
    let mut signed = Vec::new();
    for group in neighbours(workers) {
        let cells = c.bounds[group.start]..c.bounds[group.end];
        let mut reference = Sheet::new(cells.len(), Medium::default(), Boundary::Open);
        reference
            .field
            .copy_from_slice(&previous.field[cells.clone()]);
        expected.add(reference.contact(
            |i| x[i + cells.start],
            |_, y| signed.push(super::strip::signed(y)),
        ));
        expected.add(reference.advance());
        field[cells].copy_from_slice(&reference.field);
    }
    assert!(contacts
        .iter()
        .flatten()
        .flat_map(|x| x.light.iter())
        .eq(&signed));
    for e in [
        bill.input - expected.input,
        bill.returned - expected.returned,
        bill.transmitted - expected.transmitted,
    ] {
        assert!(e.abs() < 1e-11);
    }
    let mut actual = Ledger::default();
    for (i, worker) in workers.iter_mut().enumerate() {
        if let Some(w) = worker {
            let left = i
                .checked_sub(1)
                .and_then(|j| contacts[j].as_ref())
                .map(|q| q.outward[1]);
            let right = contacts
                .get(i + 1)
                .and_then(|q| q.as_ref())
                .map(|q| q.outward[0]);
            actual.add(w.advance([left, right])?);
            assert_eq!(w.strip.field, field[c.cells(i)]);
        }
    }
    assert!(
        (actual.heat - expected.heat).abs() < 1e-12
            && (actual.escaped - expected.escaped).abs() < 1e-12
    );
    bill.add(actual);
    Ok(Step {
        bill,
        effects,
        outputs,
        field,
        signed,
        edges: contacts.map(|v| v.map(|c| c.outward)),
    })
}

#[derive(Default)]
struct ResultRow {
    old: usize,
    acts: [bool; 3],
    charge: [f64; 3],
    old_charge: f64,
    removed: f64,
    bill: Ledger,
    error: f64,
    birth: Birth,
    retry_sites: usize,
    retry_parts: usize,
    fresh: bool,
    stored: f64,
    // Compare motion, signed seam inputs, and all V outputs. Never compare just pulse counts.
    trace: Vec<Step>,
}
fn schedule(c: Trial, native: bool, paid: bool) -> io::Result<ResultRow> {
    let mut r = ResultRow::default();
    let mut full = Sheet::new(SAMPLES, Medium::default(), Boundary::Open);
    let mut record = Record::new(SAMPLES);
    let mut workers: Line = std::array::from_fn(|_| None);
    let mut untouched = true;
    for t in 0..=END {
        for (i, w) in workers.iter_mut().enumerate() {
            if c.present(i, t) && w.is_none() {
                *w = Some(Worker::start(c.cells(i).len(), native)?);
            } else if !c.present(i, t) {
                if let Some(mut leaving) = w.take() {
                    r.removed += leaving.strip.energy();
                    full.field[c.cells(i)].fill(Motion::default());
                    leaving.close()?;
                }
            }
        }
        let v = View::inspect(&full);
        record.observe(&full, v, t, c.lag + 8);
        if c.retry != NEVER && t == c.retry {
            r.retry_sites = v.open;
            r.retry_parts = v.pieces;
            r.fresh = v.open > 0
                && full
                    .field
                    .iter()
                    .enumerate()
                    .all(|(i, m)| full.air.transmission(*m) == 0. || !record.old[i]);
        }
        if t <= 14 {
            untouched &= full.field[c.cells(1)]
                .iter()
                .all(|m| *m == Motion::default());
        }
        let coupled = (t != 1 || paid) && (c.disconnect == NEVER || t < c.disconnect);
        let step = contact(c, &mut workers, &c.front(t), &full, coupled)?;
        if t == 1 {
            r.old = step.effects.into_iter().filter(|b| *b).count();
            r.old_charge = step.outputs.iter().sum::<f64>() / UNIT;
        } else if t == c.retry && t != NEVER {
            r.acts = step.effects;
            r.charge = step.outputs.map(|v| v / UNIT);
        } else {
            assert!(!step.effects.contains(&true));
        }
        full.field.copy_from_slice(&step.field);
        r.stored = full.energy();
        r.bill.add(step.bill);
        r.error = r
            .error
            .max((r.bill.input - r.bill.spent() - r.removed - r.stored).abs());
        r.trace.push(step);
    }
    for w in workers.iter_mut().flatten() {
        w.close()?;
    }
    r.birth = record.birth.unwrap_or_default();
    if !c.request && c.bounds == [0, 152, 169, SAMPLES] {
        assert!(untouched);
    }
    assert!(r.error < 1e-9);
    Ok(r)
}

fn compare(a: &ResultRow, b: &ResultRow) -> (f64, f64) {
    let mut motion = 0f64;
    let mut optical = 0f64;
    assert_eq!(a.trace.len(), b.trace.len());
    for (x, y) in a.trace.iter().zip(&b.trace) {
        for (p, q) in x.field.iter().zip(&y.field) {
            motion = motion
                .max((p.left - q.left).abs())
                .max((p.right - q.right).abs());
        }
        for (p, q) in x.outputs.into_iter().zip(y.outputs) {
            optical = optical.max((p - q).abs());
        }
    }
    (motion, optical)
}

fn report(c: Trial, r: &ResultRow, paid: bool, motion: f64, light: f64) {
    let b = &r.birth;
    let renewed = r.acts.into_iter().filter(|x| *x).count();
    let actions = r.old + renewed;
    let spent = actions as f64 * UNIT;
    let rest = r.bill.transmitted - spent;
    assert!(rest >= 0.);
    let bit = u8::from;
    let l = r.bill;
    println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{renewed},{actions},{spent},{rest},{motion},{light},{},{},{},{},{},{},{},{}",
        c.name,if c.reverse{-1}else{1},c.lag,c.bounds[1],c.bounds[2],c.join,c.remove,c.disconnect,
        bit(c.request),bit(paid),c.retry,b.contact,b.gap,b.distance,r.retry_sites,r.retry_parts,bit(r.fresh),
        r.old_charge,r.old,r.charge[0],r.charge[1],r.charge[2],bit(r.acts[0]),bit(r.acts[1]),bit(r.acts[2]),
        bit(c.request && actions==0),bit(actions>1),
        l.input,l.returned,l.transmitted,l.heat,l.escaped,r.removed,r.stored,r.error);
}

fn pair(c: Trial, native: bool) -> io::Result<()> {
    let a = schedule(c, native, false)?;
    let b = schedule(c, native, true)?;
    let delta = compare(&a, &b);
    assert_eq!(delta, (0., 0.));
    for (i, (x, y)) in a.trace.iter().zip(&b.trace).enumerate() {
        if i != 1 {
            assert_eq!(x.effects, y.effects);
        }
        assert_eq!(x.signed, y.signed);
        for (p, q) in x.field.iter().zip(&y.field) {
            assert_eq!(
                [p.right, p.left].map(f64::to_bits),
                [q.right, q.left].map(f64::to_bits)
            );
        }
        assert_eq!(x.outputs.map(f64::to_bits), y.outputs.map(f64::to_bits));
        let bits = |e: Option<[[f64; 2]; 2]>| e.map(|v| v.map(|a| a.map(f64::to_bits)));
        assert_eq!(x.edges.map(bits), y.edges.map(bits));
    }
    assert_eq!((a.old, b.old), (0, 1));
    report(c, &a, false, delta.0, delta.1);
    report(c, &b, true, delta.0, delta.1);
    Ok(())
}
pub fn run(native: bool) -> io::Result<()> {
    println!("case,second,delay,left_end,right_start,join,remove,disconnect,request,coupled,retry,birth,blackout,distance,sites,pieces,fresh,old_charge,old,left,middle,right,act_left,act_middle,act_right,omitted,duplicate,renewed,actions,consumed,exported,motion_gap,output_gap,dose,reflected,passed,heat,escaped,removed,stored,error");
    for reverse in [false, true] {
        let base = Trial::new(reverse);
        for (lag, request) in [(0, false), (2, false), (0, true), (2, true)] {
            let c = Trial {
                lag,
                request,
                name: "arrival",
                ..base
            };
            let full = Trial { join: 0, ..c };
            let a = schedule(c, native, true)?;
            let b = schedule(full, native, true)?;
            let (m, y) = compare(&a, &b);
            if !request {
                assert_eq!((m, y), (0., 0.));
                for (x, y) in a.trace.iter().zip(&b.trace) {
                    assert_eq!(x.signed, y.signed);
                }
            } else {
                assert!(m > 0.);
            }
            report(c, &a, true, m, y);
            report(full, &b, true, m, y);
        }
        for retry in 34..=54 {
            pair(Trial { retry, ..base }, native)?;
        }
        let retry = if reverse { 45 } else { 41 };
        for t in [14, 24, 30, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44] {
            pair(
                Trial {
                    name: "removed",
                    remove: t,
                    retry,
                    ..base
                },
                native,
            )?;
        }
        for (name, bounds) in [
            ("seam", [0, 160, 176, SAMPLES]),
            ("seam", [0, 161, 176, SAMPLES]),
            ("seam", [0, 162, 176, SAMPLES]),
            ("narrow", [0, 158, 163, SAMPLES]),
            ("wide", [0, 136, 185, SAMPLES]),
        ] {
            let c = Trial {
                name,
                bounds,
                join: 0,
                retry,
                ..base
            };
            pair(c, native)?;
            pair(
                Trial {
                    name: "silent",
                    disconnect: 14,
                    ..c
                },
                native,
            )?;
        }
        pair(
            Trial {
                name: "silent",
                disconnect: 14,
                retry,
                ..base
            },
            native,
        )?;
        pair(
            Trial {
                name: "present",
                join: 0,
                retry,
                ..base
            },
            native,
        )?;
        pair(
            Trial {
                name: "no_retry",
                ..base
            },
            native,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_late_blank_strip_recovers_every_motion_until_a_job_disturbs_it() {
        for reverse in [false, true] {
            for request in [false, true] {
                let c = Trial {
                    request,
                    lag: if request { 2 } else { 0 },
                    ..Trial::new(reverse)
                };
                let a = schedule(c, false, true).unwrap();
                let b = schedule(Trial { join: 0, ..c }, false, true).unwrap();
                assert_eq!(compare(&a, &b) == (0., 0.), !request);
            }
        }
    }

    #[test]
    fn old_work_and_the_later_aperture_are_independent() {
        for reverse in [false, true] {
            let c = Trial {
                remove: 34,
                retry: if reverse { 45 } else { 41 },
                ..Trial::new(reverse)
            };
            let a = schedule(c, false, false).unwrap();
            let b = schedule(c, false, true).unwrap();
            assert_eq!(compare(&a, &b), (0., 0.));
            assert_eq!((a.old, b.old), (0, 1));
            assert_eq!(a.acts, [false, true, false]);
            assert_eq!(b.acts, a.acts);
            assert!(a.birth.contact > c.remove && a.fresh);
            let lost = schedule(Trial { remove: 32, ..c }, false, false).unwrap();
            assert!(lost.fresh && lost.charge[1] < 1.);
            assert_eq!(lost.acts, [false; 3]);
        }
    }

    #[test]
    fn a_partition_alone_can_change_the_number_of_effects() {
        for reverse in [false, true] {
            let c = Trial {
                join: 0,
                retry: if reverse { 45 } else { 41 },
                ..Trial::new(reverse)
            };
            let base = schedule(c, false, false).unwrap();
            let edge = schedule(
                Trial {
                    bounds: [0, 161, 176, SAMPLES],
                    ..c
                },
                false,
                false,
            )
            .unwrap();
            assert_eq!(compare(&base, &edge).0, 0.);
            assert_eq!(base.acts, [false, true, false]);
            assert_eq!(edge.acts, [reverse, reverse, false]);
            assert!(
                (base.charge.iter().sum::<f64>() - edge.charge.iter().sum::<f64>()).abs() < 1e-12
            );
        }
    }
}
