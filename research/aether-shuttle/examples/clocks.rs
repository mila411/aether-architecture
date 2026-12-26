use super::num;
use aether_shuttle::{clock::Clock, flight::Span, Pair};

const GAINS: [f64; 7] = [1., 0.999, 0.99, 0.95, 0.9, 0.85, 0.78];
const DRIFTS: [f64; 5] = [-0.5, -0.25, 0., 0.25, 0.5];
fn rig(u: f64, through: f64) -> Clock {
    Clock {
        span: Span::family(1., u),
        through,
        ..Clock::default()
    }
}
pub fn rhythm() {
    println!("drift,gain,time,left,right,x_l,x_r,v_l,v_r,friction,meters");
    for u in DRIFTS {
        for g in [1., 0.999, 0.78] {
            rig(u, g)
                .run(256, 32., |t, l, r| {
                    if (t * 4.).fract() == 0. {
                        println!(
                            "{u},{g},{t},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
                            l.dials.here,
                            r.dials.here,
                            l.mass_position,
                            r.mass_position,
                            l.speed,
                            r.speed,
                            l.friction + r.friction,
                            l.metered + r.metered
                        );
                    }
                })
                .unwrap();
        }
    }
}
pub fn marks() {
    println!("drift,gain,mark,time_l,time_r,skew,one_l,two_l,three_l,one_r,two_r,three_r,f_l,f_r");
    for u in DRIFTS {
        for g in GAINS {
            let r = rig(u, g).run(256, 64., |_, _, _| {}).unwrap();
            for j in 0..r.ticks[0].len().max(r.ticks[1].len()).min(20) {
                let l = r.ticks[0].get(j);
                let d = r.ticks[1].get(j);
                print!(
                    "{u},{g},{},{},{},{}",
                    j + 1,
                    num(l.map(|x| x.age)),
                    num(d.map(|x| x.age)),
                    num(l.zip(d).map(|(x, y)| y.age - x.age))
                );
                for m in [l, d] {
                    for i in 1..=3 {
                        print!(",{}", num(m.map(|x| x.dials.values()[i])));
                    }
                }
                for m in [l, d] {
                    print!(
                        ",{}",
                        num(m.and_then(|x| x.dials.compare(g)).map(|v| v.fraction))
                    );
                }
                println!();
            }
        }
    }
}
pub fn glass() {
    println!("drift,gain,n,m_l,m_r,v_l,v_r,coast,y_l,y_r,ticks_l,ticks_r,cap_l,cap_r,road,kinetic,heat,meter,peak");
    for u in [-0.25, 0., 0.25] {
        for g in GAINS {
            for (n, masses) in [
                (64, Pair(0.5, 1.25)),
                (256, Pair(0.5, 1.25)),
                (1024, Pair(0.5, 1.25)),
                (256, Pair(1., 0.5)),
            ] {
                let c = Clock {
                    masses,
                    ..rig(u, g)
                };
                let r = c.run(n, 64., |_, _, _| {}).unwrap();
                let (l, b) = (r.left, r.right);
                let limit = c.travel_limit();
                println!("{u},{g},{n},{},{},{:.10},{:.10},{:.10},{:.10},{:.10},{},{},{},{},{:.10},{:.10},{:.10},{:.10},{:.4e}",
                    masses.0,masses.1,l.speed,b.speed,c.coast_speed().unwrap(),l.dials.here,b.dials.here,
                    r.ticks[0].len(),r.ticks[1].len(),num(limit.map(|x|x.0)),num(limit.map(|x|x.1)),r.road,
                    l.stored(masses.0)+b.stored(masses.1),l.friction+b.friction,l.metered+b.metered,r.peak);
            }
        }
    }
}
