#![forbid(unsafe_code)]
use aether_kiln::{lab::WORK, Kiln, Result, Transport, RESPONSES};

fn main() -> Result<()> {
    println!("reader  A  C    spread     at 64   waited   repeat    at equilibrium");
    for response in RESPONSES {
        for ends in [[-1, -1], [-1, 1]] {
            let mut k = Kiln::new(2, ends, response.press(), Transport::default())?;
            let s = k.wait(64)?.end;
            let mut late = k.clone();
            let mut flat = k.clone();
            flat.rest()?;
            flat.level(20., 0.)?;
            late.wait(64)?;
            let read = |k: &mut Kiln| -> Result<f64> {
                k.push(WORK, 1)?;
                Ok(k.wait(64)?.dry())
            };
            let first = read(&mut k)?;
            println!(
                "{response:6?} {:2} {:2}  {:8.6}  {:8.6} {:8.6} {:8.6}  {:8.6}",
                ends[0],
                ends[1],
                s.span,
                first,
                read(&mut late)?,
                read(&mut k)?,
                read(&mut flat)?
            );
        }
    }
    println!("Mesh 2. Entries after spread are dry work. Equilibrium is a matched preparation.");
    Ok(())
}
