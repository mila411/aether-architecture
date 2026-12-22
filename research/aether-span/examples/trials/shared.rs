use super::*;
use aether_span::shared::*;
use std::f64::consts::PI;

fn test(first: usize, other: usize, reflect: bool, flip: bool, independent: bool) {
    let grid = holdout();
    let x = grid[first];
    let mut y = grid[other];
    if reflect {
        y.skew *= -1.;
        y.eye.bias *= -1.;
    }
    let a = x.world();
    let b = y.world();
    assert_eq!(a.pair.rule, b.pair.rule);
    let mut eye = b.pair.eye;
    if flip {
        for v in &mut eye.sites {
            v.p *= -1.;
            v.q *= -1.;
        }
    }
    let mut z = Instrument::new(a.pair, eye, a.record.unwrap(), independent);
    let start = z.energy();
    let mut n = 0;
    let mut old = None;
    let (mut run, mut gap) = (0, 0);
    let mut paid = 0.;
    let tag = format!(
        "{first},{other},{},{},{},{start}",
        yes(reflect),
        yes(flip),
        yes(independent)
    );
    for t in 1..=x.steps {
        if n > 0 && z.clear() {
            run += 1;
            gap = gap.max(run)
        } else {
            run = 0;
        }
        let e = z.advance();
        if e.is_empty() {
            continue;
        }
        n += 1;
        let rule = islands(z.ruler());
        let eyes = z.eyes().map(islands);
        let mut span = -1.;
        let target = if let [p, q] = e[..] {
            let valid = p.end == 0
                && q.end == 1
                && [p, q]
                    .iter()
                    .zip(eyes)
                    .all(|(v, g)| g.count == 1 && !g.tied && g.peak < 3. * PI && g.at == v.site);
            if valid {
                span = p.site.abs_diff(q.site) as f64 / x.root;
                rule.shape(p.site, x.root)
                    .filter(|_| span > 0.)
                    .map(|s| Shape {
                        distance: span,
                        ..s
                    })
            } else {
                None
            }
        } else {
            None
        };
        let truth = flags(old.zip(target).map(|(u, v): (Shape, Shape)| u.changes(v)));
        old = target;
        paid += e.iter().map(|v| v.contact.paid).sum::<f64>();
        let stored = z.energy();
        let heat = z.heat();
        let residual = stored + heat - start;
        for v in &e {
            let c = v.contact;
            let fresh = c.input.now.and_then(Mark::diameter);
            let echo = c.input.trace.and_then(Mark::diameter);
            let decision = flags(echo.zip(fresh).map(|(a, b)| a.changes(b)));
            println!("{tag},{n},{t},{gap},{},{},{},{},{},{},{span},{},{},{},{},{},{truth},{decision},{},{paid},{},{},{stored},{heat},{residual}", e.len(),v.end,v.site,rule.count,eyes[0].count,eyes[1].count,lengths(target),mark(c.input.now),mark(c.input.trace),lengths(fresh),lengths(echo),c.paid,c.echo.reference,c.echo.scatter);
        }
        gap = 0;
    }
    assert!(n > 0);
}
pub fn sweep() {
    println!("id,other,reflect,flip,separate,start,event,step,longest,hits,end,site,n_rule,n_a,n_b,span,d,w,now,trace,read_d,read_w,past_d,past_w,truth,decision,debit,paid,reference,scatter,energy,heat,drift");
    for flip in [false, true] {
        for i in (1..72).step_by(2) {
            test(i, i, true, flip, false);
        }
    }
    for separate in [true, false] {
        for reflect in [true, false] {
            test(3, 9, reflect, false, separate)
        }
    }
}
