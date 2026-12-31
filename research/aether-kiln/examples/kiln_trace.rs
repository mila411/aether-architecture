#![forbid(unsafe_code)]
//! Time and space resolved measurements. The laboratory follows copies.
//! No clock or comparison with a twin is ever given to a section.
mod common;
use aether_kiln::{
    lab::{directions, pads},
    reader::{DOSE, READER},
    Kiln, Transport, A, B, C,
};
use common::{row, Check, Output, Table};

fn packet(out: &Output) -> Check {
    let mut t = out.table(
        "packet.csv",
        "q,stream,scatter,n,time,mean,variance,energy,motion,rms,bias,minimum,error",
    )?;
    for q in [2, 4, 8, 16, 32] {
        for stream in [0.25, 0.5, 0.75] {
            for scatter in [0., 1., 4., 16.] {
                if out.sample && q > 2 {
                    continue;
                }
                let mut w = Kiln::new(
                    q,
                    [0, 0],
                    READER,
                    Transport {
                        stream,
                        scatter,
                        ..Transport::default()
                    },
                )?;
                let mut f = directions(&w);
                let mid = f[0].len() / 2;
                let dx = 2. * w.h();
                f[0][mid] = [1. / dx; 2];
                w.prepare_heat(pads(w.chamber()), f)?;
                let mut previous = 0;
                for n in [q * 8, q * 16, q * 32, q * 47] {
                    let r = w.advance(n - previous, |_, _, _| {})?;
                    previous = n;
                    let mut mean = 0.;
                    let mut variance = 0.;
                    let mut minimum = f64::INFINITY;
                    for (i, (x, j)) in w.chamber().sections()[0]
                        .iter()
                        .zip(w.currents()[0])
                        .enumerate()
                    {
                        let pos = dx * (i as f64 - mid as f64);
                        mean += pos * dx * x.heat;
                        variance += pos * pos * dx * x.heat;
                        minimum = minimum.min(x.heat - j.abs());
                    }
                    let s = r.end;
                    row!(t;q,stream,scatter,n,n as f64*w.h(),mean,variance,s.heat(),s.motion,s.rms,s.bias,minimum,r.error);
                }
            }
        }
    }
    t.finish()
}

fn flux(t: &mut Table, k: &Kiln, [a, c]: [i8; 2], sample: bool) -> Check {
    let q = k.rate() / 64;
    for retain in [0, 1, -1] {
        let mut w = k.clone();
        w.rest()?;
        w.level(20., f64::from(retain))?;
        let [left, right] = w.currents().map(|v| *v.last().unwrap());
        let mut old = 0;
        for n in [
            0,
            1,
            2,
            8 * q,
            16 * q,
            32 * q,
            64 * q,
            96 * q,
            128 * q,
            192 * q,
            256 * q,
            384 * q,
            512 * q,
            768 * q,
            1024 * q,
            2048 * q,
            4096 * q,
            8192 * q,
            16384 * q,
        ] {
            if (sample && n > 512 * q) || (q >= 8 && n > 2048 * q) {
                break;
            }
            let r = w.advance(n - old, |_, _, _| {})?;
            old = n;
            let s = r.end;
            assert!(s.rms <= r.start.rms + 1e-14);
            row!(t;q,a,c,retain,n,n as f64*w.h(),left,right,s.motion,s.heat(),s.skin[A]/8.,
                s.skin[B]/8.,s.skin[C]/8.,s.span,s.bias,s.rms,r.error);
        }
    }
    Ok(())
}

fn delays(t: &mut Table, k: &Kiln, [a, c]: [i8; 2], sample: bool) -> Check {
    let q = k.rate() / 64;
    for primer in [false, true] {
        let mut w = k.clone();
        if primer {
            w.push(DOSE, 1)?;
        }
        let mut last = 0;
        for delay in [
            4, 8, 16, 24, 32, 40, 48, 56, 60, 64, 68, 72, 80, 96, 112, 128, 160, 192, 224, 256,
            384, 512, 768, 1024, 1536, 2048, 3072, 4096,
        ] {
            if (q == 4 && delay > 512) || (q == 8 && delay > 128) {
                break;
            }
            if (sample || q == 8) && ![32, 48, 64, 80, 96, 128].contains(&delay) {
                continue;
            }
            let s = w.wait(delay - last)?.end;
            last = delay;
            let mut copy = w.clone();
            let work = copy.push(DOSE, 1)?.impulse;
            let r = copy.wait(32)?;
            row!(t;q,a,c,primer,delay,s.motion,s.heat(),s.radius,s.span,s.bias,s.rms,s.skin[B]/8.,s.body[B]/64.,
                work,r.peak,r.dry(),r.first.unwrap_or(0),r.end.future,r.end.total(),r.error);
        }
    }
    Ok(())
}

fn main() -> Check {
    let out = Output::new()?;
    let mut f = out.table(
        "flux.csv",
        "q,a,c,retain,n,time,left,right,motion,heat,ta,tb,tc,span,bias,rms,error",
    )?;
    let mut d=out.table("delay.csv","q,a,c,primer,delay,motion,heat,radius,span,bias,rms,skin,body,work,peak,dry,first,future,total,error")?;
    for q in [2, 4, 8] {
        if out.sample && q > 2 {
            break;
        }
        for ends in [[-1, -1], [-1, 1]] {
            let mut k = Kiln::new(q, ends, READER, Transport::default())?;
            k.wait(64)?;
            flux(&mut f, &k, ends, out.sample)?;
            delays(&mut d, &k, ends, out.sample)?;
        }
    }
    f.finish()?;
    d.finish()?;
    packet(&out)
}
