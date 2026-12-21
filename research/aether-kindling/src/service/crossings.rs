//! Replay only the retrospectively selected transitions. The checker derives
//! the list independently from all 720 histories, including the failures.
use super::*;

// One-based row indices in the published unequal-preparation grid.
const CHOSEN: [usize; 16] = [
    158, 159, 232, 233, 234, 256, 316, 317, 331, 332, 396, 397, 398, 556, 557, 631,
];

fn setting(row: usize) -> (Law, f64) {
    let mut n = row - 1;
    let mut next = |values: &[f64]| {
        let x = values[n % values.len()];
        n /= values.len();
        x
    };
    let dose = next(&[0.1, 0.25, 0.5, 0.75, 0.9]);
    let saturation = next(&[0.002, 0.005, 0.02, 0.2]);
    let pressure = next(&[3e-4, 1e-6, 1e-10]);
    let gain = next(&[0.12, 0.18, 0.25, 0.35]);
    let exchange = next(&[0.0625, 0.25, 0.5]);
    assert_eq!(n, 0);
    (
        Law {
            exchange,
            gain,
            pressure,
            saturation,
            ..Law::default()
        },
        dose,
    )
}

pub fn report(native: bool) -> io::Result<()> {
    println!("setting,exchange,gain,pressure,saturation,dose,at,key,state,tap0,tap1,tap2,charge0,charge1,charge2,ordinal0,ordinal1,ordinal2,result0,result1,result2,fresh,duplicate,conflict,paid,error");
    for row in CHOSEN {
        let (law, dose) = setting(row);
        let mut initial = twins();
        initial[0][0] = dose.sqrt();
        let trial = Trial {
            name: "crossing",
            law,
            initial,
            route: Route::Comb,
            fault: Fault::None,
            repeat: false,
        };
        let trace = run(trial, native, 4096)?;
        if native && trace != run(trial, false, 4096)? {
            return Err(io::Error::other(format!(
                "worker and replay disagree at setting {row}"
            )));
        }
        for (k, r) in trace.row.iter().enumerate() {
            let at = (k + 1) * WIDTH;
            let state: String = r.results.iter().map(|x| mark(x.state)).collect();
            print!(
                "{row},{},{},{},{},{dose},{at},{},{state}",
                law.exchange, law.gain, law.pressure, law.saturation, r.key
            );
            for h in &trace.history {
                let tap: f64 = h[at - WIDTH..at]
                    .iter()
                    .map(|e| TAP * energy(&View::parse(e.received).field))
                    .sum();
                print!(",{tap:.12e}");
            }
            for c in r.charges {
                print!(",{c:.12e}");
            }
            for x in r.results {
                print!(",{}", x.ordinal);
            }
            for x in r.results {
                print!(",{}", x.result);
            }
            println!(
                ",{},{},{},{:.12e},{:.5e}",
                r.fresh, r.duplicate, r.conflict, r.paid, r.error
            );
        }
    }
    Ok(())
}
