use aether_riffle::four::Ratio;
use aether_riffle::shell::{
    census, Frame,
    Layout::{self, *},
    A, DARK,
};
use std::collections::BTreeMap;

pub fn shells() {
    println!("frame,a,b,c,d,brightness,sector,weight,flight,pause,from_dark,from_dark_pause,flips,pause_flips");
    let f = Flight.graph();
    let p = Pause.graph();
    let flips = |s: Frame, map: &BTreeMap<Frame, u32>| {
        map.iter()
            .filter(|(t, _)| t.sector() != s.sector())
            .map(|(_, w)| w)
            .sum::<u32>()
    };
    for (&s, row) in &f {
        let [a, b, c, d] = s.light();
        println!(
            "{s},{a},{b},{c},{d},{},{},{},{},{},{},{},{},{}",
            s.brightness(),
            s.sector(),
            s.weight(),
            row.len(),
            p[&s].len(),
            f[&DARK].get(&s).unwrap_or(&0),
            p[&DARK].get(&s).unwrap_or(&0),
            flips(s, row),
            flips(s, &p[&s])
        );
    }
}

pub fn widths() {
    println!("sites,layout,classes,even_frames,odd_frames,even_mass,odd_mass,draws,point_plus,point_total,share_num,share_den,return_num,return_den");
    for n in 4..=20 {
        let [c0, c1] = census(n, false).unwrap();
        let [m0, m1] = census(n, true).unwrap();
        for layout in [Flight, Pause] {
            let (p, ways) = layout.point(n).unwrap();
            let moment: u128 = p
                .iter()
                .map(|(v, w)| u128::from(v.unsigned_abs()).pow(2) * u128::from(*w))
                .sum();
            let k = Ratio::new(moment, 72 * u128::from(ways));
            let classes = if layout == Flight && n % 2 == 0 { 2 } else { 1 };
            let draws = 14u128.pow(n as u32);
            // With pauses OR with odd width the alternating saturated
            // target cannot be assembled from the balanced dark state.
            let back = Ratio::new(u128::from(classes == 2), draws);
            println!(
                "{n},{layout:?},{classes},{c0},{c1},{m0},{m1},{draws},{},{ways},{},{},{},{}",
                p.get(&8).unwrap_or(&0),
                k.0,
                k.1,
                back.0,
                back.1
            );
        }
    }
}

pub fn pairing() {
    println!(
        "layout,sector,offset,lag,states,edges,assignments,neither,near,far,both,changed_sector"
    );
    for layout in [Flight, Pause] {
        let graph = layout.graph();
        for sector in 0..=1 {
            for offset in 1..=2 {
                for lag in 0..=1 {
                    let (mut counts, mut flips, mut edges, mut states) = ([0; 4], 0, 0, 0);
                    for (s, row) in &graph {
                        if s.sector() != sector {
                            continue;
                        }
                        states += 1;
                        edges += row.len();
                        for (next, w) in row {
                            let t = if lag == 0 { s } else { next };
                            counts[usize::from(s.lit()[0]) + 2 * usize::from(t.lit()[offset])] +=
                                *w;
                            if s.sector() != next.sector() {
                                flips += *w
                            }
                        }
                    }
                    let [a, b, c, d] = counts;
                    println!("{layout:?},{sector},{offset},{lag},{states},{edges},{},{a},{b},{c},{d},{flips}",a+b+c+d);
                }
            }
        }
    }
}

pub fn drawings() {
    println!("case,step,choice,frame,a,b,c,d,sector,brightness");
    let trace = |label: &str, layout: Layout, mut f: Frame, indices: &[u32]| {
        for j in 0..=indices.len() {
            let [a, b, c, d] = f.light();
            let branch = if j == 0 {
                "start".into()
            } else {
                indices[j - 1].to_string()
            };
            println!(
                "{label},{j},{branch},{f},{a},{b},{c},{d},{},{}",
                f.sector(),
                f.brightness()
            );
            if let Some(&i) = indices.get(j) {
                f = layout.branch(f, i).unwrap()
            }
        }
    };
    trace("return", Flight, A, &[0, 2561, 0, 2561]);
    trace("new", Flight, A.inverted(), &[0, 2561, 0, 2561]);
    trace("neither", Flight, DARK, &[2561, 0, 2561]);
    trace("switch", Flight, "5344".parse().unwrap(), &[0, 58, 0, 58]);
    trace("pause", Pause, DARK, &[1, 0, 0, 0]);
}
