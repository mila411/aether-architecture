#![forbid(unsafe_code)]
//! Harp's scale ambiguity. Two copies at the same orientation may give
//! every joule back to the same place while moving different distances.
//! Compare their public optical fields and full skins at every section.
//! The observer in the second table sees only changes of the launch body.
use aether_harp::{lab::Lab, Inventory, Lamp, Reading, Setup, Spring, Sum};
use std::{env, fmt::Write, fs, path::PathBuf};

const TARGET: f64 = 0.04;
// Preparation name, grid, incident energy, tap, laboratory cut.
type Road = (&'static str, usize, f64, f64, usize);
const ROADS: [Road; 13] = [
    ("open", 64, 0.25, 0.01, 24),
    ("dim", 64, 0.24, 0.01, 24),
    ("bright", 64, 0.26, 0.01, 24),
    ("thin", 64, 0.25, 0.009, 24),
    ("thick", 64, 0.25, 0.011, 24),
    ("coarse", 56, 0.25, 0.01, 24),
    ("fine", 72, 0.25, 0.01, 24),
    ("half", 64, 0.25, 0.5, 24),
    ("full", 64, 0.25, 1., 24),
    ("sealed", 64, 0.25, 0., 24),
    ("narrow", 64, 0.25, 0.01, 24),
    // Exploratory cut after the first of the two measured crossings.
    ("earlier", 64, 0.25, 0.01, 22),
    ("later", 64, 0.25, 0.01, 32),
];
const DEVICES: [&str; 11] = [
    "forward",
    "scaled",
    "quarter",
    "spring",
    "scaled_spring",
    "wells",
    "scaled_wells",
    "reverse",
    "off",
    "weak",
    "blind",
];
// A nonzero factor r predicts q_a = r q_b, p_b = r p_a.
// The zero sentinel is an ordinary control with no such prediction.
const TESTS: [(&str, &str, f64); 10] = [
    ("forward", "scaled", 2.),
    // Repeat the same scaling after finding that both originals reach
    // the target by the time of the third return on the open road.
    ("scaled", "quarter", 2.),
    ("spring", "scaled_spring", 2.),
    ("wells", "scaled_wells", 2.),
    ("forward", "reverse", -1.),
    ("forward", "off", 0.),
    ("forward", "weak", 0.),
    ("forward", "spring", 0.),
    ("forward", "wells", 0.),
    ("forward", "blind", 0.),
];

fn setup((name, n, dose, tap, _): Road, device: &str) -> Setup {
    let mut s = Setup {
        n,
        dose,
        tap: if device == "blind" { 0. } else { tap },
        gap: (name == "narrow").then_some((0.012, 0.002)),
        ..Setup::default()
    };
    let r = match device {
        "quarter" => 4.,
        "scaled" | "scaled_spring" | "scaled_wells" => 2.,
        _ => 1.,
    };
    s.load.mu = r * r;
    s.load.gear = match device {
        "off" => 0.,
        "reverse" => -1.,
        "weak" => 0.25,
        _ => r,
    };
    s.load.spring = match device {
        "spring" | "scaled_spring" => s.load.spring,
        "wells" | "scaled_wells" => Spring::Wells {
            d: 0.01 / r,
            omega: 1.,
        },
        _ => Spring::Free,
    };
    s
}

fn first(t: &mut usize, condition: bool, section: usize) {
    if *t == 0 && condition {
        *t = section;
    }
}

fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn lamp_state(lamp: Lamp) -> [f64; 2] {
    [lamp.axial, lamp.spin]
}

struct Record {
    road: &'static str,
    name: &'static str,
    // First positive stored energy anywhere, then at the left central
    // pair, first q >= target and first |q| >= target at that same pair.
    hits: [usize; 4],
    // First entry is the initial state retained at the lamp. Only changes
    // are recorded. Section numbers are for the laboratory alone.
    changes: Vec<(usize, [f64; 2])>,
}

struct Run {
    lab: Lab,
    inv: Inventory,
    read: Reading,
    record: Record,
    q_max: f64,
    q_min: f64,
    deposit: Sum,
    refund: Sum,
    empty: usize,
}

impl Run {
    fn new(road: Road, name: &'static str) -> Self {
        let s = setup(road, name);
        let mut lab = Lab::new(s);
        let inv = lab.audit();
        Self {
            lab,
            inv,
            read: Reading::default(),
            record: Record {
                name,
                road: road.0,
                hits: [0; 4],
                changes: vec![(0, lamp_state(inv.source))],
            },
            q_max: s.load.initial().q,
            q_min: s.load.initial().q,
            deposit: Sum::default(),
            refund: Sum::default(),
            empty: 0,
        }
    }

    fn step(&mut self) {
        self.read = self.lab.step();
        self.inv = self.lab.audit();
        let t = self.lab.tick;
        let s = self.lab.world().setup();
        let x = self.lab.world().pairs()[s.n - 1];
        let local = s.load.density(x);
        for (slot, hit) in self.record.hits.iter_mut().zip([
            self.inv.receiver > 0.,
            local > 0.,
            x.q >= TARGET,
            x.q.abs() >= TARGET,
        ]) {
            first(slot, hit, t);
        }
        self.q_max = self.q_max.max(x.q);
        self.q_min = self.q_min.min(x.q);
        let w = self.read.cells[s.n - 1].work / s.n as f64;
        self.deposit.add(w.max(0.));
        self.refund.add((-w).max(0.));
        assert!((self.deposit.get() - self.refund.get() - local / s.n as f64).abs() < 1e-12);
        first(&mut self.empty, self.inv.light() == 0., t);
        let state = lamp_state(self.inv.source);
        if !same(&state, &self.record.changes.last().unwrap().1) {
            self.record.changes.push((t, state));
        }
    }

    fn skin_matches(&self, other: &Self) -> bool {
        self.lab
            .world()
            .skins()
            .iter()
            .zip(other.lab.world().skins())
            .all(|(a, b)| {
                let (ar, al) = a.waves();
                let (br, bl) = b.waves();
                same(ar, br) && same(al, bl)
            })
    }

    // Optical inventories in flight, momenta, steering bodies and width.
    // Individual interior optical cells are private to the transport.
    fn road_state(&self) -> [f64; 23] {
        let v = self.inv;
        [
            v.in_faces,
            v.in_bends,
            v.in_arms,
            v.in_span,
            v.optical_p.x,
            v.optical_p.z,
            v.bend_p[0].x,
            v.bend_p[0].z,
            v.bend_p[1].x,
            v.bend_p[1].z,
            v.crossing[0],
            v.crossing[1],
            v.outgoing[0],
            v.outgoing[1],
            v.steering[0].x,
            v.steering[0].z,
            v.steering[1].x,
            v.steering[1].z,
            v.slip[0],
            v.slip[1],
            v.width,
            v.kinetic[0],
            v.kinetic[1],
        ]
    }
}

#[derive(Default)]
struct Delta {
    // First divergent section for each reading. Zero means none by the cut.
    skin: usize,
    road: usize,
    flux: usize,
    cells: usize,
    dose: usize,
    axial: usize,
    spin: usize,
    energy: usize,
    // Maximum absolute residual over all recipient sites and sections.
    q: f64,
    p: f64,
    j: f64,
    work: f64,
    density: f64,
}

impl Delta {
    fn compare(&mut self, a: &Run, b: &Run, r: f64) {
        let t = a.lab.tick;
        let (x, y) = (&a.read, &b.read);
        first(&mut self.skin, !a.skin_matches(b), t);
        first(&mut self.road, !same(&a.road_state(), &b.road_state()), t);
        first(
            &mut self.flux,
            !same(&x.incident, &y.incident)
                || !same(&x.across, &y.across)
                || !same(&x.missed, &y.missed),
            t,
        );
        first(&mut self.cells, !same(&x.received, &y.received), t);
        let taken = |z: &Reading| z.received.iter().copied().collect::<Sum>().get().to_bits();
        first(&mut self.dose, taken(x) != taken(y), t);
        first(
            &mut self.axial,
            a.inv.source.axial.to_bits() != b.inv.source.axial.to_bits(),
            t,
        );
        first(
            &mut self.spin,
            a.inv.source.spin.to_bits() != b.inv.source.spin.to_bits(),
            t,
        );
        let energies = |z: Inventory| [z.front, z.back, z.receiver, z.source.energy(), z.energy()];
        first(
            &mut self.energy,
            !same(&energies(a.inv), &energies(b.inv)),
            t,
        );
        let (left, right) = (a.lab.world(), b.lab.world());
        let (u, v) = (left.setup().load, right.setup().load);
        for ((i, k), (g, h)) in left
            .pairs()
            .iter()
            .zip(right.pairs())
            .zip(x.cells.iter().zip(&y.cells))
        {
            if r != 0. {
                self.q = self.q.max((i.q - r * k.q).abs());
                self.p = self.p.max((r * i.p - k.p).abs());
            }
            self.j = self.j.max((g.j - h.j).abs());
            self.work = self.work.max((g.work - h.work).abs());
            self.density = self.density.max((u.density(*i) - v.density(*k)).abs());
        }
    }
}

const SIDE: &str = "name,tap,mu,gear,omega,d,strip,centre,positive,either,q_min,q_max,q_end,left_in,left_out,strip_in,strip_out,stored,absorbed,lost,empty,changes";

fn header() -> String {
    let mut s = String::from("road,n,dose,cut,factor");
    for side in ["a", "b"] {
        for field in SIDE.split(',') {
            write!(s, ",{field}_{side}").unwrap();
        }
    }
    s.push_str(",skin_diff,road_diff,flux_diff,plane_diff,total_diff,axial_diff,spin_diff,energy_diff,q_error,p_error,j_diff,work_diff,density_diff,local_error,energy_error,momentum_error,work_error,span_error,route_error,unresolved\n");
    s
}

fn row(table: &mut String, a: &Run, b: &Run, r: f64, delta: &Delta) {
    let s = a.lab.world().setup();
    write!(
        table,
        "{},{},{:.16e},{},{}",
        a.record.road, s.n, s.dose, a.lab.tick, r
    )
    .unwrap();
    for x in [a, b] {
        let t = x.lab.world().setup();
        let u = t.load;
        let d = match u.spring {
            Spring::Wells { d, .. } => d,
            _ => 0.,
        };
        write!(
            table,
            ",{},{},{},{},{:.16e},{d:.16e}",
            x.record.name,
            t.tap,
            u.mu,
            u.gear,
            u.omega()
        )
        .unwrap();
        for at in x.record.hits {
            write!(table, ",{at}").unwrap();
        }
        for value in [
            x.q_min,
            x.q_max,
            x.lab.world().pairs()[t.n - 1].q,
            x.deposit.get(),
            x.refund.get(),
            x.lab.paid.get(),
            x.lab.returned.get(),
            x.inv.receiver,
            x.lab.received.get(),
            x.lab.lost.get(),
        ] {
            write!(table, ",{value:.16e}").unwrap();
        }
        write!(table, ",{},{}", x.empty, x.record.changes.len() - 1).unwrap();
    }
    for onset in [
        delta.skin,
        delta.road,
        delta.flux,
        delta.cells,
        delta.dose,
        delta.axial,
        delta.spin,
        delta.energy,
    ] {
        write!(table, ",{onset}").unwrap();
    }
    // No q,p relation was tested on ordinary control pairs.
    let (x, y) = (&a.lab, &b.lab);
    for residual in [
        if r == 0. { -1. } else { delta.q },
        if r == 0. { -1. } else { delta.p },
        delta.j,
        delta.work,
        delta.density,
        x.local_error.max(y.local_error),
        x.balance_error.max(y.balance_error),
        x.momentum_error.max(y.momentum_error),
        x.work_error.max(y.work_error),
        x.span_error.max(y.span_error),
        x.route_error.max(y.route_error),
        x.unresolved.get().max(y.unresolved.get()),
    ] {
        write!(table, ",{residual:.16e}").unwrap();
    }
    table.push('\n');
}

fn run(road: Road, table: &mut String) -> Vec<Record> {
    let mut worlds = DEVICES.map(|name| Run::new(road, name));
    let mut tests = TESTS.map(|(a, b, r)| {
        let index = |s| DEVICES.iter().position(|&v| v == s).unwrap();
        (index(a), index(b), r, Delta::default())
    });
    for _ in 0..road.1 * road.4 {
        for world in &mut worlds {
            world.step();
        }
        for (a, b, r, delta) in &mut tests {
            delta.compare(&worlds[*a], &worlds[*b], *r);
        }
    }
    for (a, b, r, delta) in &tests {
        row(table, &worlds[*a], &worlds[*b], *r, delta);
    }
    worlds.into_iter().map(|w| w.record).collect()
}

// One event is a change in the displayed axial momentum or spin relative
// to the launch state. Neither an optical arrival nor a tick is an event.
// Observation never uses the numerical separation between events.
struct View<'a> {
    record: &'a Record,
    words: Vec<([u64; 2], usize)>,
}
impl<'a> View<'a> {
    fn new(record: &'a Record, digits: i32) -> Self {
        let encode = |v: f64| {
            if digits == 0 {
                v.to_bits()
            } else {
                (v * 10_f64.powi(digits)).round() as i64 as u64
            }
        };
        let initial = record.changes[0].1;
        let mut last = [0; 2];
        let mut words = Vec::new();
        for &(t, values) in record.changes.iter().skip(1) {
            let now = [
                encode(values[0] - initial[0]),
                encode(values[1] - initial[1]),
            ];
            if now != last {
                words.push((now, t));
                last = now;
            }
        }
        Self { record, words }
    }
}

