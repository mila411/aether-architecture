//! All 49 claims in one medium. Successive replays change one physical
//! event. The distance search belongs entirely to the laboratory.
use super::*;
use aether_vestige::reader;
use std::collections::VecDeque;

/// Seed with distance one, so the diagonal counts a nonempty walk.
fn distances(b: Bonds, from: usize) -> Vec<usize> {
    let mut d = vec![usize::MAX; b.depth * b.width];
    let mut work = VecDeque::from([(from, 0)]);
    while let Some((i, t)) = work.pop_front() {
        let (a, b) = b.receivers(i);
        for j in [a, b] {
            if d[j] == usize::MAX {
                d[j] = t + 1;
                work.push_back((j, t + 1));
            }
        }
    }
    d
}

enum Change {
    Intact,
    Launch(usize),
    Opposite(usize),
    All(usize),
}
struct Column {
    hits: Vec<Vec<Meeting>>,
    taken: f64,
    error: f64,
}

fn run(mut w: World, change: Change, steps: usize) -> Column {
    let map = w.bonds;
    let mut hits = vec![vec![]; map.depth];
    let mut taken = 0.;
    let supply = w.energy();
    let mut paid = 0.;
    let mut error = 0_f64;
    for t in 0..steps {
        w.inspect(false, |i, m| {
            paid += m.paid;
            if i % WIDTH == 0 {
                hits[i / WIDTH].push(m);
            }
        });
        match change {
            Change::Launch(y) if t == 0 => taken = w.collect(map.index(y, 0)),
            Change::All(y) => taken += w.collect(map.index(y, 0)),
            Change::Opposite(y) if t == 22 => {
                taken = -w.replace(map.index(y, WIDTH / 2), Rotor::default())
            }
            _ => {}
        }
        error = error.max((supply - w.energy() - paid - taken).abs());
    }
    assert!(error < 2e-10);
    Column { hits, taken, error }
}

fn receipt(m: Meeting) -> i32 {
    m.flash().map_or(0, reader::units)
}
fn first_input(a: &[Meeting], b: &[Meeting]) -> i32 {
    first(a, b, |x, y| light(x.rays, y.rays))
}

fn outcome(law: Law, h: &[Meeting]) -> String {
    let paid = h[24..].iter().filter(|m| m.paid > 0.).count();
    let accepted = h[24..]
        .iter()
        .filter(|m| reader::read(receipt(**m)).settle())
        .count();
    format!(
        "{},{},{},{paid},{accepted}",
        turn(law, h, 24),
        receipt(h[39]),
        receipt(h[44])
    )
}

pub fn splice() {
    let material = mat(1. / 64.);
    let b = Bonds::stack(Wiring::Splice);
    let w = World::uniform(b, material, start());
    let reference = watch(&mut ring(material), END);
    let full = run(w.clone(), Change::Intact, END);
    for local in &full.hits {
        assert_eq!(local, &reference);
        for (a, r) in local.iter().zip(&reference) {
            assert!(light(a.rays, r.rays) && light(a.out, r.out));
            assert!(same(a.before, r.before) && same(a.after, r.after));
            assert_eq!(a.paid.to_bits(), r.paid.to_bits());
        }
    }
    println!("donor,target,reached,hops,across,matched,renewal,code39,code44,first_in,turn,at39,at44,paid,accepted,far_in,far_turn,far39,far44,far_paid,far_accepted,all_in,all_turn,all39,all44,all_paid,all_accepted,collected,removed,all_collected,error");
    for y in 0..DEPTH {
        let d = distances(b, b.index(y, 0));
        let f = distances(b, b.index(y, WIDTH / 2));
        let reached = d.iter().filter(|&&v| v != usize::MAX).count();
        assert_eq!(reached, WIDTH * DEPTH);
        let launch = run(w.clone(), Change::Launch(y), VIEW);
        let far = run(w.clone(), Change::Opposite(y), VIEW);
        let all = run(w.clone(), Change::All(y), VIEW);
        let error = full.error.max(launch.error).max(far.error).max(all.error);
        for u in 0..DEPTH {
            let p = b.index(u, 0);
            let (base, a, r) = (&full.hits[u][..VIEW], &launch.hits[u], &far.hits[u]);
            let (changed, other) = (first_input(a, base), first_input(r, base));
            assert!(changed < 0 || changed as usize >= d[p]);
            assert!(other < 0 || other as usize >= 23 + f[p]);
            let c = &all.hits[u];
            let every = first_input(c, base);
            assert!(every < 0 || every as usize >= d[p]);
            println!("{y},{u},{reached},{},{},{END},{},{},{},{changed},{},{other},{},{every},{},{},{},{},{error}",
                d[p],f[p],turn(material.law,base,24),receipt(base[39]),receipt(base[44]),
                outcome(material.law,a),outcome(material.law,r),outcome(material.law,c),
                launch.taken,far.taken,all.taken);
        }
    }
}
