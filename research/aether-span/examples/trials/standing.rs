use super::*;
/// A numerical check of the inverse. Exact continuum launches with a
/// specified distance are laboratory controls only.
pub fn put(a: &mut Line, centre: f64, eta: f64) {
    let root = a.bond().sqrt();
    let n = a.sites.len();
    for i in 1..n - 1 {
        a.sites[i].p = 4. * eta / (eta * (i as f64 - centre) / root).cosh()
    }
}
pub fn standing(root: f64, d: f64, eta: f64, other: f64, angle: f64, until: f64) -> World {
    let half = ((until + 16.) * root).ceil() as usize;
    let mut pair = Pair::new(half, root * root, 0.25 / root, 0.);
    put(&mut pair.rule, half as f64, eta);
    put(&mut pair.eye, half as f64 + (d * root).round(), other);
    World::new(pair, angle, 0.)
}
pub fn test() {
    println!("root,eta,b,wire,event,step,site,d,w,q,sqrt_k,sqrt_g,now,estimate,read_d,read_w,close,target,analytic_w,fresh_d,fresh_w,paid");
    for root in [4., 8., 16., 32.] {
        for eta in [0.75_f64, 0.84, 0.93] {
            for distance in [0., 0.5, 1., 2., 3., 4.] {
                let b = 0.8;
                let world = standing(root, distance, eta, b, 0., 12.);
                let dt = world.pair.dt;
                let rows = follow(world, (12. / dt).round() as usize);
                for (k, v) in rows.visits.into_iter().enumerate() {
                    let omega = (1. - eta * eta).sqrt();
                    let tan = eta * (omega * (v.t as f64 * dt)).sin().abs() / omega;
                    let width = if tan > 1. {
                        2. * tan.acosh() / eta
                    } else {
                        -1.
                    };
                    let fit = as_shape(v.read());
                    let [x, y, z] = v.sample;
                    println!("{root},{eta},{b},{distance},{},{},{},{},{x},{y},{z},{},{},{},{},{},{width},{},{}",
                    k+1,v.t,v.j,lengths(v.physical),mark(v.contact.input.now),state(v.read()),lengths(fit),
                    yes(fit.zip(v.physical).is_some_and(|(a,b)|a.close(b))),yes(v.rule.count==1),lengths(as_shape(infer(v.sample))),v.contact.paid)
                }
            }
        }
    }
}
