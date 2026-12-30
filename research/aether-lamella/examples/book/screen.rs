use aether_lamella::{
    bench::{Pair, Trial},
    Pickup, MARK,
};
use std::fmt::Write;
pub fn header() -> String {
    let mut t="id,q,until,row,share,bond,viscosity,shear,strength,compliance,up,tap,z,length,mu,k,drag,pad,limit".to_string();
    for side in ["live", "fixed"] {
        for arm in 0..2 {
            for field in [
                "first", "loss", "back", "entries", "x", "early", "later", "last", "yield",
            ] {
                write!(t, ",{side}{arm}_{field}").unwrap()
            }
        }
    }
    t.push_str(",wave,stretch,core,front,paid,receipt,reply,reaction,hand,slip,peak_e,reserve,early_set,peak_set,end_set,work,heat,dE,dP,read,fresh,prevent,induce\n");
    t
}
pub fn row(s: &mut String, id: usize, t: Trial, p: &Pair) {
    let a = t.setup.surface;
    let b = t.setup.bridge;
    let m = b.load;
    let u = &p.free.observed;
    let tap = match a.pickup {
        Pickup::Face => "face",
        Pickup::Bond => "bond",
    };
    write!(
        s,
        "{id},{},{},{},{},{},{},{},{},{},{},{tap},{},{},{},{},{},{},{}",
        t.q,
        u.until,
        a.row,
        a.share,
        a.bond,
        a.viscosity,
        a.shear,
        a.strength,
        a.hand_compliance,
        t.setup.upstream,
        b.z,
        b.length[0],
        m.mass,
        m.spring,
        m.damping,
        m.pad,
        m.limit / MARK
    )
    .unwrap();
    for result in [&p.free, &p.locked] {
        let v = &result.observed;
        for (k, z) in v.log[..2].iter().enumerate() {
            let h = z.hand;
            write!(
                s,
                ",{},{},{},{},{:.10},{:.10},{:.10},{},{}",
                h.first,
                h.loss,
                h.again,
                h.entries,
                result.end[k].y[0] / MARK,
                z.initial_peak / MARK,
                z.later_peak / MARK,
                z.last_early,
                z.renewed
            )
            .unwrap();
        }
    }
    for v in [
        u.wave,
        u.stretch,
        u.core,
        u.front,
        u.paid,
        u.receipt,
        u.reply,
        p.reaction,
        p.different,
        u.first_yield,
    ] {
        write!(s, ",{v}").unwrap()
    }
    for v in [
        u.peak_before,
        u.reserve,
        u.peak_set_before,
        u.peak_set,
        p.free.receiver.permanent(),
    ] {
        write!(s, ",{:.12}", v / MARK).unwrap()
    }
    let l = p.free.ledger;
    writeln!(
        s,
        ",{:e},{:e},{:e},{:e},{},{},{},{}",
        l.paid,
        l.receiver_heat,
        l.energy_error,
        l.momentum_error,
        u8::from(u.preslip()),
        u8::from(u.untouched()),
        u8::from(p.prevented()),
        u8::from(p.induced())
    )
    .unwrap();
}
