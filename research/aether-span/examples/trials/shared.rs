use super::*;
use std::f64::consts::PI;

fn test(
    first: usize,
    other: usize,
    reflect: bool,
    flip: bool,
    independent: bool,
    res: Option<(f64, f64)>,
) {
    let grid = holdout();
    let mut x = grid[first];
    let mut y = grid[other];
    let extra = if let Some((root, dt)) = res {
        if first != other {
            x.steps = if root > 32. { 48 } else { 240 };
        }
        x = x.resample(root, dt);
        y = y.resample(root, dt);
        format!("{root},{dt},")
    } else {
        String::new()
    };
    let mut z = x.paired(y, reflect, flip, independent);
    let start = z.energy();
    let mut n = 0;
    let mut old = None;
    let (mut run, mut gap) = (0, 0);
    let mut paid = 0.;
    let tag = format!(
        "{extra}{first},{other},{},{},{},{start}",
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
const HEADER:&str="id,other,reflect,flip,separate,start,event,step,longest,hits,end,site,n_rule,n_a,n_b,span,d,w,now,trace,read_d,read_w,past_d,past_w,truth,decision,debit,paid,reference,scatter,energy,heat,drift";
pub fn sweep() {
    println!("{HEADER}");
    for flip in [false, true] {
        for i in (1..72).step_by(2) {
            test(i, i, true, flip, false, None);
        }
    }
    for separate in [true, false] {
        for reflect in [true, false] {
            test(3, 9, reflect, false, separate, None)
        }
    }
}

pub fn refine() {
    println!("root,dt,{HEADER}");
    for (root, steps) in [
        (4., 16.),
        (8., 32.),
        (8., 64.),
        (8., 128.),
        (8., 256.),
        (8., 512.),
        (16., 64.),
        (32., 128.),
        (64., 256.),
        (128., 512.),
    ] {
        let res = Some((root, 1. / steps));
        for reflect in [true, false] {
            test(3, 9, reflect, false, false, res);
        }
        if steps <= 128. {
            for id in [3, 71] {
                test(id, id, true, false, false, res)
            }
        }
    }
}
