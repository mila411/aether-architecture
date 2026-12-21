//! The schedule lives outside the workers. Only a worker's local lamps,
//! its load connections and the two inbound seams enter its update.
use super::{
    flash, material,
    native::{Exit, Worker},
    Boundary, Event, Water,
};
use aether_foam::{bench::unpaid_drive, Incoming, Ledger, Motion};
use std::io::{self, Write};

const END: usize = 24;
const NEVER: usize = END + 1;
#[derive(Clone, Copy)]
struct Scene {
    world: &'static str,
    case: &'static str,
    join: usize,
    stop: usize,
    query: f64,
}
impl Scene {
    fn new(world: &'static str) -> Self {
        Self {
            world,
            case: "paid",
            join: 0,
            stop: NEVER,
            query: if world == "line" { 4. } else { 0. },
        }
    }
    fn layout(self) -> Vec<usize> {
        match self.world {
            "ring" => vec![16, 16],
            "line" => vec![32, 32],
            "pair" => vec![24, 16, 24],
            _ => unreachable!(),
        }
    }
    fn target(self) -> usize {
        match self.world {
            "ring" => 24,
            "line" => 35,
            _ => 32,
        }
    }
    fn kind(self, k: usize) -> &'static str {
        match self.world {
            "line" => "odd",
            "pair" => "two",
            _ if self.case == "dump" && k == 0 => "lost",
            _ => "one",
        }
    }
    fn exposure(self, t: usize, i: usize, strong: f64) -> (f64, bool) {
        let lamp = match self.world {
            "ring" => i == 8,
            "line" => i == 19,
            _ => i == 16 || i == 48,
        };
        if lamp {
            let load = match self.case {
                "idle" | "strong" => false,
                "one" => i == 16,
                _ => true,
            };
            let amp = if self.case == "strong" {
                strong
            } else if self.case == "opposite" && i == 48 {
                -4.
            } else {
                4.
            };
            (if t == 0 { amp } else { 0. }, load)
        } else if t == 8 && i == self.target() {
            (self.query, true)
        } else {
            (0., true)
        }
    }
}
fn modes(y: Event) -> [u64; 6] {
    let [a, b, c, d] = y.reflected.components();
    [a, b, c, d, y.light.even, y.light.odd].map(f64::to_bits)
}
fn state(field: &[Motion]) -> Vec<[u64; 2]> {
    field
        .iter()
        .map(|m| [m.right.to_bits(), m.left.to_bits()])
        .collect()
}

