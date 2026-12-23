//! The true available energy for these eight equally spaced knots
//! is dyadic. The neighbouring prices differ by one binary64 step.
use aether_ebb::{Field, Meter, Result};

fn last(mut u: Field) -> Result<usize> {
    while let Some(v) = u.flight()?.next()? {
        u = v;
    }
    Ok(u.shocks())
}
pub fn edge() {
    println!("drift,patterns,unresolved,one,missed,at_limit,above_limit,errors");
    for boost in [0., -2., 4.] {
        let mut count = 0;
        let mut unresolved = 0;
        let mut errors = 0;
        let mut wrong = [0; 3];
        for k in 0..3usize.pow(8) {
            let mut j = k;
            let x: [i32; 8] = std::array::from_fn(|_| {
                let a = (j % 3) as i32 - 1;
                j /= 3;
                a
            });
            let u = Field::through(6., &x.map(|v| v as f64 + boost)).unwrap();
            match last(u.clone()) {
                Ok(1) => count += 1,
                Ok(_) => continue,
                Err(_) => {
                    unresolved += 1;
                    continue;
                }
            }
            let s = (0..8)
                .map(|i| {
                    let a = x[i];
                    let b = x[(i + 1) % 8];
                    a * a + a * b + b * b
                })
                .sum::<i32>();
            let cap = (8 * s - 3 * x.iter().sum::<i32>().pow(2)) as f64 / 64.;
            for (i, work) in [cap.next_down(), cap, cap.next_up()]
                .into_iter()
                .enumerate()
            {
                let meter = Meter {
                    clock_share: 0.,
                    work,
                    ..Meter::default()
                };
                match meter.run(u.clone(), |_| Ok(())) {
                    Ok(r) => wrong[i] += usize::from(r.work != usize::from(i == 0)),
                    Err(_) => errors += 1,
                }
            }
        }
        println!(
            "{boost},6561,{unresolved},{count},{},{},{},{errors}",
            wrong[0], wrong[1], wrong[2]
        );
    }
}
