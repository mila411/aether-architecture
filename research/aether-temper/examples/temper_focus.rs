#![forbid(unsafe_code)]
mod common;
use aether_temper::{
    bench::{mirror, optical, Log},
    cases::{get, NAMES},
    pulse::compare,
    Chamber, Setup, A, B,
};
use common::{at, Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let mut csv=out.file("focus.csv","id,name,q,until,cut,arrival,out,input,change,verdict,held,la,lc,cut_ay,cut_ap,cut_by,cut_bp,cut_mech,cut_heat,a_first,a_loss,a_back,a_end,a_p_first,a_p_loss,a_p_back,a_p_end,a_slide,a_load,a_flow,a_dry,b_first,b_loss,b_back,b_opposite,b_entries,b_dwell,b_end,b_p_first,b_p_loss,b_p_back,b_p_end,b_peak,b_work,b_slide,b_load,b_flow,b_dry,d_mech,d_heat,d_line,d_strain")?;
    let mut inv=out.file("mirror.csv","id,name,q,until,unequal_strands,unequal_drive,unequal_receiver,unequal_heat,unequal_work,unequal_end_offsets,peak_work,peak_cost")?;
    let mut ids = 0;
    for name in NAMES {
        let test = get(name, kick)?;
        for q in aether_lamella::MESHES {
            ids += 1;
            if out.sample && q != 4 {
                continue;
            }
            let until = test.time * 64 * q;
            let s = test.setup;
            let t = compare(s, q, q * test.cut, until)?;
            let x = t.at_cut[A];
            let y = t.at_cut[B];
            let [d, h, k, i] = t.residual;
            for (held, l) in [(0, &t.live), (1, &t.held)] {
                let a = l.sites[A];
                let b = l.sites[B];
                let id = 2 * ids + held - 1;
                write!(
                    csv,
                    "{id},{name},{q},{until},{},{},{},{},{},{},{held},{},{},{},{},{},{},{},{},",
                    t.fork,
                    t.arrival,
                    at(t.first_out),
                    at(t.first_in),
                    at(t.first_change),
                    t.verdict(),
                    s.lengths[0] * q,
                    s.lengths[1] * q,
                    x.y,
                    x.offset(),
                    y.y,
                    y.offset(),
                    t.charged[0],
                    t.charged[1]
                )?;
                write!(
                    csv,
                    "{},{},{},{},{},{},{},{},{},{},{},{},",
                    at(a.hand.first),
                    at(a.hand.lost),
                    at(a.hand.back),
                    a.last.y,
                    at(a.offset.first),
                    at(a.offset.lost),
                    at(a.offset.back),
                    a.last.offset(),
                    at(a.first_slide),
                    a.peak_load,
                    t.relaxed[held],
                    a.dry
                )?;
                let m = b.hand;
                let p = b.offset;
                write!(
                    csv,
                    "{},{},{},{},{},{},{},{},{},{},{},{},{},",
                    at(m.first),
                    at(m.lost),
                    at(m.back),
                    at(m.opposite),
                    m.entries,
                    m.dwell,
                    b.last.y,
                    at(p.first),
                    at(p.lost),
                    at(p.back),
                    b.last.offset(),
                    t.peaks[held],
                    t.crossing_work[held]
                )?;
                writeln!(
                    csv,
                    "{},{},{},{},{d:e},{h:e},{k:e},{i:e}",
                    at(b.first_slide),
                    b.peak_load,
                    b.flow,
                    b.dry
                )?;
            }
            let r = symmetry(s, q, until)?;
            writeln!(
                inv,
                "{ids},{name},{q},{until},{},{},{},{},{},{},{},{}",
                r.count[0],
                r.count[1],
                r.count[2],
                r.count[3],
                r.count[4],
                r.count[5],
                r.work,
                r.cost
            )?;
        }
    }
    csv.flush()?;
    inv.flush()?;
    let mut cuts=out.file("cuts.csv","id,name,q,time,cut,first_change,a_offset,a_e,a_loss,a_held,b_first,b_loss,b_back,h_back,b_p_back,h_p_back,b_peak,h_peak,verdict")?;
    let mut id = 0;
    for name in ["quiet", "veto", "stop"] {
        let t = get(name, kick)?;
        for q in [4, 16, 32] {
            for cut in (0..=512).step_by(4) {
                id += 1;
                if out.sample && (q != 4 || cut % 32 != 0) {
                    continue;
                }
                let p = compare(t.setup, q, cut * q, 64 * q * t.time)?;
                let a = p.at_cut[A];
                let b = p.live.sites[B];
                let h = p.held.sites[B];
                writeln!(
                    cuts,
                    "{id},{name},{q},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    t.time,
                    p.fork,
                    at(p.first_change),
                    a.offset(),
                    a.e,
                    at(p.live.sites[A].offset.lost),
                    p.held.sites[A].last.offset(),
                    at(b.hand.first),
                    at(b.hand.lost),
                    at(b.hand.back),
                    at(h.hand.back),
                    at(b.offset.back),
                    at(h.offset.back),
                    p.peaks[0],
                    p.peaks[1],
                    p.verdict()
                )?;
            }
        }
    }
    cuts.flush()?;
    Ok(())
}
#[derive(Default)]
struct Symmetry {
    count: [usize; 6],
    work: f64,
    cost: f64,
}
fn symmetry(s: Setup, q: usize, n: usize) -> Result<Symmetry, Error> {
    let mut orig = Chamber::new(s, q)?;
    let mut mirror = Chamber::new(mirror(s), q)?;
    let mut lo = Log::new(&orig);
    let mut lm = Log::new(&mirror);
    let mut r = Symmetry::default();
    for _ in 0..n {
        let p = orig.advance()?;
        let m = mirror.advance()?;
        lo.observe(&orig, &p);
        lm.observe(&mirror, &m);
        let x = orig.heads()[B];
        let y = mirror.heads()[B];
        let a = p.incoming;
        let b = m.incoming;
        let f = p.paid[B];
        let g = m.paid[B];
        let flags = [
            a[1..3] != b[1..3],
            a[1] - a[2] != b[1] - b[2],
            (x.y, x.v, x.e) != (y.y, y.v, y.e),
            (x.skin, x.body) != (y.skin, y.body),
            f.work != g.work
                || f.loss != g.loss
                || f.flow_heat != g.flow_heat
                || f.dry_heat != g.dry_heat
                || f.drag_heat != g.drag_heat,
            orig.heads()[A].offset() != mirror.heads()[A].offset(),
        ];
        for (k, diff) in r.count.iter_mut().zip(flags) {
            *k += usize::from(diff)
        }
        r.work = r.work.max(f.work.abs());
        r.cost = r.cost.max(f.loss + f.flow_heat + f.drag_heat + f.dry_heat);
    }
    lo.check(&orig)?;
    lm.check(&mirror)?;
    Ok(r)
}
