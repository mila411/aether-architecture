#![forbid(unsafe_code)]
//! The laboratory watches a freshly propagated Harp field.
//! There is no wire from this process to the recipient.
use aether_harp::Sum;
use aether_reprise::{Apparatus, Event, Material, Port};
use aether_witness::bench::{nominal, History, Road};
use std::{
    env,
    io::{self, BufWriter, Write},
};

const HELP:&str="reprise run|trace live|once|late|bare [recall|hold|linear|stiff|open|absorber|heavy|light|soft|narrow|keep|flip|mixed] [mesh 8..384 by eights] [cut 1..48]";
fn run(out: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if !(2..=5).contains(&args.len()) {
        return Err(HELP.into());
    }
    let trace = match args[0].as_str() {
        "trace" => true,
        "run" => false,
        _ => return Err(HELP.into()),
    };
    let history = History::parse(&args[1])?;
    let n = args.get(3).map_or(Ok(64), |x| x.parse::<usize>())?;
    let cut = args.get(4).map_or(Ok(48), |x| x.parse::<usize>())?;
    if !(8..=384).contains(&n) || n % 8 != 0 || !(1..=48).contains(&cut) {
        return Err(HELP.into());
    }
    let mut setup = nominal(n);
    let mut m = Material::default();
    let mut port = Port::Coupled;
    match args.get(2).map_or("recall", String::as_str) {
        "recall" => (),
        "hold" => m.friction = 0.02,
        "linear" => m.cubic = 0.,
        "stiff" => m.cubic = 4000.,
        "open" => port = Port::Open,
        "absorber" => port = Port::Absorber,
        "heavy" => m.mass = 2.,
        "light" => m.mass = 0.5,
        "soft" => m.restitution = 0.5,
        "mixed" => m.friction = 0.0003,
        "keep" | "flip" => {
            m.mass = if args[2] == "keep" { 0.999 } else { 1.001 };
            m.friction = 0.000005;
        }
        "narrow" => setup.gap = Some((0.012, 0.002)),
        _ => return Err(HELP.into()),
    }
    let mut road = Road::new(setup, history)?;
    let mut rig = Apparatus::new(road.lab.world().lamp(), m, port)?;
    let energy = rig.energy();
    let (mut heat, mut received, mut worst) = (Sum::default(), Sum::default(), 0_f64);
    if trace {
        writeln!(
            out,
            "k,light,guide,R,T,x,v,x_R,v_R,x_T,v_T,y,u,strain,held,quiet,heat"
        )?
    }
    for k in 1..=n * cut {
        let beam = road.step()?;
        let e = beam.received.iter().copied().collect::<Sum>().get();
        received.add(e);
        rig.absorb(&beam, n)?;
        let mut events = Vec::new();
        let loss = rig.advance(1. / n as f64, false, |dt, event| events.push((dt, event)))?;
        heat.add(loss.total());
        let error = (rig.energy() + heat.get() - energy - received.get()).abs();
        if !error.is_finite() || error >= 1e-11 {
            return Err("lamp budget failed".into());
        }
        worst = worst.max(error);
        let y = rig.recipient();
        if trace {
            let [r, t, x, v, a, b, c, d] = rig.local();
            writeln!(out,"{k},{e:.16e},{},{r:.16e},{t:.16e},{x:.16e},{v:.16e},{a:.16e},{b:.16e},{c:.16e},{d:.16e},{:.16e},{:.16e},{:.16e},{},{},{:.16e}",rig.guide(),y.x,y.v,m.strain(y.x),rig.held() as u8,rig.quiet() as u8,heat.get())?;
        } else {
            for (dt, event) in events {
                let section = (k - 1) as f64 + n as f64 * dt;
                match event{
                    Event::Strike{speed,received}=>writeln!(out,"{section:12.6}  incident  v={speed:+.9e}  work to recipient {received:.9e}")?,
                    Event::Seat=>writeln!(out,"{section:12.6}  seated")?,
                    Event::Return{speed,delivered}=>writeln!(out,"{section:12.6}  return    u={speed:+.9e}  work to pointer   {delivered:.9e}")?,
                    Event::Miss{speed}=>writeln!(out,"{section:12.6}  pass      u={speed:+.9e}")?,
                }
            }
        }
    }
    if cut == 48 {
        road.lab.audit();
    }
    if !trace {
        let y = rig.recipient();
        writeln!(out,"At cut {cut}, first press {:?}, intervention {:?}, held {}, displacement {:+.10e}, strain {:.10e}, max error {:.3e}",road.first,road.change,rig.held(),y.x,m.strain(y.x),worst)?;
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = BufWriter::new(io::stdout().lock());
    run(&mut out)?;
    out.flush()?;
    Ok(())
}
