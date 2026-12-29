use super::{records::Book, trial, MARK};
use aether_felt::{
    bench::{Cut, Window},
    State,
};
use aether_harp::Sum;
use std::fmt::Write;

fn dates(k: usize, a: usize) -> usize {
    if k == 0 {
        a
    } else {
        k
    }
}

pub fn study(book: &mut Book, q: usize, v: f64) {
    let t = trial("shed", "main", q, v);
    let d = t.layout;
    let intact = book.run("shed", "main", t, |_| 1.);
    let w = Window::new(t, &intact).unwrap();
    for cut in Cut::ALL.into_iter().skip(1) {
        book.run("shed", cut.name(), t, |j| w.factor(cut, j));
    }
    book.run("shed", "reverse", trial("shed", "reverse", q, v), |_| 1.);

    let (mut a, mut b) = (t.make().unwrap(), t.make().unwrap());
    let (mut affected, mut changed_c, mut changed_b) = (0, 0, 0);
    let (mut incident, mut last, mut down, mut pos, mut neg) = (0, 0, 0, 0, 0);
    let mut energy = [Sum::default(); 6];
    let mut ends = [(0., 0.); 2];
    let h = 1. / t.rate() as f64;
    let s = d.sites[1];
    let stored = |y: State| {
        (
            s.energy(y),
            0.5 * (s.spring[1] * y.x[1].powi(2) + s.mass[1] * y.v[1].powi(2)),
        )
    };
    let mut frames = Vec::new();
    for j in 1..=3 * w.flight {
        let l = a.step().unwrap();
        let y = a.sites()[1];
        let z = b.intercept(w.factor(Cut::Omit, j)).unwrap();
        if l.incoming[3] != z.incoming[3] {
            affected = dates(affected, j)
        }
        if a.sites()[2] != b.sites()[2] {
            changed_c = dates(changed_c, j)
        }
        if a.sites()[1] != b.sites()[1] {
            changed_b = dates(changed_b, j)
        }
        if j <= w.blank && (l.incoming[1] != 0. || l.incoming[2] != 0.) {
            last = j
        }
        if j == w.peak {
            ends[0] = stored(y)
        }
        if j == w.blank {
            ends[1] = stored(y)
        }
        let f = l.contact[1];
        if w.during(j) {
            incident += usize::from(l.incoming[1] != 0. || l.incoming[2] != 0.);
            down += usize::from(y.v[0] < 0.);
            pos += usize::from(l.sent > 0.);
            neg += usize::from(l.sent < 0.);
            energy[0].add(f.dry);
            energy[1].add(f.slip);
            energy[2].add(f.numerical);
            energy[3].add(h * d.primary[1].z * f.out[0].powi(2));
            energy[4].add(h * d.branch.z * l.sent.powi(2));
            energy[5].add(f.link_work);
        }
        if q == 4 {
            if j <= w.flight {
                frames.push((y, l.incoming, f));
            } else if j <= 2 * w.flight {
                let k = j - w.flight;
                let (u, input, c) = frames[k - 1];
                let hand = a.sites()[2];
                assert_eq!(c.out[1], l.incoming[3]);
                writeln!(book.retreat,"{k},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",u.x[0],u.x[1],u.v[0],u.v[1],input[1],input[2],c.out[0],c.out[1],c.dry,c.slip,c.numerical,c.link_work,l.incoming[3],hand.x[0],hand.x[1]).unwrap();
            }
        }
    }
    let [(e0, p0), (e1, p1)] = ends;
    let [dry, slip, num, back, to, link] = energy.map(Sum::get);
    let error = e0 - e1 - dry - slip - num - back - to;
    // With a matched shoe, sending E costs at least 2E. At C at
    // most half the incident energy can do mechanical work.
    let c = d.sites[2];
    let minimum = 4. * (c.drag[0] * MARK + 0.5 * c.stiffness() * MARK * MARK);
    assert_eq!(incident, 0);
    assert_eq!(down, w.blank - w.peak);
    assert!(error.abs() < 1e-20 && to > p0 && p0 < minimum && minimum < p0 + link);
    assert_eq!(affected, w.peak + 1 + w.flight);
    assert!(changed_c >= affected && (changed_b == 0 || changed_b >= changed_c + w.flight));
    writeln!(book.release,"{q},{},{},{},{incident},{last},{down},{pos},{neg},{e0:e},{e1:e},{p0:e},{p1:e},{link:e},{dry:e},{slip:e},{num:e},{back:e},{to:e},{error:e},{affected},{changed_c},{changed_b},{minimum:e}",w.peak,w.blank,w.flight).unwrap();
}
