//! Compare physical trajectories after every application and audit record
//! has been thrown away. No ledger or handle to the sender in this function.
use aether_wake::{
    history::{bench::*, *},
    *,
};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Bill {
    grants: usize,
    first: usize,
    last: usize,
    returns: usize,
    radiation: f64,
    withdrawn: f64,
    coherent: f64,
    remaining: f64,
    error: f64,
}
fn ask(
    mut line: Line,
    price: f64,
    cadence: usize,
    mut each: impl FnMut(usize, Line, f64, f64, f64),
) -> Bill {
    let mut b = Bill::default();
    let initial = line.energy();
    for n in 1..=FUTURE {
        let mut light = 0.;
        for _ in 0..cadence {
            light += line.step(Law::default()).energy();
        }
        let (fee, spent) = plate(&mut line, JOB_TAP);
        if fee >= price {
            if b.first == 0 {
                b.first = n;
            } else if b.last + 1 < n {
                b.returns += 1;
            }
            b.grants += 1;
            b.last = n;
        }
        b.radiation += light;
        b.withdrawn += spent;
        b.coherent += fee;
        b.remaining = line.energy();
        b.error = b
            .error
            .max((initial - b.radiation - b.withdrawn - b.remaining).abs());
        assert!(b.error < 1e-9);
        each(n, line, light, spent, fee);
    }
    b
}

