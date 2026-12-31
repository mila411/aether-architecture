#![forbid(unsafe_code)]
//! Replay the old press, then follow the unforced medium past the
//! lifetime of its mechanical marks. Require an independent receipt
//! for each skin, backing and road at every whole time unit.
mod common;
use aether_kiln::{
    lab::{Run, STARTS, WORK},
    Kiln, Loss, Response, Transport, A, B, C, RESPONSES,
};
use common::{row, Check, Output, Table};

type Key<'a> = (&'a str, usize, Response, i8, i8, i8);
fn record(
    out: &mut Table,
    book: &mut Table,
    (name, q, press, a, c, sign): Key<'_>,
    phase: &str,
    work: f64,
    r: Run,
) -> Check {
    let s = r.start;
    let t = r.end;
    let l = r.ledger;
    let [[aa, ab], [cc, cb]] = l.bath.to_skin;
    row!(out; name,q,format!("{press:?}"),a,c,sign,phase,work,s.motion,s.heat(),s.span,s.bias,s.rms,s.radius,s.skin[B]/8.,
        r.first.unwrap_or(0),r.dry(),r.peak,r.hand,r.offset,t.motion,t.heat(),t.span,t.bias,t.rms,
        t.radius,t.future,t.skin[B]/8.,l.generated(),l.defect.iter().sum::<f64>(),
        l.bath.returned.iter().sum::<f64>(),l.bath.vented.iter().sum::<f64>(),r.error);
    row!(book; name,q,format!("{press:?}"),a,c,sign,phase,s.skin[A],s.skin[B],s.skin[C],s.body[A],s.body[B],s.body[C],
        s.path[0],s.path[1],t.skin[A],t.skin[B],t.skin[C],t.body[A],t.body[B],t.body[C],
        t.path[0],t.path[1],l.skin[A],l.skin[B],l.skin[C],l.drag[A],l.drag[B],l.drag[C],
        l.path[0],l.path[1],l.conducted[A],l.conducted[B],l.conducted[C],aa,ab,cc,cb,
        l.bath.returned[A],l.bath.returned[B],l.bath.returned[C],
        l.bath.vented[A],l.bath.vented[B],l.bath.vented[C]);
    Ok(())
}

fn trials(out: &Output) -> Check {
    let mut reads=out.table("reads.csv","boundary,q,press,a,c,sign,phase,work,m0,h0,span0,bias0,rms0,radius0,t0,first,dry,peak,hand,offset,m1,h1,span1,bias1,rms1,radius1,future,t1,generated,defect,returned,vented,error")?;
    let mut books=out.table("books.csv","boundary,q,press,a,c,sign,phase,s0a,s0b,s0c,b0a,b0b,b0c,p0a,p0c,s1a,s1b,s1c,b1a,b1b,b1c,p1a,p1c,sa,sb,sc,da,db,dc,pa,pc,ga,gb,gc,aa,ab,cc,cb,ra,rb,rc,va,vb,vc")?;
    for (name, t) in [
        ("closed", Transport::default()),
        ("pinned", Transport::pinned()),
        (
            "export",
            Transport {
                loss: Loss::Export,
                ..Transport::default()
            },
        ),
        (
            "vent",
            Transport {
                vent: 0.5,
                ..Transport::default()
            },
        ),
    ] {
        for q in [2, 4, 8, 16] {
            for p in RESPONSES {
                for ends @ [a, c] in STARTS {
                    if (out.sample && !(q == 2 && a < 0 && c != 0 && name == "closed"))
                        || ((a == 0 || c == 0) && !(name == "closed" && q <= 4))
                        || (q >= 8 && (a != -1 || !matches!(name, "closed" | "pinned")))
                        || (q == 16 && name != "closed")
                    {
                        continue;
                    }
                    let mut write = Kiln::new(q, ends, p.press(), t)?;
                    let wrote = write.wait(64)?;
                    let mut untouched = write.clone();
                    let waited = untouched.wait(64)?;
                    for sign in [1, -1] {
                        if sign < 0 && !(name == "closed" && q <= 4 && a != 0 && c != 0) {
                            continue;
                        }
                        let key = (name, q, p, a, c, sign);
                        let mut small = |phase: &str, work: f64, r| {
                            record(&mut reads, &mut books, key, phase, work, r)
                        };
                        small("write", 0., wrote)?;
                        small("wait", 0., waited)?;
                        let mut probe = |phase: &str, w: &mut Kiln| -> Check {
                            let cost = w.push(WORK, sign)?;
                            small(phase, cost.impulse, w.wait(64)?)
                        };
                        let mut early = write.clone();
                        probe("first", &mut early)?;
                        probe("repeat", &mut early)?;
                        probe("late", &mut untouched.clone())?;
                    }
                }
            }
        }
    }
    reads.finish()?;
    books.finish()
}

fn ageing(out: &Output) -> Check {
    let mut table=out.table("age.csv","boundary,q,a,c,time,motion,heat,mean,span,bias,rms,skin_a,skin_b,skin_c,body_a,body_b,body_c,path_a,path_c,radius,future,generated,defect,returned,vented,error")?;
    for (name, t) in [
        ("closed", Transport::default()),
        (
            "export",
            Transport {
                loss: Loss::Export,
                ..Transport::default()
            },
        ),
        (
            "vent",
            Transport {
                vent: 0.5,
                ..Transport::default()
            },
        ),
        ("pinned", Transport::pinned()),
    ] {
        for q in [2, 4, 8] {
            for ends @ [a, c] in [[-1, -1], [-1, 1]] {
                if out.sample && (q != 2 || name != "closed") {
                    continue;
                }
                let mut k = Kiln::new(q, ends, Response::Strong.press(), t)?;
                let mut last = 0;
                let mut totals = [0.; 4];
                for time in [
                    1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 768,
                    1024, 1536, 2048, 3072, 4096,
                ] {
                    if (out.sample && time > 64)
                        || (q == 8 && time > 256)
                        || (q == 4 && time > 1024)
                        || (name == "pinned" && time > 512)
                    {
                        break;
                    }
                    let r = k.wait(time - last)?;
                    last = time;
                    let s = r.end;
                    let l = r.ledger;
                    totals[0] += l.generated();
                    totals[1] += l.defect.iter().sum::<f64>();
                    totals[2] += l.bath.returned.iter().sum::<f64>();
                    totals[3] += l.bath.vented.iter().sum::<f64>();
                    row!(table;name,q,a,c,time,s.motion,s.heat(),s.mean(),s.span,s.bias,s.rms,
                        s.skin[A]/8.,s.skin[B]/8.,s.skin[C]/8.,s.body[A]/64.,s.body[B]/64.,s.body[C]/64.,
                        s.path[0],s.path[1],s.radius,s.future,totals[0],totals[1],totals[2],totals[3],r.error);
                }
            }
        }
    }
    table.finish()
}

fn main() -> Check {
    let out = Output::new()?;
    trials(&out)?;
    ageing(&out)
}
