#![forbid(unsafe_code)]
//! A single motion reaches B, crosses to A and can reach B again
//! before the first return to C can make another pass.
mod common;
use aether_temper::{
    bench::{optical, Log},
    cases::get,
    pulse::compare,
    Chamber, Setup, A, B, C,
};
use common::{at, Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let test = get("unwind", kick)?;
    let mut grid=out.file("neighbours.csv","id,q,z,ma,mc,ka,fork,a_p,a_e,a_loss,a_slide,a_peak,held_p,b_loss,b_p_loss,change,b_back,b_p_back,b_opposite,h_back,h_p_back,h_opposite,b_peak,h_peak,work,verdict,strict,b_sign,p_sign,p_opposite,h_p_entries,h_slide,declining,before_loss,late_input,late_y,late_p,clean")?;
    let mut id = 0;
    for z in [2., 3., 4., 5.] {
        for ma in [0.5, 1., 1.5] {
            for mc in [3., 3.5, 4., 4.25, 4.5, 5.] {
                for ka in [1., 1.5, 2., 2.5, 3.] {
                    for age in [160, 192, 208, 224, 240, 256] {
                        id += 1;
                        if out.sample && id % 97 != 1 {
                            continue;
                        }
                        let q = 4;
                        let mut s = test.setup;
                        s.z = z;
                        s.materials[C].mass = mc;
                        s.materials[A].spring = ka;
                        s.materials[A].mass = ma;
                        let fork = q * (16 * 64 + age);
                        let t = compare(s, q, fork, 28 * 64 * q)?;
                        let a = t.live.sites[A];
                        let b = t.live.sites[B];
                        let x = t.at_cut[A];
                        let h = t.held.sites[B];
                        let ax = t.held.sites[A];
                        let strict = t.verdict() == 1
                            && x.offset() > 1.
                            && x.e < 0.
                            && a.peak_load < 1.
                            && a.first_slide.is_none()
                            && ax.last.offset() > 1.
                            && ax.offset.lost.is_none()
                            && a.offset
                                .lost
                                .is_some_and(|u| u > fork && Some(u) < t.first_change)
                            && b.hand.lost.is_some_and(|u| u < fork)
                            && b.offset.lost.is_some_and(|u| u < fork)
                            && b.offset.back > t.first_change
                            && t.first_change.is_some()
                            && h.offset.back.is_none()
                            && t.crossing_work[0] > 0.;
                        // Additional, deliberately stronger audit. Run the second
                        // intervention only on qualifying candidates, after
                        // the contact has already gone blank.
                        let mut declining = false;
                        let mut before_loss = false;
                        let mut late_dates = [-1; 3];
                        if strict {
                            let loss = a.offset.lost.unwrap();
                            before_loss = [b.hand.back, b.offset.back].into_iter().all(|step| {
                                step.is_some_and(|u| {
                                    u > t.fork + t.live.flight[0] && u < loss + t.live.flight[0]
                                })
                            });
                            let mut w = Chamber::new(s, q)?;
                            declining = true;
                            for tick in 1..=loss {
                                let step = w.advance()?;
                                if tick > fork {
                                    declining &= step.paid[A].creep < 0.;
                                }
                            }
                            let late = compare(s, q, loss, 28 * 64 * q)?;
                            let r = late.held.sites[B];
                            late_dates =
                                [at(late.first_change), at(r.hand.back), at(r.offset.back)];
                            if before_loss {
                                assert_eq!(r.hand.back, b.hand.back);
                                assert_eq!(r.offset.back, b.offset.back);
                            }
                        }
                        let clean = strict
                            && declining
                            && before_loss
                            && b.hand.sign == -1
                            && b.offset.sign == -1
                            && b.offset.opposite.is_none()
                            && h.offset.entries == 1
                            && ax.first_slide.is_none()
                            && b.hand.opposite.is_none();
                        write!(
                            grid,
                            "{id},{q},{z},{ma},{mc},{ka},{fork},{},{},{},{},{},{},",
                            x.offset(),
                            x.e,
                            at(a.offset.lost),
                            at(a.first_slide),
                            a.peak_load,
                            ax.last.offset()
                        )?;
                        write!(
                            grid,
                            "{},{},{},{},{},{},{},{},{},",
                            at(b.hand.lost),
                            at(b.offset.lost),
                            at(t.first_change),
                            at(b.hand.back),
                            at(b.offset.back),
                            at(b.hand.opposite),
                            at(h.hand.back),
                            at(h.offset.back),
                            at(h.hand.opposite)
                        )?;
                        writeln!(
                            grid,
                            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                            t.peaks[0],
                            t.peaks[1],
                            t.crossing_work[0],
                            t.verdict(),
                            u8::from(strict),
                            b.hand.sign,
                            b.offset.sign,
                            at(b.offset.opposite),
                            h.offset.entries,
                            at(ax.first_slide),
                            u8::from(declining),
                            u8::from(before_loss),
                            late_dates[0],
                            late_dates[1],
                            late_dates[2],
                            u8::from(clean)
                        )?;
                    }
                }
            }
        }
    }
    grid.flush()?;
    let mut csv=out.file("unwind.csv","id,q,time,mode,cut,held,ay,ae,ap,av,by,be,bp,bv,energy,heat,out,input,change,a_first,a_loss,a_opposite,a_end,a_slide,a_load,a_flow,b_first,b_loss,b_back,b_opposite,b_entries,b_dwell,b_p_first,b_p_loss,b_p_back,b_p_opposite,b_p_dwell,b_peak,b_work,b_slide,b_load,b_end,c_slide,c_load,verdict,d_mech,d_heat,d_line,d_strain")?;
    let mut id = 0;
    for mode in [
        "full",
        "no_heat_response",
        "constant_cap",
        "slow",
        "elastic_b",
    ] {
        for time in [28, 96] {
            for q in aether_lamella::MESHES {
                if out.sample && q != 4 {
                    id += 2;
                    continue;
                }
                let mut s = test.setup;
                for m in &mut s.materials {
                    if matches!(mode, "no_heat_response" | "slow") {
                        m.faster = 0.
                    }
                    if matches!(mode, "no_heat_response" | "constant_cap") {
                        m.weaker = 0.
                    }
                }
                if mode == "elastic_b" {
                    s.materials[B].rate = 0.;
                    s.materials[B].limit = 256.
                }
                let t = compare(s, q, q * test.cut, time * 64 * q)?;
                for (i, l) in [(0, &t.live), (1, &t.held)] {
                    id += 1;
                    let [a, b, c] = l.sites;
                    let [x, y, _] = t.at_cut;
                    write!(
                        csv,
                        "{id},{q},{time},{mode},{},{i},{},{},{},{},{},{},{},{},{},{},{},{},{},",
                        t.fork,
                        x.y,
                        x.e,
                        x.offset(),
                        x.v,
                        y.y,
                        y.e,
                        y.offset(),
                        y.v,
                        t.charged[0],
                        t.charged[1],
                        at(t.first_out),
                        at(t.first_in),
                        at(t.first_change)
                    )?;
                    write!(
                        csv,
                        "{},{},{},{},{},{},{},",
                        at(a.offset.first),
                        at(a.offset.lost),
                        at(a.offset.opposite),
                        a.last.offset(),
                        at(a.first_slide),
                        a.peak_load,
                        t.relaxed[i]
                    )?;
                    let h = b.hand;
                    let p = b.offset;
                    write!(
                        csv,
                        "{},{},{},{},{},{},{},{},{},{},{},",
                        at(h.first),
                        at(h.lost),
                        at(h.back),
                        at(h.opposite),
                        h.entries,
                        h.dwell,
                        at(p.first),
                        at(p.lost),
                        at(p.back),
                        at(p.opposite),
                        p.dwell
                    )?;
                    let [d, dh, k, e] = t.residual;
                    writeln!(
                        csv,
                        "{},{},{},{},{},{},{},{},{d:e},{dh:e},{k:e},{e:e}",
                        t.peaks[i],
                        t.crossing_work[i],
                        at(b.first_slide),
                        b.peak_load,
                        b.last.y,
                        at(c.first_slide),
                        c.peak_load,
                        t.verdict()
                    )?;
                }
            }
        }
    }
    csv.flush()?;
    paths(out, test.setup, test.cut)
}

