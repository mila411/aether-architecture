#![forbid(unsafe_code)]
use aether_skein::{balance, Chamber, Fibre, Result, B};
fn main() -> Result<()> {
    let setup = balance::prepare(-1, 1, 0, 0., "near")?;
    for m in [Fibre::ideal(), Fibre::fixed_rate(), Fibre::default()] {
        let mut w = Chamber::new(setup, 2, [m; 2])?;
        println!("road {m:?}");
        for n in 1..=32 * 128 {
            w.advance()?;
            if n % 512 == 0 {
                let x = w.heads()[B];
                let t = w.total();
                println!(
                    "{}  hand {:+.5}  offset {:+.5}  I {:+.5}  energy {:.5}  road heat {:.5}",
                    n / 128,
                    x.y,
                    x.offset(),
                    t.charge,
                    t.mechanical,
                    t.path_heat.iter().sum::<f64>()
                );
            }
        }
    }
    Ok(())
}
