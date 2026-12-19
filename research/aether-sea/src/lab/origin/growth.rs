use super::*;
use std::collections::{BTreeSet, VecDeque};

// This is a post-mortem. The solver cannot ask for these numbers.
pub(super) fn steps(cloud: &Cloud) -> Vec<Vec<Option<usize>>> {
    let n = cloud.count();
    let mut incident = vec![Vec::new(); n];
    for (i, j, _) in cloud.bonds() {
        incident[i].push(j);
        incident[j].push(i);
    }
    (0..n)
        .map(|root| {
            let mut distance = vec![None; n];
            distance[root] = Some(0);
            let mut queue = VecDeque::from([root]);
            while let Some(i) = queue.pop_front() {
                for &j in &incident[i] {
                    if distance[j].is_none() {
                        distance[j] = distance[i].map(|d| d + 1);
                        queue.push_back(j);
                    }
                }
            }
            distance
        })
        .collect()
}

pub(super) fn birth() -> Result {
    println!("case,offers,contacts,captures,links,awake,sources,sounders,flashes,first_red,free,kinetic,locked,fuel,field,heat,spin_error,energy_error");
    for (name, rule) in [
        ("closed", Rule::Bind),
        ("still", Rule::Still),
        ("mix", Rule::Mix),
        ("bind", Rule::Bind),
    ] {
        let mut t = Trial::new(N, UNITS, rule, RECALL, SEED)?;
        let budget = t.cloud.budget().total();
        let mut counts = [0usize; N];
        let (mut hits, mut captures, mut sounds) = (0, 0, 0);
        let mut first = None;
        for offers in 0..=run_in(N, UNITS) {
            if offers > 0 && name != "closed" {
                let (pair, result) = t.next(|_| Device::Natural)?;
                if let Some(hit) = result {
                    hits += 1;
                    captures += usize::from(hit.captured);
                    for (id, flash) in pair.into_iter().zip(hit.flashes) {
                        if let Some(e) = flash {
                            counts[id] += 1;
                            sounds += usize::from(e.sent[1] > 0.);
                            if e.received[2] > 0. {
                                first.get_or_insert(hits);
                            }
                        }
                    }
                }
            }
            if offers == 0 || offers.is_power_of_two() || offers == run_in(N, UNITS) {
                let g = &t.cloud;
                let b = g.budget();
                let links = g.bonds().count();
                let awake = (0..N).filter(|&i| g.awake(i)).count();
                let sources = counts.iter().filter(|&&x| x > 0).count();
                let flashes = counts.iter().sum::<usize>();
                println!("{name},{offers},{hits},{captures},{links},{awake},{sources},{sounds},{flashes},{},{:.5},{:.5},{:.5},{:.8},{:.10e},{:.10e},{:.4e},{:.4e}",
                    num(first), b.free, b.kinetic, b.locked, b.fuel, b.field, b.heat,
                    b.spin.abs(), (b.total() - budget).abs());
            }
        }
    }
    Ok(())
}

pub(super) fn bonds() -> Result {
    println!("offer,contact,kind,i,j,weight,spin");
    let mut t = Trial::new(N, UNITS, Rule::Bind, RECALL, SEED)?;
    let mut seen = [false; N];
    let mut hits = 0;
    for offer in 1..=run_in(N, UNITS) {
        let (pair, result) = t.next(|_| Device::Natural)?;
        if let Some(hit) = result {
            hits += 1;
            if hit.captured {
                let [i, j] = pair;
                let weight = t
                    .cloud
                    .bonds()
                    .find(|&(a, b, _)| a == i.min(j) && b == i.max(j))
                    .ok_or("missing new association")?
                    .2;
                println!("{offer},{hits},bind,{i},{j},{weight},");
            }
            for (i, flash) in pair.into_iter().zip(hit.flashes) {
                if flash.is_some() && !seen[i] {
                    seen[i] = true;
                    let spin = t.cloud.rotor(i).ok_or("missing rotor")?.spin();
                    println!("{offer},{hits},flash,{i},,,{spin:.9}");
                }
            }
        }
    }
    Ok(())
}

// Two equal numbers of accepted contacts, even when the acceptance rates differ.
fn window(t: &mut Trial) -> Result<BTreeSet<[usize; 2]>> {
    let mut pairs = BTreeSet::new();
    let mut left = 3 * t.cloud.count();
    for _ in 0..(32 * t.cloud.count().pow(2)) {
        let ([i, j], hit) = t.next(|_| Device::Dark)?;
        if hit.is_some() {
            pairs.insert([i.min(j), i.max(j)]);
            left -= 1;
            if left == 0 {
                return Ok(pairs);
            }
        }
    }
    Err("insufficient contacts in observation window")
}

pub(super) fn scale() -> Result {
    println!("case,n,units,recall,seed,free,links,largest,connected,pairs,within1,within2,within3,span,seen1,seen2,shared,union");
    for n in [16, 32, 64, 128] {
        for (name, rule, units, recall) in [
            ("mix", Rule::Mix, UNITS, RECALL),
            ("open", Rule::Open, UNITS, RECALL),
            ("single", Rule::Bind, 1, RECALL),
            ("double", Rule::Bind, 2, RECALL),
            ("triple", Rule::Bind, 3, RECALL),
            ("bind", Rule::Bind, UNITS, RECALL),
            ("uniform", Rule::Bind, UNITS, 0.0),
            ("repeat", Rule::Bind, UNITS, 0.9),
        ] {
            for seed in 1..=8 {
                let mut t = Trial::new(n, units, rule, recall, seed)?;
                for _ in 0..run_in(n, units) {
                    t.next(|_| Device::Dark)?;
                }
                let graph = steps(&t.cloud);
                let largest = graph
                    .iter()
                    .map(|row| row.iter().flatten().count())
                    .max()
                    .unwrap();
                let distances = graph
                    .iter()
                    .enumerate()
                    .flat_map(|(i, row)| row[i + 1..].iter().flatten())
                    .copied()
                    .collect::<Vec<_>>();
                let within = |d| distances.iter().filter(|&&x| x <= d).count();
                let span = distances.iter().max();
                let links = t.cloud.bonds().count();
                let free = t.cloud.budget().free;
                let a = window(&mut t)?;
                let b = window(&mut t)?;
                println!("{name},{n},{units},{recall},{seed},{free},{links},{largest},{},{},{},{},{},{},{},{},{},{}",
                    distances.len(), n * (n - 1) / 2, within(1), within(2), within(3), num(span),
                    a.len(), b.len(), a.intersection(&b).count(), a.union(&b).count());
            }
        }
    }
    Ok(())
}
