use aether_riffle::bed::{Bed, Reaction, HOLES, SOURCE};
use aether_riffle::passage::{Absorption, UNIT};
use aether_riffle::{Cell, Field, Mixer, SIX};
use std::collections::BTreeMap;

pub fn passage() {
    let law = Absorption::survey();
    let a = &law.audit;
    println!("states,orbits,edges,loop_orbits,assignments,expanded,target_mass,step,unit,home,away,waiting,lost,home_floor,home_ceiling");
    for p in law.trace(512) {
        if p.age <= 8 || p.age % 16 == 0 || p.waiting == 0 {
            println!(
                "{},{},{},{},{},{},{},{},{UNIT},{},{},{},{},{:.12},{:.12}",
                a.states,
                a.orbits,
                a.edges,
                a.self_loops,
                a.assignments,
                a.expanded,
                a.target_mass,
                p.age,
                p.original,
                p.elsewhere,
                p.waiting,
                p.rounding(),
                p.original as f64 / UNIT as f64,
                p.upper_original() as f64 / UNIT as f64
            );
        }
    }
}

pub fn products() {
    let mixer = Mixer::new(SIX);
    println!(
        "rule,from,launch_hits,ways,none,one,two,three,old_plus,old_minus,other,source,reverse"
    );
    let thin = Field([
        Cell::EMPTY,
        Cell::PAIR,
        Cell::EMPTY,
        Cell::EMPTY,
        Cell::PAIR,
        Cell::EMPTY,
    ]);
    for rule in Reaction::ALL {
        for (label, start) in [
            ("launch", SOURCE),
            ("holes", HOLES),
            ("thin", thin),
            ("full", Field([Cell::DARK; 6])),
        ] {
            let (bed, mask) = Bed::new(start, rule);
            let out = mixer.scatter(bed.active());
            let mut hits = [0; 4];
            let (mut a, mut b, mut c) = (0, 0, 0);
            for &(v, n) in &out.rows {
                let mask = rule.mask(v);
                hits[mask.count_ones() as usize] += n;
                a += (mask & 1).count_ones() * n;
                b += (mask & 8).count_ones() * n;
                c += (mask & !9).count_ones() * n;
            }
            assert_eq!(hits[1] + 2 * hits[2] + 3 * hits[3], a + b + c);
            println!(
                "{rule:?},{label},{},{},{},{},{},{},{a},{b},{c},{},{}",
                mask.count_ones(),
                out.denominator,
                hits[0],
                hits[1],
                hits[2],
                hits[3],
                out.count(SOURCE),
                out.count(SOURCE.inverted())
            );
        }
    }
}

pub fn locations() {
    println!("age,view,outputs,right,ways,accuracy");
    let mixer = Mixer::new(SIX);
    let out = mixer.scatter(HOLES);
    for (age, rows) in [(0, vec![(HOLES, 1)]), (1, out.rows)] {
        for view in ["energy", "light", "intensity", "one", "counts", "binding"] {
            let mut freq = BTreeMap::new();
            for &(s, n) in &rows {
                for offset in 0..3 {
                    let mut v = s.0;
                    v.rotate_right(offset);
                    let key = match view {
                        "energy" => v.map(|c| i16::from(c.count())),
                        "light" => v.map(|c| i16::from(c.sum())),
                        "intensity" => v.map(|c| i16::from(c.sum()).abs()),
                        "one" => [i16::from(v[0].sum()), 0, 0, 0, 0, 0],
                        "counts" => v.map(|c| i16::from(10 * c.plus() + c.minus())),
                        "binding" => v.map(|c| i16::from(Reaction::Three.takes(c))),
                        _ => unreachable!(),
                    };
                    freq.entry(key).or_insert([0; 3])[offset] += n;
                }
            }
            let right: u32 = freq.values().map(|a| a.iter().max().unwrap()).sum();
            let ways: u32 = freq.values().flatten().sum();
            println!(
                "{age},{view},{},{right},{ways},{:.12}",
                freq.len(),
                f64::from(right) / f64::from(ways)
            );
        }
    }
}

/// Leave out every subset of sites. The instrument gets only mobile
/// light after the reaction, with no access to the binding products.
pub fn windows() {
    println!("mask,sites,views,ambiguous,open,spent,certain_open,certain_spent,errors,ways");
    let out = Mixer::new(SIX).scatter(HOLES);
    for mask in 0..64u8 {
        let mut joint = BTreeMap::new();
        for &(arrival, n) in &out.rows {
            let (bed, hit) = Bed::new(arrival, Reaction::Three);
            let mut field = bed.active().light();
            for (i, m) in field.iter_mut().enumerate() {
                if mask & (1 << i) == 0 {
                    *m = 0
                }
            }
            joint.entry(field).or_insert([0u32; 2])[usize::from(hit != 0)] += n;
        }
        let (mut clean, mut bound, mut ambiguous, mut open, mut spent, mut errors) =
            (0, 0, 0, 0, 0, 0);
        for &[a, b] in joint.values() {
            open += a;
            spent += b;
            errors += a.min(b);
            if a == 0 {
                bound += b
            } else if b == 0 {
                clean += a
            } else {
                ambiguous += 1
            }
        }
        println!(
            "{mask},{},{},{ambiguous},{open},{spent},{clean},{bound},{errors},{}",
            mask.count_ones(),
            joint.len(),
            out.denominator
        );
    }
}

/// Visit one site at each encounter. Read immediately after capture.
/// Only the stronger instrument gets boundary currents. The laboratory
/// also knows where a capture occurred for the continuity audit.
pub fn scans() {
    let gas = Mixer::new(SIX);
    println!("case,step,branch,arrival,site,mobile,observed,current,cumulative,corrected,true_sum,behind");
    let run = |label: &str, start: u32, cycle: [u32; 6], repeats: bool| {
        let (mut b, _) = Bed::new(HOLES, Reaction::Three);
        let mut m = b.step(&gas, start).unwrap();
        let origin = b;
        let (mut scan, mut flow, mut missed) = (0, 0, 0);
        let mut branch = start;
        for (i, choice) in cycle.into_iter().enumerate() {
            let f = b.active();
            let at = f.light()[i];
            scan += i16::from(at);
            let actual: i16 = f.light().into_iter().map(i16::from).sum();
            let current = if i < 5 {
                gas.flux(f, choice, std::array::from_fn(|j| j <= i))
                    .unwrap()
            } else {
                0
            };
            println!(
                "{label},{i},{branch},{m},{i},{f},{at},{current},{scan},{},{actual},{missed}",
                scan + flow
            );
            if i == 5 {
                assert_eq!(scan + flow, actual + 3 * missed);
            }
            branch = choice;
            m = b.step(&gas, branch).unwrap();
            missed += i16::from(m & ((1 << (i + 1)) - 1) != 0);
            flow += current;
        }
        if repeats {
            assert_eq!(origin, b)
        }
    };
    run("open_black", 12470, [12470; 6], true);
    run("spent_black", 154, [89, 89, 225, 225, 133, 327], true);
    run("open_bars", 111, [149, 767, 149, 767, 149, 767], true);
    run("spent_bars", 561, [153, 305, 153, 305, 153, 305], true);
    run("behind", 12470, [8929, 0, 0, 0, 0, 0], false);
    run("ahead", 12470, [496, 0, 0, 0, 0, 0], false);
}
