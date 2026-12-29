#![forbid(unsafe_code)]
//! Fresh optical road, one mechanical apparatus. Only the laboratory
//! can read times and events. The observer has no access to this text.
use aether_harp::Sum;
use aether_tether::{setups::setup, Tether};
use aether_witness::{
    bench::{nominal, History, Road},
    Motion,
};
use std::{
    env,
    io::{self, BufWriter, Write},
};
const HELP:&str="tether run|trace live|once|late|bare [echo|uniform|reverse|sink|fixed|free|ring|slow|short|short-sink|phantom|drag|duet|short-pin|pure|cross|phase] [mesh 8..384 by eights] [substeps 2|4|8|16]";
fn run(out: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if !(2..=5).contains(&args.len()) {
        return Err(HELP.into());
    }
    let trace = match &args[0][..] {
        "trace" => true,
        "run" => false,
        _ => return Err(HELP.into()),
    };
    let past = History::parse(&args[1])?;
    let d = setup(args.get(2).map_or("echo", String::as_str))?;
    let n = args.get(3).map_or(Ok(64), |s| s.parse::<usize>())?;
    let sub = args.get(4).map_or(Ok(4), |s| s.parse::<usize>())?;
    if !(8..=384).contains(&n) || n % 8 != 0 || ![2, 4, 8, 16].contains(&sub) {
        return Err(HELP.into());
    }
    let mut road = Road::new(nominal(n), past)?;
    let mut t = Tether::new(road.lab.world().lamp(), d, n * sub, false)?;
    let initial = t.energy();
    let (mut put, mut heat) = (Sum::default(), Sum::default());
    let mut seen = [false; 10];
    let mut moved = false;
    let mut max = 0_f64;
    if trace {
        writeln!(out,"section,light,guide,x,v,R,T,x_R,v_R,x_T,v_T,striker,near,far,y,u,receiver,line,work,heat,error")?
    }
    for k in 1..=48 * n {
        let beam = road.step()?;
        let energy = beam.received.iter().copied().collect::<Sum>().get();
        put.add(energy);
        t.absorb(&beam, n)?;
        for j in 1..=sub {
            let s = t.step()?;
            heat.add(s.heat());
            let at = (k - 1) as f64 + j as f64 / sub as f64;
            let x = t.pointer().x;
            let y = t.recipient();
            let b = t.recipient_energy();
            moved |= b > 0.;
            if trace {
                if j == sub {
                    let [r, v, a, c, l, e, f, g] = t.local();
                    let path = t.line_totals()[0];
                    let error = t.energy() + heat.get() - initial - put.get();
                    writeln!(out,"{k},{energy:.16e},{},{a:.16e},{c:.16e},{r:.16e},{v:.16e},{l:.16e},{e:.16e},{f:.16e},{g:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{b:.16e},{path:.16e},{:.16e},{:.16e},{error:.16e}",t.guide(),t.striker(),s.near,s.far,y.x,y.v,s.pointer_work,heat.get())?;
                }
            } else {
                let events = [
                    (s.strike.is_some(), "strike"),
                    (seen[0] && t.striker() == 0., "braked"),
                    (s.line.toward_join[0] != 0., "join"),
                    (s.far != 0., "far input"),
                    (s.remote.seat > 0., "far rest"),
                    (seen[0] && t.quiet(), "local rest"),
                    (
                        moved && seen[4] && t.quiet() && y == Motion::default(),
                        "joint rest",
                    ),
                    (s.near != 0., "near input"),
                    (t.reading() && x.abs() >= 1e-5, "first clear"),
                    (t.reading() && x >= 1e-5, "first positive"),
                ];
                for (i, (yes, label)) in events.into_iter().enumerate() {
                    if yes && !seen[i] {
                        let speed = s.strike.map_or(0., |p| p.0);
                        writeln!(out,"{at:10.4} {label:14} x={x:+.7e} path={:.7e} recipient={b:.7e} incident={speed:+.7e}",t.line_totals()[0])?;
                        seen[i] = true
                    }
                }
            }
            max = max.max(s.local_error.abs())
        }
    }
    road.lab.audit();
    let error = t.energy() + heat.get() - initial - put.get();
    if !(max < 1e-12 && error.abs() < 1e-11) {
        return Err("unbalanced run".into());
    }
    if !trace {
        writeln!(out,"First compression {:?}, changed {:?}, max step error {max:.3e}, final error {error:.3e}",road.first,road.change)?;
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    run(&mut BufWriter::new(io::stdout().lock()))
}
