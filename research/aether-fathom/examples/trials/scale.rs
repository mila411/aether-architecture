use super::*;
use aether_fathom::lamp::*;

pub fn calibration() {
    println!("lane,work,offset,delay,site,count,step,sign,rate,gradient,second,second_sign,peak");
    let l = Law::new(0.1);
    let mut lane = 0;
    for budget in [7., 7.5] {
        for offset in [1.5, 2., 2.5] {
            for delay in [1., 1.5, 2.] {
                let src = Source::new(budget, offset, delay);
                let (mut a, start, _) = src.start(l, 1120);
                let mut all = vec![vec![]; 81];
                let mut peaks = vec![0_f64; 81];
                let mut prior = vec![Sample::default(); 81];
                for t in start..=ticks(l, 100.) {
                    for (i, events) in all.iter_mut().enumerate() {
                        let s = Sample::at(&a, a.origin() + i + 70);
                        peaks[i] = peaks[i].max(s.q.abs());
                        if s.entered(prior[i]) {
                            events.push((t, s.threshold(prior[i])))
                        }
                        prior[i] = s;
                    }
                    a.step();
                }
                for (i, events) in all.iter().enumerate() {
                    let hit = |k: usize| {
                        events.get(k).map_or((-1, 0, 0., 0.), |(t, v)| {
                            (*t as i64, v.q.signum() as i32, v.rate, v.difference / l.h)
                        })
                    };
                    let (t, s, p, d) = hit(0);
                    let (b, r, _, _) = hit(1);
                    println!(
                        "{lane},{budget},{offset},{delay},{},{},{t},{s},{p},{d},{b},{r},{}",
                        i + 70,
                        events.len(),
                        peaks[i]
                    );
                }
                lane += 1;
            }
        }
    }
}
