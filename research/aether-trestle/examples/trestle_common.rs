#![forbid(unsafe_code)]
//! Test equality under an actual support wave, including all later
//! returns until the declared horizon. Secondary mass is the ruler.
include!("book/row.rs");
#[path = "book/files.rs"]
mod files;
use aether_trestle::{
    bench::{fresh, other, preset, History, Reading, COMMON, MARK},
    bound::{compare, hull, quiet_margin},
    Trestle,
};
use files::{save, MESHES};

fn lock(w: &Trestle, case: &str) -> (&'static str, f64) {
    if case == "level_split" {
        return ("apart", 0.);
    }
    if case == "level_only" {
        return quiet_margin(w)
            .filter(|&x| x > 0.)
            .map_or(("open", 0.), |x| ("quiet", x));
    }
    if let Some(z) = hull(w).filter(|a| a.holds()) {
        return ("box", z.margin[0].min(z.margin[1]));
    }
    compare(w)
        .unwrap()
        .c_margin
        .filter(|&v| v > 0.)
        .map_or(("open", 0.), |x| ("motion", x))
}

fn main() {
    let (dir, sample) = files::arguments();
    let mut results=String::from("case,past,q,speed,end,first,blank,entries,last,x64,x,y,low,high,gap_max,rate_max,first_gap,proof,at,slack,dry,slip,numerical,removed,diverted,dE,dP\n");
    let mut trace = String::from("case,past,t,x,y,p,gap,incident\n");
    let mut choices = String::from("route,past,mass,drag,first,blank,entries,x64,low,high\n");
    for h in [History::Bare, History::Late, History::Once, History::Live] {
        let label = h.name();
        let v = fresh(h).unwrap().0.speed;
        for &q in MESHES {
            if sample && q != 4 {
                continue;
            }
            for &n in COMMON {
                let passive = matches!(n, "level" | "tilt");
                if !passive && label != "bare" || n.starts_with("tilt") && q > 16 {
                    continue;
                }
                let mut t = preset(n, q, v).unwrap();
                t.duration = match n {
                    "level_cut" | "level_omit" => 2560,
                    "level" | "tilt" => 512,
                    _ => 64,
                };
                let (mut g, mut rate, mut hand) = (Reading::default(), 0_f64, 0.);
                let mut fixed = None;
                let unit = t.rate() * 64;
                let (_, r) = t
                    .record(|i, w, f| {
                        let c = w.sites()[2];
                        assert_eq!(f.incoming[2][0], 0.);
                        if i == unit {
                            hand = c.y[0]
                        }
                        g.see(i, other(c));
                        rate = rate.max((c.v[0] - c.v[1]).abs());
                        if let Some((_, _, _, state)) = fixed {
                            assert_eq!(state, c.y)
                        } else if i % unit == 0 {
                            let (how, size) = lock(w, n);
                            if how != "open" {
                                fixed = Some((how, size, i, c.y))
                            }
                        }
                        if q == 4
                            && ((2700..=3150).contains(&i) || (i % 512 == 0 && i <= 512 * 256))
                        {
                            row!(
                                &mut trace,
                                n,
                                label,
                                i,
                                c.y[0],
                                c.y[1],
                                c.origin,
                                c.gap(),
                                f.incoming[2][2]
                            )
                        }
                    })
                    .unwrap();
                let [e, p] = r.balance();
                let [dry, slip, num, removed, impulse] = r.bills;
                let (how, slack, at, _) = fixed.unwrap_or(("open", 0., 0, [0.; 2]));
                let gap = g.high.max(-g.low);
                if n.starts_with("level") {
                    assert_eq!((rate, gap), (0., 0.))
                }
                let a = r.read[2];
                row!(
                    &mut results,
                    n,
                    label,
                    q,
                    v,
                    t.duration * t.rate(),
                    a.first,
                    a.blank,
                    a.entries,
                    a.last,
                    hand,
                    r.end[2].y[0],
                    r.end[2].y[1],
                    a.low,
                    a.high,
                    gap,
                    rate,
                    g.first,
                    how,
                    at,
                    slack,
                    dry,
                    slip,
                    num,
                    removed,
                    impulse,
                    e,
                    p
                )
            }
        }
        // Repeat the short exploratory material grid on both topologies.
        // A longer pass above checks the selected setting against later returns.
        for name in ["cut", "round"] {
            for m in [0.03125, 0.0625, 0.125, 0.25, 0.5, 1.] {
                if sample && m != 0.03125 {
                    continue;
                }
                for j in 2..=16 {
                    let f = f64::from(j) / 4.;
                    let mut t = preset(name, 4, v).unwrap();
                    let c = &mut t.layout.mounts[2].pair;
                    c.mass = [m; 2];
                    c.drag = [f * MARK; 2];
                    c.spring = [0.0625; 2];
                    let (_, r) = t
                        .record(|_, w, _| assert_eq!(w.sites()[2].gap(), 0.))
                        .unwrap();
                    let a = r.read[2];
                    row!(
                        &mut choices,
                        name,
                        label,
                        m,
                        f,
                        a.first,
                        a.blank,
                        a.entries,
                        r.end[2].y[0],
                        a.low,
                        a.high
                    )
                }
            }
        }
    }
    save(&dir, "common", results);
    save(&dir, "hidden", trace);
    save(&dir, "pairs", choices)
}
