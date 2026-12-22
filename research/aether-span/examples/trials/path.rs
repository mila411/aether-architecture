use super::*;
pub fn record() {
    println!("id,step,rule,eye,r_min,r_max,b_min,b_max,r_peak,b_peak,r_site,b_site,blank,margin,speed_r,speed_b,k_rule,k_eye,motion,heat,paid,drift,hottest");
    let sets = holdout();
    for id in [3, 39, 63, 71] {
        let w = sets[id];
        let mut x = w.world();
        let initial = x.energy();
        let mut old = vec![];
        let mut paid = 0.;
        for t in 0..=w.steps {
            let a = islands(&x.pair.rule);
            let b = islands(&x.pair.eye);
            let clear = x.pair.margin();
            let moving = |l: &Line| l.sites.iter().map(|v| v.p.abs()).fold(0., f64::max);
            let stored = x.record.as_ref().unwrap().energy();
            let energies: Vec<_> = (0..x.pair.rule.sites.len())
                .map(|i| x.pair.rule.energy_at(i) + x.pair.eye.energy_at(i))
                .collect();
            let tot = energies.iter().sum::<f64>();
            let radius = 24;
            let mut window = energies[..=2 * radius].iter().sum::<f64>();
            let mut hottest = window;
            for i in 2 * radius + 1..energies.len() {
                window += energies[i] - energies[i - 2 * radius - 1];
                hottest = hottest.max(window)
            }
            println!("{id},{t},{},{},{},{},{},{},{},{},{},{},{},{clear},{},{},{},{},{stored},{},{paid},{},{}",a.count,b.count,a.left,a.right,b.left,b.right,a.peak,b.peak,a.at,b.at,yes(t<w.steps && clear>0.),moving(&x.pair.rule),moving(&x.pair.eye),x.pair.rule.energy(),x.pair.eye.energy(),x.heat(),x.energy()+x.heat()-initial,hottest/tot);
            if t < w.steps {
                for (_, ev) in x.advance(&mut old) {
                    paid += ev.paid
                }
            }
        }
    }
}
