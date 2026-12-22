use super::*;
use std::f64::consts::PI;

/// One polarization and one set of memory modes for both observing points.
fn run(id: usize, setup: Setup, odd: bool) {
    let mut x = setup.world();
    let parity = if odd { "odd" } else { "even" };
    if odd {
        for (i, v) in x.pair.eye.sites.iter_mut().enumerate() {
            let y = (i as f64 - setup.half as f64) / setup.eye.radius;
            v.p *= 8. * (PI * y).sin() / (3. * 3_f64.sqrt());
        }
    }
    let energy = x.energy();
    let mut old = vec![];
    let mut seq = 0;
    let mut longest = 0;
    let mut gap = 0;
    let mut former = None;
    let mut paid = 0.;
    let mut formed = 0;
    let mut live = false;
    let prefix = format!(
        "{id},{parity},{},{},{},{},{},{}",
        setup.rule.rate, setup.eye.rate, setup.eye.radius, setup.root, setup.dt, setup.offset
    );
    for step in 1..=setup.steps {
        if seq > 0 && x.pair.margin() > 0. {
            gap += 1;
            longest = longest.max(gap)
        } else {
            gap = 0;
        }
        let hits = x.advance(&mut old);
        let now = x.pair.eye.peak() >= PI;
        formed += usize::from(now && !live);
        live = now;
        if hits.is_empty() {
            continue;
        }
        seq += 1;
        let a = islands(&x.pair.rule);
        let b = islands(&x.pair.eye);
        let actual = if let [(i, _), (j, _)] = hits[..] {
            let separate = x.pair.eye.sites[i + 1..j].iter().any(|s| s.q.abs() < PI);
            if separate && b.count == 2 && b.peak < 3. * PI {
                a.shape(i, setup.root).map(|s| Shape {
                    distance: (j - i) as f64 / setup.root,
                    ..s
                })
            } else {
                None
            }
        } else {
            None
        };
        let truth = flags(
            former
                .zip(actual)
                .map(|(s, t): (Shape, Shape)| s.changes(t)),
        );
        former = actual;
        paid += hits.iter().map(|h| h.1.paid).sum::<f64>();
        let drift = x.energy() + x.heat() - energy;
        for (k, &(j, c)) in hits.iter().enumerate() {
            let fresh = c.input.now.and_then(Mark::diameter);
            let trace = c.input.trace.and_then(Mark::diameter);
            let reply = flags(trace.zip(fresh).map(|(s, t)| s.changes(t)));
            println!("{prefix},{seq},{step},{formed},{longest},{},{k},{j},{},{},{},{},{},{},{},{truth},{reply},{},{paid},{},{},{energy},{drift}",hits.len(),a.count,b.count,lengths(actual),mark(c.input.now),mark(c.input.trace),lengths(fresh),lengths(trace),c.paid,x.heat(),c.echo.scatter)
        }
        longest = 0;
    }
    if seq == 0 {
        println!(
            "{prefix},0,-1,{formed},0,0,0,-1,0,0,-1,-1,_,_,-1,-1,-1,-1,??,??,0,0,0,0,{energy},{}",
            x.energy() + x.heat() - energy
        )
    }
}

pub fn sweep() {
    println!("id,parity,rule,eye,radius,root,dt,offset,event,step,births,longest,hits,end,site,n_rule,n_eye,d,w,now,trace,read_d,read_w,past_d,past_w,truth,decision,debit,paid,heat,scatter,start,drift");
    let mut id = 0;
    for odd in [false, true] {
        for radius in [24., 32., 48., 64.] {
            for rate in [2.4, 2.8, 3.2, 3.6, 4., 4.4] {
                let mut setup = compact(3.125, rate, 0.);
                setup.drag = 1.5;
                setup.eye.radius = radius;
                run(id, setup, odd);
                id += 1;
            }
        }
    }
}
