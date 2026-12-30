#![forbid(unsafe_code)]
//! Compare every update. Distinguish the internal receiver from its two
//! separate input strands, which would require two more measurements.
#[path = "book/files.rs"]
mod files;
use aether_lamella::{
    bench::Trial,
    cases::{prepare, CASES},
    world::World,
    Launch, MARK, MESHES,
};
use std::fmt::Write;

fn band(x: f64) -> i8 {
    if x >= MARK {
        1
    } else if x <= -MARK {
        -1
    } else {
        0
    }
}

#[derive(Default)]
struct Count {
    state: usize,
    cost: usize,
    difference: usize,
    incoming: usize,
    hands: usize,
    first: usize,
    peak: f64,
}
#[derive(Default)]
struct Past {
    sign: [i8; 2],
    loss: [usize; 2],
    back: [usize; 2],
    peak: f64,
}
impl Past {
    fn add(&mut self, i: usize, w: &World) {
        for (k, c) in w.surfaces()[..2].iter().enumerate() {
            let b = band(c.y[0]);
            if self.sign[k] == 0 {
                self.sign[k] = b
            } else if b == 0 && self.loss[k] == 0 {
                self.loss[k] = i
            } else if self.loss[k] > 0 && self.back[k] == 0 && b == self.sign[k] {
                self.back[k] = i
            }
        }
        self.peak = self.peak.max(w.receiver().permanent().abs());
    }
}

fn compare(s: &mut String, case: &str, q: usize, kind: &str, l: Launch) {
    let (left, right, mode) = match kind {
        "mirror" => ("mixed", "reverse", "swap"),
        "common" => ("equal", "still", "normal"),
        "exchange" => ("mixed", "mixed", "swap"),
        "unequal" => ("equal", "equal", "skew"),
        _ => unreachable!(),
    };
    let make = |t: Trial| World::new(t.setup, t.q, t.past.speeds(l)).unwrap();
    let mut a = make(prepare(case, q, left, "normal").unwrap());
    let mut b = make(prepare(case, q, right, mode).unwrap());
    let mut n = Count::default();
    let mut m = [Past::default(), Past::default()];
    let until = 32 * 64 * q;
    for i in 1..=until {
        let x = a.advance().unwrap().echo;
        let y = b.advance().unwrap().echo;
        let p = a.receiver();
        let r = b.receiver();
        n.incoming += usize::from(x.from[..2] != y.from[..2]);
        n.difference += usize::from(x.from[0] - x.from[1] != y.from[0] - y.from[1]);
        n.cost +=
            usize::from([x.work, x.viscous, x.heat, x.loss] != [y.work, y.viscous, y.heat, y.loss]);
        n.hands +=
            usize::from((0..2).any(|k| band(a.surfaces()[k].y[0]) != band(b.surfaces()[k].y[0])));
        if p != r {
            n.state += 1;
            if n.first == 0 {
                n.first = i
            }
        }
        n.peak = n.peak.max((p.permanent() - r.permanent()).abs());
        m[0].add(i, &a);
        m[1].add(i, &b);
    }
    write!(
        s,
        "{case},{q},{kind},{until},{},{},{},{},{},{},{:e}",
        n.incoming,
        n.difference,
        n.state,
        n.first,
        n.cost,
        n.hands,
        n.peak / MARK
    )
    .unwrap();
    for v in m {
        write!(
            s,
            ",{},{},{},{},{},{},{:e}",
            v.sign[0],
            v.sign[1],
            v.loss[0],
            v.loss[1],
            v.back[0],
            v.back[1],
            v.peak / MARK
        )
        .unwrap();
    }
    s.push('\n');
}

fn main() {
    let (dir, sample) = files::output();
    let l = Launch::prepare().unwrap();
    let mut s=String::from("case,q,kind,until,inputs,difference,state,first,cost,hands,gap,a0_sign,a1_sign,a0_loss,a1_loss,a0_back,a1_back,a_peak,b0_sign,b1_sign,b0_loss,b1_loss,b0_back,b1_back,b_peak\n");
    for c in CASES {
        for q in MESHES {
            if sample && !(c == "soft" && q == 16) {
                continue;
            }
            for kind in ["mirror", "common", "exchange", "unequal"] {
                compare(&mut s, c, q, kind, l);
            }
        }
    }
    files::save(&dir, "mirror", s);
}