fn admitted(road: &str, class: &str, model: &Record) -> bool {
    let location = if class == "uncertain" {
        matches!(model.road, "open" | "dim" | "bright" | "thin" | "thick")
    } else {
        model.road == road
    };
    location
        && match model.name {
            "blind" => false, // laboratory control only
            "reverse" => class == "signed",
            "quarter" => class == "wide",
            "scaled" | "scaled_spring" | "scaled_wells" => matches!(class, "scaled" | "wide"),
            _ => true,
        }
}

const CARRIAGE: &str = "road,case,class,precision,candidates,changes,strip,centre,positive,either,strip_word,strip_section,centre_word,centre_section,positive_word,positive_section,either_word,either_section,remaining,compatible\n";

fn decide(actual: &View<'_>, models: &[View<'_>], class: &str, precision: i32, table: &mut String) {
    let taken = actual.record;
    let mut live: Vec<_> = models
        .iter()
        .filter(|m| admitted(taken.road, class, m.record))
        .collect();
    let count = live.len();
    let mut proof = [(0, 0); 4];
    for (k, &(word, section)) in actual.words.iter().enumerate() {
        // A physically shorter prefix at the numerical cut is unresolved.
        // It cannot be eliminated by a clock or silence.
        live.retain(|m| m.words.get(k).is_none_or(|&(seen, _)| seen == word));
        assert!(!live.is_empty());
        for (label, stamp) in proof.iter_mut().enumerate() {
            if stamp.0 == 0
                && live.iter().all(|m| {
                    let hit = m.record.hits[label];
                    hit > 0 && m.words.get(k).is_some_and(|&(_, t)| hit <= t)
                })
            {
                assert!(taken.hits[label] > 0 && taken.hits[label] <= section);
                *stamp = (k + 1, section);
            }
        }
    }
    let level = if precision == 0 {
        "raw".to_owned()
    } else {
        format!("p{precision}")
    };
    write!(
        table,
        "{},{},{class},{level},{count},{}",
        taken.road,
        taken.name,
        actual.words.len()
    )
    .unwrap();
    for t in taken.hits {
        write!(table, ",{t}").unwrap();
    }
    for (index, section) in proof {
        write!(table, ",{index},{section}").unwrap();
    }
    let names: Vec<_> = live
        .iter()
        .map(|m| format!("{}/{}", m.record.road, m.record.name))
        .collect();
    writeln!(table, ",{},{}", names.len(), names.join("+")).unwrap();
}

