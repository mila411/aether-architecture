use aether_wake::{
    history::{bench::*, *},
    lab::AGE,
    *,
};

fn sign(mask: u16, i: usize) -> i32 {
    if mask >> (i % N) & 1 == 1 {
        -1
    } else {
        1
    }
}
fn correlations(mask: u16) -> [i32; N / 2] {
    std::array::from_fn(|j| (0..N).map(|i| sign(mask, i) * sign(mask, i + j + 1)).sum())
}
// Retrospective control for the two-site periodicity of an update.
// A separate match at each parity constrains every two-point average
// available to a linear device equivariant under a shift by two.
fn parity_match(x: u16, y: u16) -> bool {
    (0..2).all(|p| {
        let sum = |m, d: Option<usize>| {
            (p..N)
                .step_by(2)
                .map(|i| sign(m, i) * d.map_or(1, |j| sign(m, i + j)))
                .sum::<i32>()
        };
        sum(x, None) == sum(y, None) && (0..N).all(|j| sum(x, Some(j)) == sum(y, Some(j)))
    })
}
fn equivalent(x: u16, y: u16) -> bool {
    (0..N).any(|offset| {
        let orientation = sign(x, offset) * sign(y, 0);
        [1, N - 1]
            .into_iter()
            .any(|dir| (0..N).all(|i| sign(x, offset + i * dir) == orientation * sign(y, i)))
    })
}

struct Trial {
    a: Worker,
    b: Worker,
    opt: Eye,
}
impl Trial {
    fn run(&self, mask: u16) -> (Worker, Future) {
        let mut src = self.a.clone();
        let beam = broadcast(&mut src, mask, FRAME);
        let w = read_into(self.b.clone(), &beam, self.opt, |_, _, _| {});
        assert_eq!(w.observed.incident, FRAME as f64 * BEAM);
        let record = future(w.clone(), self.opt.law, false, JOB_PRICE, |_, _, _, _| {});
        (w, record)
    }
}

fn search(print: bool, parity: bool) -> (usize, u16, u16) {
    let trial = Trial {
        a: old(histories()[0]),
        b: Worker::new(),
        opt: Eye::default(),
    };
    let mut all = vec![];
    for mask in (0..1u16 << N).step_by(2) {
        let (w, f) = trial.run(mask);
        let a = correlations(mask);
        if print {
            let [a1, a2, a3, a4, a5, a6] = a;
            println!("{mask:012b},{},{a1},{a2},{a3},{a4},{a5},{a6},{},{:.12e},{:.12e},{},{},{:.12e},{:.5e}",mask.count_ones(),w.book==trial.a.book,w.motion.energy(),w.motion.common(),f.fresh,f.returns,f.light,w.check().max(f.error));
        }
        all.push((mask, a, f.fresh));
    }
    let mut best = (0, 0, 0);
    for (i, &(x, c, u)) in all.iter().enumerate() {
        for &(y, d, v) in &all[i + 1..] {
            if u.abs_diff(v) > best.0
                && x.count_ones() == y.count_ones()
                && c == d
                && !equivalent(x, y)
                && (!parity || parity_match(x, y))
            {
                best = (u.abs_diff(v), x, y);
            }
        }
    }
    best
}

pub fn plates() {
    println!("mask,reversed,a1,a2,a3,a4,a5,a6,exact,motion,common,grants,returns,radiation,error");
    search(true, false);
}
pub fn twins() {
    println!("pair,case,history,mask,age,exact,motion,common,eye,grants,returns,radiation,withdrawn,left,error");
    for (pair, parity) in [("all", false), ("parity", true)] {
        let (gap, x, y) = search(false, parity);
        assert!(gap > 0);
        compare(pair, x, y);
    }
}
fn compare(pair: &str, x: u16, y: u16) {
    let law = Law::default();
    for (case, timing, age) in [
        ("live", law, AGE),
        (
            "reverse",
            Law {
                reverse: true,
                ..law
            },
            AGE,
        ),
        ("earlier", law, AGE - 1),
        ("later", law, AGE + 1),
        ("linear", Law::linear(), AGE),
    ] {
        for (n, row) in histories().into_iter().enumerate() {
            let trial = Trial {
                a: old(row),
                b: Worker::prepared(age),
                opt: Eye {
                    law: timing,
                    ..Eye::default()
                },
            };
            for mask in [x, y] {
                let (w, f) = trial.run(mask);
                let withdrawn = w.motion.energy() - f.light - f.end;
                println!("{pair},{case},{n},{mask:012b},{age},{},{:.12e},{:.12e},{:.12e},{},{},{:.12e},{withdrawn:.12e},{:.12e},{:.5e}",w.book==trial.a.book,w.motion.energy(),w.motion.common(),w.observed.eye,f.fresh,f.returns,f.light,f.end,w.check().max(f.error));
            }
        }
    }
}
