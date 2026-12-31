#![forbid(unsafe_code)]
//! Microscopic and averaged views of the same four branches.
mod common;
use aether_kiln::{
    reader::{DOSE, READER},
    Kiln, Transport, A, B, C,
};
use common::{row, Check, Output, Table};
// Each road has 24 groups of equal capacity. Bin zero is always outermost.
fn profile(t: &mut Table, k: &Kiln, [a, c]: [i8; 2], branch: &str, n: usize) -> Check {
    for (i, line) in k.chamber().sections().into_iter().enumerate() {
        let width = line.len() / 24;
        let current = k.currents()[i].chunks_exact(width);
        for (bin, (v, j)) in line.chunks_exact(width).zip(current).enumerate() {
            let temp = v.iter().map(|x| x.heat).sum::<f64>() / width as f64;
            let flux = j.iter().sum::<f64>() / width as f64;
            row!(t;a,c,branch,n,i,bin,temp,flux);
        }
    }
    Ok(())
}
fn main() -> Check {
    let out = Output::new()?;
    let mut cuts = out.table("profiles.csv", "a,c,branch,n,arm,bin,temperature,bias")?;
    let mut t=out.table("trace.csv","a,c,branch,n,skin_a,skin_b,skin_c,body_a,body_b,body_c,span,bias,rms,motion,heat,y,v,e,force,limit,slide,dry,loss,heat_a,heat_c")?;
    for ends @ [a, c] in [[-1, -1], [-1, 1]] {
        let mut source = Kiln::new(2, ends, READER, Transport::default())?;
        source.wait(64)?;
        for branch in ["wait", "read", "flat", "current"] {
            if out.sample && (c > 0 || branch != "read") {
                continue;
            }
            let mut w = source.clone();
            if matches!(branch, "flat" | "current") {
                w.rest()?;
                w.level(20., if branch == "flat" { 0. } else { 1. })?;
            }
            let mut dry = 0.;
            let mut loss = 0.;
            let mut net = [0.; 2];
            let (mut force, mut limit, mut slide) = (0., 0., 0.);
            for n in 0..=128 * w.rate() {
                if n > 0 {
                    let r = w.step()?;
                    let p = r.motion.ports.paid[B];
                    (force, limit, slide) = (p.force, p.limit, p.slide);
                    dry += p.dry_heat;
                    loss += r.motion.loss();
                    for (d, arm) in net.iter_mut().zip(r.heat.to_skin) {
                        *d += arm[1];
                    }
                }
                if n == 64 * w.rate() || (n == 0 && branch != "wait") {
                    w.push(DOSE, 1)?;
                }
                if n == 0 {
                    let m = w.chamber().materials()[B];
                    let x = w.chamber().heads()[B];
                    force = m.shear * x.e;
                    limit = m.law(x).1;
                }
                let local = n % (64 * w.rate());
                let map = matches!(
                    local,
                    0 | 64
                        | 128
                        | 192
                        | 256
                        | 384
                        | 512
                        | 768
                        | 1024
                        | 1536
                        | 2048
                        | 3072
                        | 4096
                        | 6144
                );
                if map {
                    profile(&mut cuts, &w, ends, branch, n)?;
                }
                if !map
                    && local % 128 != 0
                    && !(local <= 320 && (branch == "read" || local % 8 == 0))
                {
                    continue;
                }
                let s = w.snapshot();
                let x = w.chamber().heads()[B];
                row!(t;a,c,branch,n,s.skin[A]/8.,s.skin[B]/8.,s.skin[C]/8.,s.body[A]/64.,s.body[B]/64.,s.body[C]/64.,
                    s.span,s.bias,s.rms,s.motion,s.heat(),x.y,x.v,x.e,force,limit,slide,dry,loss,net[0],net[1]);
            }
        }
    }
    cuts.finish()?;
    t.finish()
}
