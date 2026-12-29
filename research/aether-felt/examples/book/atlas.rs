use super::{
    input::{Road, HIST},
    trial, write,
};
use aether_felt::{
    bench::Trial,
    setups::{prototype, route, ROUTES},
    source::{prepare, Strike},
};
use aether_harp::Reading;
use std::{fmt::Write, path::Path};

fn hit(r: &Road, past: usize) -> Strike {
    prepare(r.start, r.n, 4, |k| {
        Ok(Reading {
            received: vec![r.planes[k][past]],
            ..Reading::default()
        })
    })
    .unwrap()
}
pub fn make(dir: &Path, roads: &[Road], sample: bool) -> [f64; 4] {
    let mut atlas=String::from("case,n,past,impact,stop,strike,speed,path,q,near,far,stop_A,zero_A,rest_AB,blank_AB,fixed,start_A,start_B,start_C,end_A,end_B,end_C,peak_B,min_B,field,numerical,error\n");
    let mut alt=String::from("case,n,past,device,case_in,q,first_B,first_C,blank_B,blank_C,peak_B,min_B,peak_C,min_C,B,pad,C,fixed,field,error\n");
    let mut base = None;
    for s in roads {
        let mut source = [0.; 4];
        let key = s.key();
        for (i, h) in HIST.into_iter().enumerate() {
            let a = hit(s, i);
            source[i] = a.speed;
            for path in ROUTES {
                let mut d = prototype();
                d.primary = route(path).unwrap();
                for &q in if s.base() && !sample {
                    &[2, 4, 8, 16, 32][..]
                } else {
                    &[4][..]
                } {
                    let t = Trial::new(d, q, a.speed);
                    let r = t.run().unwrap();
                    let [x, y, z] = r.end;
                    let [u, b, c] = r.marks;
                    writeln!(atlas,"{key},{h},{},{},{},{:e},{path},{q},{},{},{},{},{},{},{},{},{},{},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",s.hit[i],s.side[i],a.tick,a.speed,r.near,r.far,r.first_stop,r.former_reset,r.common_rest,r.common_blank,r.fixed,u.start,b.start,c.start,x.x[0],y.x[0],z.x[0],b.high,b.low,r.field,r.numerical,r.residual).unwrap();
                }
            }
            for (d, name) in [
                ("hold", "main"),
                ("hold", "both"),
                ("echo", "main"),
                ("shed", "main"),
                ("pair", "main"),
                ("pair", "both"),
            ] {
                let r = trial(d, name, 4, a.speed).run().unwrap();
                let [_, b, c] = r.marks;
                writeln!(alt,"{key},{h},{d},{name},4,{},{},{},{},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{},{:e},{:e}",b.start,c.start,b.leave,c.leave,b.high,b.low,c.high,c.low,r.end[1].x[0],r.end[1].x[1],r.end[2].x[0],r.fixed,r.field,r.residual).unwrap();
            }
        }
        if s.base() {
            assert!(base.replace(source).is_none())
        }
    }
    write(dir, "roads", atlas);
    write(dir, "range", alt);
    base.unwrap()
}
