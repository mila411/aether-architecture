#![forbid(unsafe_code)]
mod common;
use aether_temper::{
    bench::{optical, poised, run, Log},
    controls::{origins, retain_b},
    B,
};
use common::{at, Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let mut csv=out.file("warmth.csv","id,q,load,flight,prior,cut,mode,y0,v0,e0,skin0,body0,export_m,export_h,b_first,b_loss,b_p_first,b_p_loss,first,sign,opposite,last,first_p,sign_p,min,max,abs_p,work,initial_m,initial_h,invariant,d_mech,d_heat,d_line,d_strain")?;
    let mut id = 0;
    for (load, flight) in [(4.5, 8), (5., 16), (5., 32), (5., 64), (8., 3)] {
        for q in aether_lamella::MESHES {
            for prior in [1, -1, 0] {
                if out.sample && q != 2 {
                    id += 4;
                    continue;
                }
                let mut s = poised(kick * f64::from(prior), -load);
                s.lengths = [flight * 64; 2];
                let n = flight * 64 * q;
                let (cut, prefix) = run(s, q, n)?;
                let old = prefix.sites[B];
                let mut inputs = Vec::with_capacity(n);
                for (mode, motion, heat) in [
                    ("both", true, true),
                    ("heat", false, true),
                    ("motion", true, false),
                    ("empty", false, false),
                ] {
                    id += 1;
                    let (mut w, [em, eh]) = retain_b(&cut, motion, heat);
                    let x = w.heads()[B];
                    let mut l = Log::new(&w);
                    let start = l.initial;
                    let (mut min, mut max) = (x.y, x.y);
                    for t in 0..n {
                        let st = w.advance()?;
                        let u = [st.incoming[1], st.incoming[2]];
                        if mode == "both" {
                            inputs.push(u)
                        } else {
                            assert_eq!(inputs[t], u)
                        }
                        l.observe(&w, &st);
                        min = min.min(w.heads()[B].y);
                        max = max.max(w.heads()[B].y);
                    }
                    l.check(&w)?;
                    let [d, h, k, i] = l.residual(&w);
                    let b = l.sites[B];
                    let m = b.hand;
                    let p = b.offset;
                    let date = |a: Option<usize>| at(a.map(|t| n + t));
                    write!(
                        csv,
                        "{id},{q},{load},{flight},{prior},{n},{mode},{},{},{},{},{},{em},{eh},",
                        x.y, x.v, x.e, x.skin, x.body
                    )?;
                    write!(
                        csv,
                        "{},{},{},{},{},{},{},{},{},{},",
                        at(old.hand.first),
                        at(old.hand.lost),
                        at(old.offset.first),
                        at(old.offset.lost),
                        date(m.first),
                        m.sign,
                        date(m.opposite),
                        m.now,
                        date(p.first),
                        p.sign
                    )?;
                    writeln!(
                        csv,
                        "{min},{max},{},{},{},{},{},{d:e},{h:e},{k:e},{i:e}",
                        p.peak, b.work, start.mechanical, start.heat, start.invariant
                    )?;
                }
            }
        }
    }
    csv.flush()?;
    let mut file=out.file("origins.csv","id,q,feedback,flight,site,prep_m,prep_h,prep_loss,initial_m,initial_h,peak_y_diff,peak_v_diff,peak_e_diff,peak_skin_diff,late_y_diff,late_v_diff,b_loss,b_back,work,peak_load,d_mech,d_heat,d_line,d_strain")?;
    let mut traces=out.file("paths.csv","id,q,feedback,tick,y_local,y_remote,v_local,v_remote,e_local,e_remote,skin_local,skin_remote,drive_local,drive_remote,work_local,work_remote")?;
    let mut id = 0;
    let mut row = 0;
    for q in aether_lamella::MESHES {
        for hot in [0, 1] {
            let n = 128 * q;
            if out.sample && q > 4 {
                id += 2;
                continue;
            }
            let [(mut local, p0), (mut remote, p1)] = origins(q, hot == 1)?;
            let mut a = Log::new(&local);
            let mut b = Log::new(&remote);
            let mut err = [0.0_f64; 6];
            let mut stop = [0.0_f64; 2];
            for t in 1..=3 * n {
                let l = local.advance()?;
                let r = remote.advance()?;
                a.observe(&local, &l);
                b.observe(&remote, &r);
                let x = local.heads()[B];
                let y = remote.heads()[B];
                let diff = [x.y - y.y, x.v - y.v, x.e - y.e, x.skin - y.skin];
                if t <= 2 * n {
                    for (e, d) in err[..4].iter_mut().zip(diff) {
                        *e = e.max(d.abs());
                    }
                    stop = [a.sites[B].work, b.sites[B].work]
                } else {
                    for (e, d) in err[4..].iter_mut().zip(diff) {
                        *e = e.max(d.abs())
                    }
                }
                if q == 4 && (t == 1 || t % 4 == 0) {
                    row += 1;
                    writeln!(
                        traces,
                        "{row},{q},{hot},{t},{},{},{},{},{},{},{},{},{},{},{},{}",
                        x.y,
                        y.y,
                        x.v,
                        y.v,
                        x.e,
                        y.e,
                        x.skin,
                        y.skin,
                        4. * (l.incoming[1] - l.incoming[2]),
                        4. * (r.incoming[1] - r.incoming[2]),
                        a.sites[B].work,
                        b.sites[B].work
                    )?;
                }
            }
            let [dy, dv, de, dt, ly, lv] = err;
            for (site, w, l, prep, work) in [
                ("local", &local, &a, p0, stop[0]),
                ("remote", &remote, &b, p1, stop[1]),
            ] {
                id += 1;
                l.check(w)?;
                let [d, h, k, i] = l.residual(w);
                let b = l.sites[B];
                let loss: f64 = prep.sites.iter().map(|c| c.loss).sum();
                let heat: f64 = prep.sites.iter().map(|c| c.last.heat()).sum();
                writeln!(file,"{id},{q},{hot},{n},{site},{},{heat},{loss},{},{},{dy},{dv},{de},{dt},{ly},{lv},{},{},{work},{},{d:e},{h:e},{k:e},{i:e}",prep.initial.mechanical,l.initial.mechanical,l.initial.heat,at(b.hand.lost),at(b.hand.back),b.peak_load)?;
            }
        }
    }
    file.flush()?;
    traces.flush()?;
    Ok(())
}
