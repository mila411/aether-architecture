#![forbid(unsafe_code)]
use aether_kiln::{
    lab::WORK,
    reader::{DOSE, READER},
    Kiln, Result, Transport, B, RESPONSES,
};
fn predecessor() -> Result<()> {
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

fn ask(q: usize, gap: usize, mode: &str) -> Result<()> {
    println!("Kiln, mesh {q}. First at 64. Second after {gap}. Input {mode}.");
    println!(
        "History     initial T    first dry   waited dry    twice dry    input 1+2    exported"
    );
    for (ends, title) in [([-1, -1], "aligned"), ([-1, 1], "opposed")] {
        let mut k = Kiln::new(q, ends, READER, Transport::default())?;
        let written = k.wait(64)?;
        let mut other = k.clone();
        let u = (DOSE / 4.).sqrt();
        let offer = |w: &mut Kiln| match mode {
            "kick" => w.kick(u),
            "impact" => w.impact(u),
            "dose" => w.push(DOSE, 1),
            _ => Err("expected dose, kick or impact"),
        };
        let first = offer(&mut k)?;
        let r = k.wait(gap)?;
        other.wait(gap)?;
        offer(&mut other)?;
        let late = other.wait(32)?;
        let second = offer(&mut k)?;
        let z = k.wait(32)?;
        println!(
            "{title:8}   {:10.7}  {:11.7}  {:11.7}  {:11.7}   {:10.7}  {:10.7}",
            written.end.skin[B] / 8.,
            r.dry(),
            late.dry(),
            z.dry(),
            first.impulse + second.impulse,
            first.exported + second.exported
        );
    }
    println!("The waited copy skips the first push. Final work spans 32 units. Input and export are for the two-push copy.");
    Ok(())
}
fn level(q: usize) -> Result<()> {
    println!("At 64 remove motion. Set every temperature to 20/222. Use copies for darkness and for two pushes.");
    println!("History    j kept   span at +2    skin at +2    dry 1     dry 2");
    for (ends, title) in [([-1, -1], "aligned"), ([-1, 1], "opposed")] {
        let mut source = Kiln::new(q, ends, READER, Transport::default())?;
        source.wait(64)?;
        let cost = source.rest()?;
        for retain in [1., 0., -1.] {
            let mut k = source.clone();
            let paid = k.level(20., retain)?;
            if (cost.exported + paid.exported).abs() > 1e-9 {
                return Err("matching error");
            }
            let dark = k.clone().wait(2)?.end;
            k.push(DOSE, 1)?;
            let first = k.wait(64)?;
            k.push(DOSE, 1)?;
            let second = k.wait(32)?;
            println!(
                "{title:8}  {retain:>5}   {:11.8}   {:11.8}  {:8.6}  {:8.6}",
                dark.span,
                dark.skin[B] / 8.,
                first.dry(),
                second.dry()
            );
        }
    }
    Ok(())
}
const HELP:&str="kiln [ask [mesh [gap [dose|kick|impact]]] | level [mesh] | skein]\nDefaults are ask, mesh 2, gap 64, dose. Work grows roughly as mesh squared.";
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let integer = |i: usize, default: usize| {
        args.get(i)
            .map_or(Ok(default), |s| s.parse::<usize>().map_err(|_| HELP))
    };
    match args.first().map(String::as_str).unwrap_or("ask") {
        "ask" if args.len() <= 4 => {
            let gap = integer(2, 64)?;
            let mode = args.get(3).map(String::as_str).unwrap_or("dose");
            if gap == 0 || !matches!(mode, "dose" | "kick" | "impact") {
                return Err(HELP);
            }
            ask(integer(1, 2)?, gap, mode)
        }
        "level" if args.len() <= 2 => level(integer(1, 2)?),
        "skein" if args.len() == 1 => predecessor(),
        "-h" | "--help" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(HELP),
    }
}