fn carriage(data: &[Record]) -> String {
    let mut table = String::from(CARRIAGE);
    for digits in [0, 14, 12, 10, 8, 6] {
        let views: Vec<_> = data.iter().map(|r| View::new(r, digits)).collect();
        for actual in &views {
            let r = actual.record;
            if r.road != "open" && r.name != "forward" {
                continue;
            }
            for class in ["aligned", "signed", "scaled", "wide", "uncertain"] {
                if class == "uncertain" && r.road != "open" {
                    continue;
                }
                if admitted(r.road, class, r) {
                    decide(actual, &views, class, digits, &mut table);
                }
            }
        }
    }
    table
}

fn main() {
    let mut paths = env::args_os().skip(1);
    let out = PathBuf::from(paths.next().expect("harp_scale NEW_DIRECTORY"));
    assert!(paths.next().is_none(), "harp_scale NEW_DIRECTORY");
    fs::create_dir(&out).unwrap();
    let mut table = header();
    let data: Vec<_> = ROADS
        .into_iter()
        .flat_map(|road| run(road, &mut table))
        .collect();
    for (file, csv) in [("scale.csv", table), ("carriage.csv", carriage(&data))] {
        let fields = csv.lines().next().unwrap().split(',').count();
        assert!(csv.lines().all(|line| line.split(',').count() == fields));
        assert!(csv.len() < 1_000_000);
        fs::write(out.join(file), csv).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_readings_accompany_unequal_travel() {
        let road = ROADS[0];
        let mut a = Run::new(road, "forward");
        let mut b = Run::new(road, "scaled");
        let mut c = Run::new(road, "quarter");
        let mut d = Delta::default();
        let mut e = Delta::default();
        for _ in 0..road.1 * road.4 {
            a.step();
            b.step();
            c.step();
            d.compare(&a, &b, 2.);
            e.compare(&b, &c, 2.);
        }
        assert_eq!(a.record.changes, b.record.changes);
        assert_eq!(b.record.changes, c.record.changes);
        for d in [&d, &e] {
            assert_eq!((d.skin, d.road, d.flux, d.cells, d.energy), (0, 0, 0, 0, 0));
            assert_eq!((d.q, d.p, d.j, d.work, d.density), (0., 0., 0., 0., 0.));
        }
        assert!(a.record.hits[2] > 0 && a.record.hits[2] < 22 * road.1);
        assert!(b.record.hits[2] > 22 * road.1 && c.record.hits[2] == 0);
        let mut csv = header();
        row(&mut csv, &a, &b, 2., &d);
        let mut lines = csv.lines();
        assert_eq!(
            lines.next().unwrap().split(',').count(),
            lines.next().unwrap().split(',').count()
        );
        let mut observation = String::from(CARRIAGE);
        let models = [
            View::new(&a.record, 0),
            View::new(&b.record, 0),
            View::new(&c.record, 0),
        ];
        decide(&models[0], &models, "scaled", 0, &mut observation);
        let first: Vec<_> = observation.lines().last().unwrap().split(',').collect();
        assert!(first[15].parse::<usize>().unwrap() >= b.record.hits[2]);
        decide(&models[0], &models, "wide", 0, &mut observation);
        let last: Vec<_> = observation.lines().last().unwrap().split(',').collect();
        assert_eq!(&last[14..18], &["0", "0", "0", "0"]);
    }
}
