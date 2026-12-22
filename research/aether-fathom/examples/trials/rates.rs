use super::*;

fn flash(a: &mut Line, x: f64, r: f64, k: f64) -> (f64, f64) {
    let f = Kick {
        radius: r,
        rate: k,
        tilt: 0.,
    };
    let (mut supply, mut take) = (0., 0.);
    for i in 1..a.sites.len() - 1 {
        let p = a.sites[i].p + f.at(a.x(i) - x).p;
        let cost = -a.set_rate(i, p);
        supply += cost.max(0.);
        take += (-cost).max(0.);
    }
    (supply, take)
}
fn trial(l: Law, r: f64, a: f64, b: f64, x: f64, t: f64) {
    let mut line = Line::new(l, (52. / l.h).round() as usize);
    let (cost, _) = flash(&mut line, 0., r, a);
    let mut early = 0.;
    for _ in 0..ticks(l, t) {
        line.step();
        early = f64::max(early, ridge(&line).peak.abs());
    }
    let (added, taken) = flash(&mut line, x, r, b);
    let n = ticks(l, 44. - t);
    let (mut ev, _) = sequence(&mut line, n);
    let drift = line.energy() - cost - added + taken;
    let count = ev.len();
    ev.retain(|e| e.end <= n);
    let most = ev.iter().map(|e| e.most).max().unwrap_or(0);
    let inc = ev
        .windows(2)
        .filter(|p| p[1].r.place > p[0].r.place)
        .count();
    let (i, p) = ev.first().map_or((0., 0.), |e| (e.r.place, e.r.peak));
    let (j, q) = ev.last().map_or((0., 0.), |e| (e.r.place, e.r.peak));
    let track = ev
        .iter()
        .map(|e| {
            format!(
                "{}:{}:{}:{}",
                e.begin,
                e.end,
                e.crown,
                (e.r.place / l.h).round() as i32
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    println!("{},{r},{a},{b},{x},{t},{cost},{added},{taken},{drift},{early},{count},{},{most},{inc},{i},{p},{j},{q},{}",l.h,ev.len(),if track.is_empty(){"-"}else{track.as_str()});
}
fn header() {
    println!("h,radius,first,second,offset,delay,initial,added,taken,drift,early,count,closed,max_islands,advance,first_x,first_q,last_x,last_q,track");
}
pub fn kicks() {
    header();
    let law = Law::new(0.2);
    for r in [2., 3., 4.] {
        for x in [0.5, 1., 1.5, 2.] {
            for t in [0.5, 1., 1.5, 2.] {
                for k in [1.5, 1.75, 2., 2.25, 2.5, 2.75] {
                    trial(law, r, k, k, x, t)
                }
            }
        }
    }
}

pub fn twins() {
    header();
    for h in [0.2, 0.1, 0.05] {
        let law = Law::new(h);
        for (r, a, d) in [(4., 2., 1.5), (4., 2.25, 2.), (3., 2.5, 2.)] {
            for (first, second, x, t) in [
                (a, a, 2., d),
                (a, a, -2., d),
                (a, 0., 2., d),
                (0., a, 2., d),
                (a, a, 0., d),
                (a, a, 2., 0.),
                (a, -a, 2., d),
            ] {
                trial(law, r, first, second, x, t);
            }
        }
    }
}