fn examine(light: &Channel) -> [(&'static str, Line, f64); 8] {
    let eye = Eye::default();
    let mut path = Vec::new();
    let b = read(light, eye, |_, _, w| path.push(w.motion));
    let paid = b.motion;
    let sham = read(
        light,
        Eye {
            price: 1000.,
            ..eye
        },
        |t, x, w| {
            assert_eq!(path[t - 1], w.motion);
            assert_eq!(x.symbol, 0);
        },
    );
    assert_ne!(b.book, sham.book);
    assert_eq!(sham.book, Ledger::default());
    assert_eq!(b.observed.eye, sham.observed.eye);
    let blind = read(
        light,
        Eye {
            enabled: false,
            ..eye
        },
        |_, _, _| {},
    );
    // Late attenuation matches the product of fractional retentions,
    // not necessarily the absolute energy drawn during a live reading.
    let mut late = blind.motion;
    let fee = plate(&mut late, 1. - (1. - EYE_TAP).powi(FRAME as i32)).1;
    let target = paid.energy().min(blind.motion.energy());
    let same = |mut line: Line| {
        let fraction = 1. - target / line.energy();
        let extra = plate(&mut line, fraction).1;
        assert!((line.energy() - target).abs() < 1e-11);
        (line, extra)
    };
    let (p, p_dump) = same(paid);
    let (u, u_dump) = same(blind.motion);
    let align = |w: Line| Ring([X * (w.energy() / N as f64).sqrt(); N]);
    let mut l = paid;
    let mut r = sham.motion;
    let mut replies = b;
    for n in 0..FUTURE {
        let a = l.step(eye.law);
        let c = r.step(eye.law);
        assert_eq!((a.bonds, a.leak), (c.bonds, c.leak));
        replies.advance(eye.law);
        let y = replies.offer(
            Entry {
                key: 4 + n as u8,
                value: 6,
            },
            JOB_PRICE,
        );
        let z = plate(&mut l, JOB_TAP);
        assert_eq!(plate(&mut r, JOB_TAP), z);
        assert_eq!(l, replies.motion);
        assert_eq!(z.0 >= JOB_PRICE, y.action == Effect::New);
    }
    replies.check();
    [
        ("paid", paid, 0.),
        ("dump", sham.motion, 0.),
        ("blind", blind.motion, 0.),
        ("late", late, fee),
        ("matched_paid", p, p_dump),
        ("matched_blind", u, u_dump),
        ("aligned_paid", align(paid), 0.),
        ("aligned_blind", align(blind.motion), 0.),
    ]
}

pub fn withdrawals() {
    println!("history,case,extra,motion,common,grants,first,last,returns,radiation,withdrawn,coherent,left,error");
    for (i, input) in histories().into_iter().enumerate() {
        let light = broadcast(&mut old(input), LAST, FRAME);
        for (name, line, extra) in examine(&light) {
            let b = ask(line, JOB_PRICE, 1, |_, _, _, _, _| {});
            println!("{i},{name},{extra:.12e},{:.12e},{:.12e},{},{},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",line.energy(),line.common(),b.grants,b.first,b.last,b.returns,b.radiation,b.withdrawn,b.coherent,b.remaining,b.error);
        }
    }
}
pub fn suffix() {
    println!("history,case,job,motion,common,bonds,spent,fee,pass");
    let rows = histories();
    for i in [25, 37] {
        let light = broadcast(&mut old(rows[i]), LAST, FRAME);
        for (name, line, _) in examine(&light) {
            ask(line, JOB_PRICE, 1, |t, w, f, s, y| {
                println!(
                    "{i},{name},{t},{:.12e},{:.12e},{f:.12e},{s:.12e},{y:.12e},{}",
                    w.energy(),
                    w.common(),
                    y >= JOB_PRICE
                );
            });
        }
    }
}

pub fn prices() {
    println!("case,history,mask,coupling,reading,gate,job,cadence,symbols,exact,eye,motion,common,grants,first,last,returns,radiation,withdrawn,coherent,left,error");
    let eye = Eye::default();
    let cases = [
        ("reference", LAST, eye, JOB_PRICE, 1),
        (
            "no_fee",
            LAST,
            Eye {
                fraction: 0.,
                price: 0.,
                ..eye
            },
            JOB_PRICE,
            1,
        ),
        (
            "too_little",
            LAST,
            Eye {
                fraction: 1. / 65536.,
                ..eye
            },
            JOB_PRICE,
            1,
        ),
        (
            "eighth",
            LAST,
            Eye {
                fraction: EYE_TAP / 8.,
                ..eye
            },
            JOB_PRICE,
            1,
        ),
        (
            "fourfold",
            LAST,
            Eye {
                fraction: EYE_TAP * 4.,
                ..eye
            },
            JOB_PRICE,
            1,
        ),
        (
            "sealed",
            LAST,
            Eye {
                coupling: 0.,
                ..eye
            },
            JOB_PRICE,
            1,
        ),
        (
            "faint",
            LAST,
            Eye {
                coupling: 2f64.powi(-40),
                ..eye
            },
            JOB_PRICE,
            1,
        ),
        (
            "strong",
            LAST,
            Eye {
                coupling: 2f64.powi(-10),
                ..eye
            },
            JOB_PRICE,
            1,
        ),
        ("cheap", LAST, eye, JOB_PRICE / 4., 1),
        ("costly", LAST, eye, JOB_PRICE * 4., 1),
        ("two", LAST, eye, JOB_PRICE, 2),
        ("eight", LAST, eye, JOB_PRICE, 8),
        ("flat_eight", 0, eye, JOB_PRICE, 8),
        ("stripe_eight", 0xaaa, eye, JOB_PRICE, 8),
        ("next_pixel", 2, eye, JOB_PRICE, 1),
        ("neighbours", LAST | 2, eye, JOB_PRICE, 1),
        ("far", 64, eye, JOB_PRICE, 1),
    ];
    for (name, mask, opt, job, gap) in cases {
        for (i, input) in histories().into_iter().enumerate() {
            let mut a = old(input);
            let light = broadcast(&mut a, mask, FRAME);
            let mut symbols = 0;
            let w = read(&light, opt, |_, y, _| symbols += usize::from(y.symbol != 0));
            let b = ask(w.motion, job, gap, |_, _, _, _, _| {});
            println!("{name},{i},{mask},{:.12e},{:.12e},{:.12e},{job:.12e},{gap},{symbols},{},{:.12e},{:.12e},{:.12e},{},{},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",opt.coupling,opt.fraction,opt.price,w.book==a.book,w.observed.eye,w.motion.energy(),w.motion.common(),b.grants,b.first,b.last,b.returns,b.radiation,b.withdrawn,b.coherent,b.remaining,b.error.max(w.check()));
        }
    }
}
