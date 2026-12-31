#![forbid(unsafe_code)]
//! A check on the free measurement used by matched kinetic dosing.
//! Alternative inputs carry a prescribed impulse or incoming velocity.
mod common;
use aether_kiln::{
    lab::{directions, pads, PAIRS},
    reader::{DOSE, READER},
    Cost, Kiln, Transport, A, B, C,
};
use common::{row, Check, Output};

fn ask(k: &mut Kiln, source: &str) -> Check<Cost> {
    let u = (DOSE / 4.).sqrt();
    let receipt = match source {
        "dose" => k.push(DOSE, 1)?,
        "kick" => k.kick(u)?,
        "impact" => k.impact(u)?,
        _ => unreachable!(),
    };
    Ok(receipt)
}
fn main() -> Check {
    let out = Output::new()?;
    let mut table=out.table("input.csv","q,a,c,source,primer,gap,v1,in1,out1,first1,dry1,radius,skin,v2,in2,out2,speed,first2,dry2,peak2,hand,offset,final_total,future,error")?;
    for q in [2, 4, 8] {
        for ends @ [a, c] in PAIRS {
            if (out.sample && q > 2) || (a > 0 && (out.sample || q == 8)) {
                continue;
            }
            let mut source = Kiln::new(q, ends, READER, Transport::default())?;
            source.wait(64)?;
            for name in ["dose", "kick", "impact"] {
                for primer in [false, true] {
                    let mut primed = source.clone();
                    let v1 = primed.chamber().heads()[B].v;
                    let (cost, returned) = if primer {
                        let first = ask(&mut primed, name)?;
                        (first.impulse, first.exported)
                    } else {
                        (0., 0.)
                    };
                    for gap in [8, 64] {
                        let mut w = primed.clone();
                        let r = w.wait(gap)?;
                        let v2 = w.chamber().heads()[B].v;
                        let last = ask(&mut w, name)?;
                        let v = w.chamber().heads()[B].v;
                        let z = w.wait(32)?;
                        let err = (z.end.total() - 20. - cost + returned - last.impulse
                            + last.exported)
                            .abs();
                        assert!(err < 1e-9);
                        row!(table;q,a,c,name,primer,gap,v1,cost,returned,r.first.unwrap_or(0),r.dry(),r.end.radius,
                            r.end.skin[B]/8.,v2,last.impulse,last.exported,v,z.first.unwrap_or(0),z.dry(),z.peak,z.hand,
                            z.offset,z.end.total(),z.end.future,err.max(r.error).max(z.error));
                    }
                }
            }
        }
    }
    table.finish()?;
    exchange(&out)
}
// A skin transfer changes the total heat unless something else pays.
// Cross that operation with the distant compensation independently.
fn exchange(out: &Output) -> Check {
    let mut table=out.table("swap.csv","q,a,c,control,skin_change,far_change,local_change,total,temperature,first,dry,peak,future,visible,error")?;
    for q in [2, 4, 8] {
        for group in PAIRS.chunks_exact(2) {
            if (out.sample && q > 2) || (group[0][0] > 0 && (out.sample || q == 8)) {
                continue;
            }
            let write = |ends| -> Check<Kiln> {
                let mut w = Kiln::new(q, ends, READER, Transport::default())?;
                w.wait(64)?;
                w.push(DOSE, 1)?;
                w.wait(64)?;
                Ok(w)
            };
            let histories = [write(group[0])?, write(group[1])?];
            for (i, &[a, c]) in group.iter().enumerate() {
                let mut base = histories[i].clone();
                base.rest()?;
                // Same matched thermal preparation as kiln_memory.
                let v = base.snapshot();
                let uniform = (20. + DOSE - v.heat()) / v.capacity;
                let mut h = pads(base.chamber());
                for head in &mut h {
                    head[0] += 8. * uniform;
                    head[1] += 64. * uniform;
                }
                let mut f = directions(&base);
                for value in f.iter_mut().flatten().flatten() {
                    *value += uniform;
                }
                base.prepare_heat(h, f)?;
                let donor = histories[1 - i].chamber().heads()[B].skin;
                let delta = donor - h[B][0];
                let mut baseline = Vec::new();
                let mut exchanged = Vec::new();
                for mode in ["none", "skin", "ends", "both", "local"] {
                    let mut w = base.clone();
                    let mut cells = h;
                    if matches!(mode, "skin" | "both" | "local") {
                        cells[B][0] = donor;
                    }
                    let far = if matches!(mode, "ends" | "both") {
                        -delta
                    } else {
                        0.
                    };
                    let local = if mode == "local" { -delta } else { 0. };
                    cells[A][1] += far / 2.;
                    cells[C][1] += far / 2.;
                    cells[B][1] += local;
                    if mode != "none" {
                        w.prepare_heat(cells, directions(&base))?;
                    }
                    let before = w.snapshot();
                    let cost = w.push(DOSE, 1)?;
                    let rate = w.rate();
                    let mut visible = 0;
                    let r = w.advance(32 * rate, |n, k, _| {
                        let x = k.chamber().heads()[B];
                        if mode == "none" {
                            baseline.push(x);
                        }
                        if mode == "skin" {
                            exchanged.push(x);
                        }
                        let reference = if matches!(mode, "both" | "local") {
                            &exchanged
                        } else {
                            &baseline
                        };
                        if visible == 0 && x != reference[n - 1] {
                            visible = n;
                        }
                    })?;
                    let err = (r.end.total()
                        - 20.
                        - DOSE
                        - cost.impulse
                        - (cells[B][0] - h[B][0])
                        - far
                        - local)
                        .abs();
                    assert!(err < 1e-9);
                    row!(table;q,a,c,mode,cells[B][0]-h[B][0],far,local,before.heat(),cells[B][0]/8.,
                        r.first.unwrap_or(0),r.dry(),r.peak,r.end.future,visible,err.max(r.error));
                }
            }
        }
    }
    table.finish()
}
