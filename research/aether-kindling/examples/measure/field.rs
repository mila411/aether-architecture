//! No site has zero dose. There is no unequal allocation between lines.
use super::*;

fn translate(mut f: Sky) -> Sky {
    for a in &mut f {
        a.rotate_right(5);
    }
    f.rotate_right(1);
    f
}

fn sample(name: &str, law: Law, contrast: f64, masks: &[u16]) {
    let cells = (3 * N) as f64;
    let (high, low) = (
        ((1. + contrast) / cells).sqrt(),
        ((1. - contrast) / cells).sqrt(),
    );
    let bound = 1. + cells * (AMBIENT - ((AMBIENT + high * high) * (AMBIENT + low * low)).sqrt());
    for j in 0..96 {
        let idx = masks.len() * j / 96;
        let m = [0, 307, 613].map(|d| masks[(idx + d) % masks.len()]);
        let input =
            m.map(|mask| std::array::from_fn(|i| if mask >> i & 1 == 1 { high } else { low }));
        let mut a = World::new(law, Route::Forward, FLIGHT, input);
        let mut b = World::new(law, Route::Forward, FLIGHT, translate(input));
        let mut peak = [0f64; 3];
        let mut tally = [Episodes::default(); 3];
        let mut blocks = [0; 4];
        let mut paid = 0.;
        let mut away = 0.;
        let mut mismatch = 0;
        for _ in 0..64 {
            let mut band = [0.; 3];
            for _ in 0..WIDTH {
                let out = a.step().output.map(|x| x.field);
                let moved = b.step().output.map(|x| x.field);
                for (x, y) in translate(out).iter().flatten().zip(moved.iter().flatten()) {
                    mismatch += usize::from(x.to_bits() != y.to_bits());
                }
                for i in 0..3 {
                    peak[i] = peak[i].max(a.sheets[i].stored());
                    for k in 0..N {
                        let sent = TAP * out[i][k].powi(2);
                        paid += sent;
                        band[i] += sent;
                        if input[i][k] == input[i][(k + 1) % N] {
                            away += sent;
                        }
                    }
                }
            }
            blocks[band.iter().filter(|&&x| x >= FLOOR).count()] += 1;
            for (e, p) in tally.iter_mut().zip(band) {
                e.push(p, FLOOR);
            }
        }
        assert_eq!(mismatch, 0);
        assert!(a.error().max(b.error()) < 1e-10);
        assert!(a.exports <= bound + 1e-10);
        let earliest = tally
            .iter()
            .map(|e| e.first)
            .filter(|&t| t > 0)
            .min()
            .unwrap_or(0);
        let mut lead = -1;
        if earliest != 0 {
            let mut tied = tally
                .iter()
                .enumerate()
                .filter(|(_, e)| e.first == earliest);
            let index = tied.next().unwrap().0;
            lead = if tied.next().is_none() {
                index as i32
            } else {
                -2
            };
        }
        print!("{name},{contrast},{j},{bound:.12e},{paid:.12e},{away:.12e},{lead}");
        for i in 0..3 {
            let e = tally[i];
            print!(
                ",{:012b},{:.12e},{:.12e},{},{},{},{}",
                m[i],
                peak[i],
                e.light,
                e.first,
                e.last,
                e.runs,
                e.censored()
            );
        }
        println!(
            ",{},{},{},{},{mismatch},{:.5e}",
            blocks[0],
            blocks[1],
            blocks[2],
            blocks[3],
            a.error().max(b.error())
        );
    }
}

pub fn measure() {
    print!("material,contrast,index,bound,total,interior,lead");
    for i in 0..3 {
        print!(",mask{i},peak_work{i},tap{i},first{i},last{i},runs{i},censored{i}");
    }
    println!(",dark,single,pair,all,mismatch,error");
    let m: Vec<_> = (0u16..1 << N)
        .filter(|x| x.count_ones() as usize == N / 2)
        .collect();
    for c in [0., 0.0001, 0.1, 0.5, 0.9] {
        sample("first", Law::default(), c, &m);
        sample("relay", relay(), c, &m);
    }
    sample(
        "no_spring",
        Law {
            link: 0.,
            ..relay()
        },
        0.9,
        &m,
    );
}
