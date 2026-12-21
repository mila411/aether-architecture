use super::*;
use aether_spindrift::bench;

// Change only the conversion at the second collision. Preserve every
// component of the state, and continue to account from the same origin.
fn change(s: &mut Sheet, capture: Capture) {
    let mut after = Sheet::new(s.sites.len(), Law { capture, ..s.law() }, 0);
    after.sites.clone_from(&s.sites);
    after.stream.clone_from(&s.stream);
    *s = after
}

pub fn tracks() {
    println!("case,n,t,i,loose,right,left,v,strain,motion,heat,offer,paid,light,reflected,dump,deposit,gain,waste,end_loose,end_motion,end_heat,jobs,error");
    for (name, hops, amp, d, end) in [
        ("loop", 8, 3., 1. / 64., 32),
        ("sink", 8, 3., 1. / 64., 32),
        ("brake", 8, 3., 1. / 64., 32),
        ("silence", 4, 3.75, 1. / 128., 40),
        ("silence_sink", 4, 3.75, 1. / 128., 40),
        ("gap", 6, 6., 0., 64),
        ("unit", 2, 4., 0.125, 40),
        ("fast", 8, 4., 0.125, 24),
        ("pair", 8, 4., 0.125, 24),
        ("substitute", 8, 4., 0.125, 24),
        ("late", 8, 4., 0.125, 24),
    ] {
        let paired = matches!(name, "pair" | "substitute" | "late");
        let mut law = Law {
            hops,
            ..Law::default()
        };
        law.foam.spread = d;
        if name == "silence_sink" {
            law.capture = Capture::Mix(0.);
        }
        let mut s = if paired {
            bench::prepare(name)
        } else {
            single(N, law, name == "unit")
        };
        let n = s.sites.len();
        let mut lab = Lab::new(&s);
        for t in 0..=end {
            if t == 15 {
                match name {
                    "sink" => change(&mut s, Capture::Mix(0.)),
                    "brake" => change(&mut s, Capture::Matched(0.5)),
                    _ => {}
                }
            }
            let old = s.clone();
            let mut y = vec![Event::default(); n];
            let mut hits = vec![Impact::default(); n];
            lab.tick(
                &mut s,
                |i| {
                    if paired {
                        bench::input(name, i, t)
                    } else {
                        (
                            if i == 0 && t == 0 {
                                flash(amp)
                            } else {
                                Beam::OFF
                            },
                            true,
                        )
                    }
                },
                |i, e| y[i] = e,
                |i, k| hits[i] = k,
            );
            for i in 0..n {
                let a = old.sites[i];
                let b = s.sites[i];
                let mut p = Flow::default();
                for q in &old.stream[i * RESOLUTION..(i + 1) * RESOLUTION] {
                    p.left += q.left;
                    p.right += q.right;
                }
                let e = y[i];
                let k = hits[i];
                let u = a.motion;
                println!("{name},{n},{t},{i},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                a.loose,p.right,p.left,u.speed(),u.right-u.left,u.energy(),a.heat,e.offer,bit(e.paid()),e.light.power(),e.reflected.energy(),e.dump,k.amount,k.gain(),k.heat,b.loose,b.motion.energy(),b.heat,lab.jobs,lab.error)
            }
        }
    }
}
