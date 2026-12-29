use super::{records::Book, setup, trial, write};
use aether_felt::{
    bench::{Trial, HORIZON},
    setups::returned,
    Felt, State,
};
use aether_harp::Sum;
use std::{fmt::Write, path::Path};

fn error(a: State, b: State) -> f64 {
    [0, 1]
        .into_iter()
        .flat_map(|i| [(a.x[i] - b.x[i]).abs(), (a.v[i] - b.v[i]).abs()])
        .fold(0., f64::max)
}

pub fn replay(book: &mut Book, q: usize, v: f64) {
    let t = trial("echo", "main", q, v);
    let length = t.layout.branch_ticks(t.rate());
    let mut pulse = Vec::with_capacity(length);
    let mut f = t.make().unwrap();
    let mut first = 0;
    let mut last = 0;
    let mut mx = 0f64;
    let mut flux = Sum::default();
    let mut z0 = 0;
    let mut z1 = 0;
    let mut matched = Trial::new(returned(1, 8.).unwrap(), q, v).make().unwrap();
    let mut plain = trial("hold", "main", q, v).make().unwrap();
    let (mut fire, mut arrive, mut moved) = (0, 0, 0);
    let mut same = 0f64;
    let mut past = vec![];
    let mut sent = vec![0f64; 8 * q];
    for j in 1..=HORIZON * t.rate() {
        let step = f.step().unwrap();
        matched.step().unwrap();
        plain.step().unwrap();
        for (u, w) in matched.sites().into_iter().zip(plain.sites()) {
            same = same.max(error(u, w));
        }
        let a = step.incoming[2];
        if a != 0. {
            if first == 0 {
                first = j
            }
            last = j;
            mx = mx.max(a.abs());
            flux.add(t.layout.branch.z * a * a / t.rate() as f64)
        }
        if j <= length {
            pulse.push(a)
        }
        if fire == 0 && step.sent != 0. {
            fire = j
        }
        if arrive == 0 && step.incoming[3] != 0. {
            arrive = j
        }
        if f.sites()[2] != State::default() {
            moved += 1
        }
        let n = sent.len();
        let prior = sent[j % n];
        assert!((a - (31. / 33.) * prior).abs() < 1e-18);
        sent[j % n] = step.sent;
        let y = f.sites()[1];
        if plain.sites()[1] != y {
            if z0 == 0 {
                z0 = j
            }
            z1 = j;
        }
        past.push(y);
        if j % t.rate() == 0 && f.fixed() && plain.fixed() && matched.fixed() {
            break;
        }
    }
    let d = setup("hold").unwrap();
    let mut alone = Felt::replay(d, t.rate(), 0., &pulse).unwrap();
    let mut copy = Felt::replay(d, t.rate(), v, &pulse).unwrap();
    let mut cost = Sum::default();
    let mut active = 0;
    let mut delta = 0f64;
    for y in past {
        let b = alone.step().unwrap();
        cost.add(b.heat());
        if alone.sites() != [State::default(); 3] {
            active += 1
        }
        copy.step().unwrap();
        delta = delta.max(error(y, copy.sites()[1]));
    }
    let ratio = mx * d.branch.z / d.sites[1].drag[1];
    let heat = cost.get();
    let e = flux.get();
    assert!(ratio < 1. && e > 0. && last <= length && active == 0);
    assert!(alone.fixed() && f.fixed() && plain.fixed() && copy.fixed());
    assert!(delta == 0. && same == 0. && (heat - e).abs() < 1e-21);
    assert_eq!(first, fire + 8 * q);
    writeln!(book.replay,"{q},{first},{last},{ratio:e},{e:e},{fire},{arrive},{z0},{z1},{moved},{active},{heat:e},{},{same:e},{delta:e},{:e},{}",usize::from(alone.fixed()),copy.sites()[1].x[0],usize::from(copy.fixed())).unwrap();
}

pub fn sweep(dir: &Path, v: f64) {
    let mut out = String::from(
        "q,first,z,r,first_wave,force_ratio,flux,B,peak,blank,last_move,C,fixed,field,error\n",
    );
    for q in [4, 32] {
        for k in 1..=6 {
            let mut tips = vec![0.25, 0.5, 1., 2., 4., 8., 16., 24.];
            for r in [-0.75, 0.5, 0.625, 0.75, 0.875, 0.94] {
                tips.push(8. * (1. - r) / (1. + r))
            }
            for z in tips {
                let t = Trial::new(returned(k, z).unwrap(), q, v);
                let r = (8. - z) / (8. + z);
                let mut mx = 0f64;
                let mut e = Sum::default();
                let mut first = 0;
                let b = t
                    .observe(
                        |_| 1.,
                        |j, _, p| {
                            let a = p.incoming[2];
                            if first == 0 && a != 0. {
                                first = j
                            }
                            mx = mx.max(a.abs() * 8. / t.layout.sites[1].drag[1]);
                            e.add(a * a * 8. / t.rate() as f64)
                        },
                    )
                    .unwrap();
                writeln!(
                    out,
                    "{q},{k},{z:e},{r:e},{first},{mx:e},{:e},{:e},{:e},{},{},{:e},{},{:e},{:e}",
                    e.get(),
                    b.end[1].x[0],
                    b.marks[1].high,
                    b.marks[1].leave,
                    b.marks[1].active,
                    b.end[2].x[0],
                    b.fixed,
                    b.field,
                    b.residual
                )
                .unwrap();
            }
        }
    }
    write(dir, "return", out);
}