fn paths(out: Output, s: Setup, cut: usize) -> Result<(), Error> {
    let mut movies=out.file("release.csv","id,q,held,step,ay,ae,ap,av,by,be,bp,bv,cy,ce,cp,cv,ta,tb,tc,ab,cb,emitted,emitted_p,emitted_flow,work,flow_a")?;
    let mut raw = out.file(
        "complete.csv",
        "id,name,q,held,step,ay,av,ae,as,ab,by,bv,be,bs,bb,cy,cv,ce,cs,cb",
    )?;
    let mut id = 0;
    let mut row = 0;
    for q in [2, 16] {
        let delay = 256 * q;
        for held in [0, 1] {
            let mut w = Chamber::new(s, q)?;
            let mut log = Log::new(&w);
            let mut sent = vec![[0.; 3]; delay];
            let mut work = 0.;
            let mut flow = 0.;
            let end = if q == 16 { 96 } else { 28 };
            for t in 0..=64 * q * end {
                if held == 1 && t == q * cut + 1 {
                    w = w.arrest_a()
                }
                let [p, creep, wave] = sent[t % delay];
                let prev = log.sites;
                let mut incoming = [0.; 4];
                if t > 0 {
                    let st = w.advance()?;
                    log.observe(&w, &st);
                    incoming = st.incoming;
                    assert_eq!(wave, incoming[1]);
                    sent[t % delay] = [w.heads()[A].offset(), st.paid[A].creep, st.outgoing[0]];
                    if t > q * cut {
                        flow += st.paid[A].flow_heat
                    }
                    if t > q * cut + delay {
                        work += st.paid[B].work
                    }
                }
                if q == 2 {
                    row += 1;
                    if out.sample && t % 8 != 0 {
                        continue;
                    }
                    write!(raw, "{row},unwind,{q},{held},{t}")?;
                    for x in w.heads() {
                        write!(raw, ",{},{},{},{},{}", x.y, x.v, x.e, x.skin, x.body)?
                    }
                    writeln!(raw)?;
                } else {
                    let changed = prev
                        .iter()
                        .zip(log.sites)
                        .any(|(x, y)| x.hand.now != y.hand.now || x.offset.now != y.offset.now);
                    let every = if t <= 42 * 1024 { 16 } else { 128 };
                    if t % every == 0 || changed || [cut * q + 1, cut * q + delay + 1].contains(&t)
                    {
                        id += 1;
                        write!(movies, "{id},{q},{held},{t}")?;
                        for x in w.heads() {
                            write!(movies, ",{},{},{},{}", x.y, x.e, x.offset(), x.v)?
                        }
                        for (x, m) in w.heads().iter().zip(s.materials) {
                            write!(movies, ",{}", x.skin / m.capacity)?
                        }
                        writeln!(
                            movies,
                            ",{},{},{},{p},{creep},{work},{flow}",
                            incoming[1],
                            incoming[2],
                            at(t.checked_sub(delay).filter(|n| *n > 0))
                        )?;
                    }
                }
            }
            log.check(&w)?;
        }
    }
    movies.flush()?;
    raw.flush()?;
    Ok(())
}
