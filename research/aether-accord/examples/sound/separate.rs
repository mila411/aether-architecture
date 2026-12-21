use super::*;
use aether_accord::junction::{Junction, Ports};
use aether_vigil::circulation::steps;

fn enter(z: &mut Junction, i: usize, x: Ray, a: &mut Audit) {
    let e = z.energy();
    let lost = z.path(i, x);
    a.book(e, x.energy(), z.energy(), lost);
}
fn meet(z: &mut Junction, a: &mut Audit) -> Ports {
    let e = z.energy();
    let r = z.meet();
    a.book(e, 0., z.energy(), r.exported());
    r
}

pub fn cadence() {
    println!("wire,cells,pace,drive,block,first_count,second_count,q1,q2,gap,first,second,plus,minus,fraction,moving,stored,error");
    for cells in [1, 7, 12] {
        let mut ready = Junction::new(Wiring::Cross, cells);
        let mut book = Audit::default();
        for n in 1..=PAST {
            for (i, x) in past(n, [48, 16]).into_iter().enumerate() {
                enter(&mut ready, i, x, &mut book);
            }
            meet(&mut ready, &mut book);
        }
        for wire in [Wiring::Cross, Wiring::Equal] {
            for pace in [
                "even",
                "slow",
                "fast",
                "bursts",
                "pause",
                "irregular",
                "rush",
                "stagger",
            ] {
                for drive in ["tone", "change"] {
                    let mut z = ready.clone();
                    z.wiring = wire;
                    let mut a = book;
                    let mut counts = [0; 2];
                    for k in 0..BLOCKS {
                        let start = z.paths.map(|p| p.q);
                        let mut b = Block::default();
                        for n in k * WIDTH + 1..=(k + 1) * WIDTH {
                            for (i, times) in [1, steps(pace, n)].into_iter().enumerate() {
                                for _ in 0..times {
                                    counts[i] += 1;
                                    enter(&mut z, i, readout(drive, counts[i])[i], &mut a);
                                }
                            }
                            let p = meet(&mut z, &mut a);
                            b.first += p.arms[0].energy();
                            b.second += p.arms[1].energy();
                            b.minus += p.minus.energy();
                            b.plus += p.plus.energy();
                            b.count += 1;
                        }
                        b.delta = std::array::from_fn(|i| z.paths[i].q - start[i]);
                        let [x, y] = z.paths;
                        println!(
                            "{},{cells},{pace},{drive},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                            wire.name(),
                            k + 1,
                            counts[0],
                            counts[1],
                            x.q,
                            y.q,
                            x.q - y.q,
                            b.first,
                            b.second,
                            b.plus,
                            b.minus,
                            frac(b.minus, b.total()),
                            b.matched() as u8,
                            z.energy(),
                            a.peak
                        );
                    }
                }
            }
        }
    }
}
