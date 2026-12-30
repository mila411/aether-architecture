#![forbid(unsafe_code)]
//! Take a single reading at 32. Bound future marks independently
//! before looking at the subsequent trajectory.
mod common;
use aether_skein::{
    band,
    hold::{release, Reserve},
    A, B, C,
};
use common::{Error, Output};
use std::io::Write;
fn at(n: Option<usize>) -> i64 {
    n.map_or(-1, |x| x as i64)
}
fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut f=o.file("hold.csv","id,q,arms,soft,denom,time,start,e32,i32,rate,reach,y32,p32,grant,centre,ends,floor,next_centre,next_ends,broken,quiet,alone,hand,offset,hand_exit,offset_exit,bound,y,p,mech,charge,hot,ratio,error")?;
    let mut id = 0;
    for q in [2, 4, 8] {
        for (both, hot) in [(false, false), (false, true), (true, false), (true, true)] {
            for d in [0, 16, 64, 256, 1024, 4096, 1 << 24] {
                if (d == 0 && (hot || both))
                    || (d == 4096 && (q > 2 || hot || both))
                    || (d == 1024 && (q > 4 || (q == 4 && (hot || both))))
                {
                    continue;
                }
                id += 1;
                if o.sample && !(q == 2 && !both && d != 1024 && d != 4096 && d != 256) {
                    continue;
                }
                let rate = 64 * q;
                let (mut w, mut s) = release(q, d, hot, both)?;
                let pre = w.heads()[B];
                let r = Reserve::new(&w)?;
                let grant = r.guaranteed(u32::MAX - 1);
                let limit = grant.unwrap_or(0);
                let a = r.through(limit);
                let next = r.through(limit + 1);
                let time = if d > 4096 || d == 0 {
                    128
                } else {
                    128.max(5 * d as usize)
                };
                let missing = |x: [aether_skein::Head; 3]| {
                    band(x[B].y) != 1
                        || band(x[B].offset()) != 1
                        || [A, C]
                            .iter()
                            .any(|&i| band(x[i].y) != 0 || band(x[i].offset()) != 0)
                };
                let mut broken = missing(w.heads()).then_some(32 * rate);
                let mut ratio: f64 = 0.;
                for n in 32 * rate + 1..=time * rate {
                    let u = w.advance()?;
                    s.observe(n, &w, &u);
                    let x = w.heads();
                    if missing(x) {
                        broken.get_or_insert(n);
                    }
                    if let Some(t) = grant {
                        if (n - 32 * rate) as u64 <= u64::from(t) * rate as u64 {
                            assert!(broken.is_none());
                            assert!(x[B].y >= a.centre && x[B].offset() >= a.centre);
                            for i in [A, C] {
                                assert!(x[i].y.abs() <= a.ends && x[i].offset().abs() <= a.ends)
                            }
                        }
                    }
                    if n % rate == 0 {
                        s.checkpoint(n, &w)?;
                        let now = w.total();
                        let elapsed = (n / rate - 32) as f64;
                        if r.rate > 0. {
                            let lhs = (now.charge - r.origin).powi(2);
                            let rhs = r.rate * elapsed * (r.energy - now.mechanical + 1e-9);
                            assert!(rhs > 0. && lhs <= rhs);
                            ratio = ratio.max(lhs / rhs);
                        }
                    }
                }
                let t = w.total();
                let x = w.heads()[B];
                write!(f,"{id},{q},{},{},{d},{time},{},{:.13},{:.13},{:.15},{:.9},{:.13},{:.13},{},{:.13},{:.13},{:.13},{:.13},{:.13}",1+u8::from(both),15*u8::from(hot),32*rate,r.energy,r.origin,r.rate,r.reach,pre.y,pre.offset(),grant.map_or(-1,i64::from),a.centre,a.ends,a.floor,next.centre,next.ends)?;
                writeln!(f,",{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{ratio:.12},{:.5e}",at(broken),at(s.quiet),at(s.alone),at(s.hand[B].first),at(s.offset[B].first),at(s.hand[B].last_exit),at(s.offset[B].last_exit),at(s.first_bound),x.y,x.offset(),t.mechanical,t.charge,t.path_heat.iter().sum::<f64>(),s.max_error)?;
            }
        }
    }
    f.flush()?;
    Ok(())
}
