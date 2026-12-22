use super::*;
use aether_span::twins::*;
pub fn search() {
    let h = history(false);
    let w = h.world;
    let j = 381;
    let previous = h.prior;
    let mut plain = w.clone();
    let mut old = vec![];
    let mut obs = vec![];
    for _ in 0..9 {
        let e = plain.advance(&mut old);
        obs.extend(e)
    }
    assert_eq!(obs.len(), 1);
    assert_eq!(obs[0].0, j);
    let contact = obs[0].1;
    println!("strength,offset,radius,work,drive,step,site,islands,left,right,d,w,ratio,truth,now,trace,decision,drift");
    for strength in 0..=9 {
        for centre in [0, 4, 5, 6, 7, 8] {
            for radius in 5..=15 {
                let mut x = w.clone();
                drive(&mut x.pair.rule, strength as f64, centre, radius);
                let start = x.energy();
                let work = start - w.energy();
                assert!((work - 18.5 * (strength * strength) as f64).abs() < 1e-9);
                let mut samples = vec![];
                for _ in 0..9 {
                    samples.extend(x.advance(&mut old))
                }
                assert_eq!(samples.len(), 1);
                assert_eq!(samples[0].0, j);
                assert_eq!(samples[0].1.input, contact.input);
                let a = islands(&x.pair.rule);
                let shape = a.shape(j, 8.);
                let ratio = shape.map_or(-1., |v| v.distance / v.width);
                println!("{strength},{centre},{radius},{work},{start},966,{j},{},{},{},{},{ratio},{},{},{},{},{}",a.count,a.left,a.right,lengths(shape),flags(shape.map(|v|previous.changes(v))),mark(contact.input.now),mark(contact.input.trace),contact.input.reply(),x.energy()+x.heat()-start-w.heat());
            }
        }
    }
}

fn difference(a: &World, b: &World, j: usize) -> f64 {
    let d = |x: Motion, y: Motion| (x.q - y.q).abs().max((x.p - y.p).abs());
    let mut err = d(a.pair.rule.sites[j], b.pair.rule.sites[j])
        .max(d(a.pair.eye.sites[j], b.pair.eye.sites[j]));
    for k in 0..4 {
        err = err.max(d(
            a.record.as_ref().unwrap().modes[k].sites[j],
            b.record.as_ref().unwrap().modes[k].sites[j],
        ));
    }
    err
}
pub fn twins() {
    println!("side,sub,branch,birth,site,work,pointwise,local,star,d,w,was_d,was_w,truth,now,trace,decision,drift");
    for left in [false, true] {
        let h = history(left);
        for sub in [1, 2, 4, 8, 16, 32, 64] {
            let mut x = [fork(&h, 0, sub), fork(&h, 1, sub)];
            let j = if left { 323 } else { 381 };
            let start = x[0].energy();
            let work = start - h.world.energy();
            let pointwise = (0..x[0].pair.rule.sites.len())
                .map(|i| (x[0].pair.rule.energy_at(i) - x[1].pair.rule.energy_at(i)).abs())
                .fold(0., f64::max);
            assert_eq!(pointwise, 0.);
            let (mut local, mut star) = (0_f64, 0_f64);
            let mut old = vec![];
            for t in 1..=10 * sub {
                let births = x.each_mut().map(|u| u.advance(&mut old));
                for i in j - 1..=j + 1 {
                    let e = difference(&x[0], &x[1], i);
                    star = star.max(e);
                    if i == j {
                        local = local.max(e)
                    }
                }
                assert_eq!(births[0].len(), births[1].len());
                if !births[0].is_empty() {
                    assert_eq!(births[0][0].1.input, births[1][0].1.input);
                    for (branch, y) in x.iter().enumerate() {
                        let [(site, v)] = births[branch][..] else {
                            panic!()
                        };
                        assert_eq!(j, site);
                        check_site(y, site);
                        let body = islands(&y.pair.rule).shape(j, 8.).unwrap();
                        println!("{},{sub},{branch},{t},{j},{work},{pointwise},{local},{star},{},{},{},{},{},{},{}",if left{"left"}else{"right"},lengths(Some(body)),lengths(Some(h.prior)),flags(Some(h.prior.changes(body))),mark(v.input.now),mark(v.input.trace),v.input.reply(),y.energy()-start+(y.heat()-h.world.heat()));
                    }
                    break;
                }
                assert!(t < 10 * sub);
            }
        }
    }
}
