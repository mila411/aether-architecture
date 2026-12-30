use super::{save, MESHES};
use aether_trestle::{
    bench::{preset, MARK},
    bound::{compare, hull, quiet_margin},
    Trestle,
};
use std::path::Path;

fn snapshot(w: &Trestle, name: &str, q: usize, t: usize, rows: &mut String) -> bool {
    let [_, b, c] = w.sites();
    let strict = name == "only";
    // Once a permanent absorber is in use, moving references would
    // be invalid. Only a local zero-future-input test is made there.
    let bounds = (!strict).then(|| compare(w).unwrap());
    let joint = if strict { None } else { hull(w) };
    let slack = if strict {
        quiet_margin(w)
    } else {
        bounds.and_then(|s| s.c_margin)
    };
    let frozen = joint.is_some_and(|h| h.holds()) || slack.is_some_and(|f| f > 0.);
    let b_bound = bounds.and_then(|d| d.band(1, MARK));
    let c_bound = bounds.and_then(|d| d.band(2, MARK));
    // C link compliance is computed below for the difference x-y.
    let m = w.layout().mounts[2].pair;
    let [k, l] = m.spring;
    let compliance = (k + l) / (k * l + m.link * (k + l));
    let radius =
        bounds.map(|s| ((s.difference * (1. + 1e-8) + 1e-30) * 2. * compliance).sqrt() + 1e-14);
    let gap = bounds.zip(radius).and_then(|(d, r)| {
        let center = d.z[2][0] - d.z[2][1];
        if center.abs() + r < MARK {
            Some(0i8)
        } else if center - r >= MARK {
            Some(1)
        } else if center + r <= -MARK {
            Some(-1)
        } else {
            None
        }
    });
    let final_c = frozen || (c_bound.is_some() && gap.is_some());
    let certified = final_c && (strict || joint.is_some_and(|h| h.holds()) || b_bound.is_some());
    row!(
        rows,
        name,
        q,
        t,
        b.y[0],
        b.y[1],
        b.v[2],
        c.y[0],
        c.y[1],
        c.v[2],
        b.sliding(),
        c.sliding(),
        bounds.map(|s| s.u),
        bounds.map(|s| s.field),
        bounds.map(|s| s.difference),
        bounds.map(|s| s.z[1][0]),
        bounds.map(|s| s.z[2][0]),
        bounds.map(|s| s.z[2][1]),
        bounds.map(|s| s.radius[1]),
        bounds.map(|s| s.radius[2]),
        radius,
        slack,
        joint.map(|h| h.range[0]),
        joint.map(|h| h.range[1]),
        joint.map(|h| h.margin[0]),
        joint.map(|h| h.margin[1]),
        b_bound.unwrap_or(9),
        c_bound.unwrap_or(9),
        gap.unwrap_or(9),
        frozen,
        certified
    );
    certified
}

pub fn run(dir: &Path, sample: bool, v: f64) {
    let mut rows=String::from("case,q,t,Bx,By,Bv,Cx,Cy,Cv,B_slides,C_slides,u,field,D,center_B,center_C,center_R,radius_B,radius_C,radius_gap,margin_C,lo,hi,margin_B_box,margin_C_box,B_band,C_band,gap_band,locked_C,decided\n");
    for &q in MESHES {
        if sample && q != 4 {
            continue;
        }
        for name in [
            "cut",
            "only",
            "omit",
            "flip",
            "absent",
            "attached",
            "split",
            "direct",
            "silent",
            "reverse",
            "balanced",
            "fed",
            "floating",
            "inverted",
            "joined",
            "separated",
            "blocked",
            "damped",
        ] {
            if q > 16 && !["cut", "only", "omit", "floating", "joined"].contains(&name) {
                continue;
            }
            let t = preset(name, q, v).unwrap();
            let mut w = t.world().unwrap();
            let mut decided = false;
            let period = 16 * t.rate();
            let max = if sample { 4 } else { 160 };
            let mut first = None;
            for block in 1..=max {
                for j in 1..=period {
                    let i = (block - 1) * period + j;
                    t.advance(&mut w, i).unwrap();
                    if let Some((bx, cx, cg)) = first {
                        let [_, b, c] = w.sites();
                        let f = aether_trestle::bench::sign;
                        if name != "only" {
                            assert_eq!(f(b.y[0]), bx)
                        }
                        assert_eq!((f(c.y[0]), f(c.gap())), (cx, cg));
                    }
                }
                if (q == 4 || block.is_power_of_two() || block % 8 == 0 || block == max)
                    && snapshot(&w, name, q, block * period, &mut rows)
                {
                    let [_, b, c] = w.sites();
                    first.get_or_insert((
                        aether_trestle::bench::sign(b.y[0]),
                        aether_trestle::bench::sign(c.y[0]),
                        aether_trestle::bench::sign(c.gap()),
                    ));
                    if decided && block >= 4 {
                        break;
                    }
                    decided = true;
                }
            }
        }
    }
    save(dir, "future", rows)
}
