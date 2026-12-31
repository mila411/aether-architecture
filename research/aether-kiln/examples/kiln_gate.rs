#![forbid(unsafe_code)]
//! Keep the actual material in place from release. Use an independent
//! high-cap replica to locate the onset, including the rejected doses.
mod common;
use aether_kiln::{
    lab::{Run, STARTS},
    reader::{DOSE, HIGH, READER},
    Kiln, Loss, Press, Transport, B,
};
use common::{row, Check, Output, Table};

#[derive(Clone, Copy)]
struct Setting {
    material: Press,
    bath: Transport,
    mode: &'static str,
}
fn settings() -> [Setting; 10] {
    let test = Setting {
        material: READER,
        bath: Transport::default(),
        mode: "test",
    };
    [
        test,
        Setting {
            material: HIGH,
            mode: "high",
            ..test
        },
        Setting {
            bath: Transport {
                loss: Loss::Export,
                ..test.bath
            },
            mode: "export",
            ..test
        },
        Setting {
            bath: Transport {
                vent: 0.5,
                ..test.bath
            },
            mode: "vent",
            ..test
        },
        Setting {
            bath: Transport {
                stream: 0.,
                ..test.bath
            },
            mode: "still",
            ..test
        },
        Setting {
            bath: Transport {
                stream: 0.25,
                ..test.bath
            },
            mode: "slow",
            ..test
        },
        Setting {
            bath: Transport {
                stream: 0.75,
                ..test.bath
            },
            mode: "fast",
            ..test
        },
        Setting {
            bath: Transport {
                scatter: 0.125,
                ..test.bath
            },
            mode: "straight",
            ..test
        },
        Setting {
            bath: Transport {
                scatter: 4.,
                ..test.bath
            },
            mode: "turn",
            ..test
        },
        Setting {
            material: Press {
                faster: 0.25,
                ..READER
            },
            mode: "creep",
            ..test
        },
    ]
}

struct Pair {
    first: Kiln,
    late: Kiln,
    write: Run,
    wait: Run,
}
impl Pair {
    fn new(q: usize, ends: [i8; 2], s: Setting) -> Check<Self> {
        let mut first = Kiln::new(q, ends, s.material, s.bath)?;
        let write = first.wait(64)?;
        let mut late = first.clone();
        let wait = late.wait(64)?;
        Ok(Self {
            first,
            late,
            write,
            wait,
        })
    }

    fn try_dose(
        &self,
        table: &mut Table,
        s: Setting,
        [a, c]: [i8; 2],
        sign: i8,
        scale: f64,
    ) -> Check {
        let mut early = self.first.clone();
        let mut late = self.late.clone();
        let read = |w: &mut Kiln| -> Check<(f64, Run)> {
            let paid = w.push(DOSE * scale, sign)?.impulse;
            Ok((paid, w.wait(64)?))
        };
        let (u, x) = read(&mut early)?;
        let (v, y) = read(&mut late)?;
        let (w, z) = read(&mut early)?;
        let h = self.write;
        let t = self.wait;
        let err = [h, t, x, y, z]
            .into_iter()
            .map(|r| r.error)
            .fold(0., f64::max);
        let future = [x, y, z]
            .into_iter()
            .map(|r| r.end.future)
            .fold(0., f64::max);
        row!(table; s.mode,early.rate()/64,a,c,sign,scale,s.material.limit,h.peak,h.dry(),t.peak,t.dry(),
            h.end.radius,t.end.radius,x.end.radius,h.end.skin[B]/8.,t.end.skin[B]/8.,x.end.skin[B]/8.,
            h.end.span,t.end.span,x.end.span,h.end.rms,t.end.rms,x.end.rms,
            u,v,w,x.peak,y.peak,z.peak,x.dry(),y.dry(),z.dry(),
            x.first.unwrap_or(0),y.first.unwrap_or(0),z.first.unwrap_or(0),
            x.offset,y.offset,z.offset,x.end.total(),y.end.total(),z.end.total(),future,err);
        Ok(())
    }
}

fn main() -> Check {
    let out = Output::new()?;
    let mut table=out.table("gate.csv","mode,q,a,c,sign,scale,cap,write_peak,write_dry,wait_peak,wait_dry,r0,rl,r1,t0,tl,t1,span0,spanl,span1,rms0,rmsl,rms1,w1,wl,w2,peak1,peakl,peak2,dry1,dryl,dry2,n1,nl,n2,p1,pl,p2,e1,el,e2,future,error")?;
    for s in settings() {
        let main = matches!(s.mode, "high" | "test");
        for q in [2, 4, 8, 16] {
            if !main && q > 4 {
                continue;
            }
            for ends @ [a, c] in STARTS {
                if (out.sample && !(q == 2 && a < 0 && c != 0 && main))
                    || ((a == 0 || c == 0) && !(s.mode == "test" && q <= 4))
                    || ((!main || q == 16) && a != -1)
                {
                    continue;
                }
                let pair = Pair::new(q, ends, s)?;
                for sign in [1, -1] {
                    if sign < 0 && (!main || q > 4 || a == 0 || c == 0) {
                        continue;
                    }
                    pair.try_dose(&mut table, s, ends, sign, 1.)?;
                    if out.sample || !main || q > 4 || a != -1 || c == 0 || sign != 1 {
                        continue;
                    }
                    for scale in [
                        0.25, 0.5, 0.98, 0.99, 0.995, 0.998, 1.002, 1.005, 1.01, 1.02, 2.,
                    ] {
                        pair.try_dose(&mut table, s, ends, sign, scale)?;
                    }
                }
            }
        }
    }
    table.finish()
}