#[derive(Default)]
struct View {
    incoming: [Option<[u64; 3]>; 2],
    optical: Vec<[u64; 6]>,
    velocity: Vec<[u64; 2]>,
    position: Vec<[u64; 2]>,
    region: Vec<[u64; 2]>,
    active: usize,
    lit: usize,
    motion: usize,
    source: usize,
    jobs: usize,
    hits: usize,
    seat: Event,
    v: [f64; 2],
    total: Ledger,
    energy: f64,
    removed: f64,
    error: f64,
}
impl View {
    fn same_receiver(&self, b: &Self) -> bool {
        self.incoming == b.incoming
            && self.optical == b.optical
            && self.velocity == b.velocity
            && self.position == b.position
    }
}
fn scene(p: Scene, native: bool) -> io::Result<Vec<View>> {
    let sizes = p.layout();
    let ring = p.world == "ring";
    let mut children: Vec<Option<Worker>> = sizes.iter().map(|_| None).collect();
    let mut history = Vec::new();
    let mut removed = 0.;
    let mut total = Ledger::default();
    let law = material(p.kind(1))?;
    let strong = unpaid_drive(law.quantum);
    // A single uncut sheet is an extra check, never a source of frames.
    let mut whole = (p.join == 0 && p.stop == NEVER && p.case != "dump").then(|| {
        Water::new(
            sizes.iter().sum(),
            law,
            if ring { Boundary::Ring } else { Boundary::Open },
        )
    });
    for t in 0..=END {
        let mut view = View::default();
        let mut offset = 0;
        let mut exits = Vec::new();
        for (k, slot) in children.iter_mut().enumerate() {
            if k != 1 && t == p.stop {
                let mut past = slot.take().expect("live source");
                removed += past.s.energy();
                past.close()?;
            }
            if t == if k == 1 { p.join } else { 0 } {
                *slot = Some(Worker::start(sizes[k], p.kind(k), native)?)
            }
            let mut out = None;
            if let Some(child) = slot {
                if k == 1 {
                    view.motion = child
                        .s
                        .field
                        .iter()
                        .filter(|m| m.right != 0. || m.left != 0.)
                        .count();
                }
                let front: Vec<_> = (offset..offset + sizes[k])
                    .map(|i| p.exposure(t, i, strong))
                    .collect();
                let x = child.receive(&front)?;
                view.active += x.events.iter().filter(|e| e.active).count();
                if k == 1 {
                    view.lit = x.events.iter().filter(|e| e.active).count();
                    view.seat = x.events[p.target() - offset];
                    view.v = x.masses[p.target() - offset];
                    view.optical = x.events.iter().copied().map(modes).collect();
                    view.velocity = x.masses.iter().map(|v| v.map(f64::to_bits)).collect();
                }
                let paid = x.masses.iter().filter(|m| **m != [0., 0.]).count();
                if k == 1 {
                    view.jobs = paid;
                    view.hits = usize::from(view.v != [0., 0.]);
                } else {
                    view.source += paid
                }
                total.add(x.bill);
                out = Some(x);
            }
            offset += sizes[k];
            exits.push(out);
        }
        let end = sizes.len() - 1;
        let port = |i: usize| exits[i].as_ref().map(|x: &Exit| x.edges);
        for (k, slot) in children.iter_mut().enumerate() {
            if let Some(child) = slot {
                let west = if k == 0 {
                    if ring {
                        port(end)
                    } else {
                        None
                    }
                } else {
                    port(k - 1)
                }
                .map(|v| v.right);
                let east = if k == end {
                    if ring {
                        port(0)
                    } else {
                        None
                    }
                } else {
                    port(k + 1)
                }
                .map(|v| v.left);
                total.add(child.advance(Incoming { west, east })?);
                let bits = state(&child.s.field);
                if k == 1 {
                    view.incoming = [west, east].map(|a| a.map(|v| v.map(f64::to_bits)));
                    view.position.clone_from(&bits);
                }
                view.region.extend(bits);
                view.energy += child.s.energy();
            }
        }
        if let Some(s) = whole.as_mut() {
            let mut expected = exits.iter().flat_map(|x| x.as_ref().unwrap().events.iter());
            s.step(
                |i| {
                    let (x, on) = p.exposure(t, i, strong);
                    (flash(x), on)
                },
                |_, y| assert_eq!(Some(&y), expected.next()),
            );
            assert_eq!(expected.next(), None);
            assert_eq!(state(&s.field), view.region);
        }
        view.removed = removed;
        view.total = total;
        view.error = (total.input - view.energy - total.spent() - removed).abs();
        assert!(view.error < 1e-11);
        history.push(view);
    }
    for worker in children.iter_mut().flatten() {
        worker.close()?
    }
    Ok(history)
}
fn trials() -> Vec<Scene> {
    let mut trials = Vec::new();
    for world in ["line", "ring", "pair"] {
        let p = Scene::new(world);
        for join in 0..=8 {
            trials.push(Scene { join, ..p })
        }
        for stop in 1..=10 {
            trials.push(Scene { stop, ..p })
        }
        for (join, stop) in [(3, 5), (5, 5), (6, 7), (7, 7)] {
            trials.push(Scene { join, stop, ..p })
        }
        let join = if world == "line" { 4 } else { 2 };
        trials.push(Scene { join, stop: 8, ..p });
        match world {
            "line" => trials.push(Scene { query: 0., ..p }),
            "ring" => {
                for case in ["paid", "idle", "dump", "strong"] {
                    for query in [0., 0.5, -1.] {
                        if case != "paid" || query != 0. {
                            trials.push(Scene { case, query, ..p });
                        }
                    }
                    if case != "paid" {
                        trials.push(Scene {
                            case,
                            join,
                            stop: 8,
                            ..p
                        })
                    }
                }
            }
            _ => {
                for case in ["one", "idle", "strong", "opposite"] {
                    trials.push(Scene { case, ..p });
                    trials.push(Scene {
                        case,
                        join,
                        stop: 8,
                        ..p
                    });
                }
            }
        }
    }
    trials
}
fn largest<const N: usize>(a: &[[u64; N]], b: &[[u64; N]]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(&x, &y)| (f64::from_bits(x) - f64::from_bits(y)).abs())
        .fold(0., f64::max)
}
pub fn print(native: bool) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out,"world,case,join,stop,query,t,alive,sources,active,gap,previous,moving,lit,even,odd,offer,hit,x,y,source,jobs,source_total,total,all_equal,same_seams,same_light,same_mass,same_motion,same_receiver,same_intact,energy,discard,input,spent,work,ceiling,error,max_field,max_motion,max_light,max_mass")?;
    for p in trials() {
        let seen = scene(p, native)?;
        let paid = scene(Scene { case: "paid", ..p }, false)?;
        let intact = scene(
            Scene {
                join: 0,
                stop: NEVER,
                ..p
            },
            false,
        )?;
        let law = material(p.kind(1))?;
        let (mut sources, mut received, mut gap) = (0, 0, 0);
        let mut earlier = false;
        for (t, v) in seen.iter().enumerate() {
            let y = v.seat;
            sources += v.source;
            received += v.jobs;
            let a = &paid[t];
            // The receiver cannot have evidence on contacts before birth.
            let cmp = |yes: bool| if t < p.join { -1 } else { i32::from(yes) };
            writeln!(out,"{},{},{},{},{},{t},{},{},{},{gap},{},{},{},{},{},{},{},{},{},{},{},{sources},{received},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
              p.world,p.case,p.join,p.stop,p.query,u8::from(t>=p.join),u8::from(t<p.stop),v.active,u8::from(earlier),v.motion,v.lit,
              y.light.even,y.light.odd,y.offer,v.hits,v.v[0],v.v[1],v.source,v.jobs,u8::from(v.region==a.region),
              cmp(v.incoming==a.incoming),cmp(v.optical==a.optical),cmp(v.velocity==a.velocity),cmp(v.position==a.position),
              cmp(v.same_receiver(a)),cmp(v.same_receiver(&intact[t])),v.energy,v.removed,v.total.input,v.total.spent(),
              v.total.work,law.ceiling(v.energy),v.error,largest(&v.region,&a.region),largest(&v.position,&a.position),
              largest(&v.optical,&a.optical),largest(&v.velocity,&a.velocity))?;
            earlier |= y.active;
            gap = if v.active == 0 { gap + 1 } else { 0 };
        }
    }
    out.flush()
}
