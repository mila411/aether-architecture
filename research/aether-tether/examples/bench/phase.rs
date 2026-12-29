//! Bench only. Can changing the relative ages produce a positive first
//! stroke absent on *both* unaltered roads? The endpoints never see dates.
use super::{beam, branches, setup, travel, Material, Run, Source, Spring, HIST, MARK};
use std::fmt::Write;

const PILOT: [(f64, f64, f64); 8] = [
    (24., 24., 0.525),
    (36., 16., 0.51),
    (36., 16., 0.525),
    (36., 24., 0.51),
    (48., 16., 0.51),
    (48., 24., 0.51),
    (64., 8., 0.51),
    (64., 8., 0.525),
];
const OFFSETS: [usize; 8] = [4, 16, 32, 48, 64, 88, 112, 136];

fn instrument(i: usize) -> Material {
    let (mass, stiffness, grip) = PILOT[i];
    if i == 0 {
        let d = setup("phase").unwrap();
        let r = d.receiver;
        assert_eq!((r.mass, r.stiffness, r.grip), PILOT[0]);
        return d;
    }
    Material {
        receiver: Spring {
            mass,
            stiffness,
            grip,
        },
        ..setup("cross").unwrap()
    }
}

struct Bench<'a> {
    s: Source<'a>,
    d: Material,
    cells: usize,
    uncut: [Run; 4],
}
impl<'a> Bench<'a> {
    fn new(s: Source<'a>, index: usize) -> Self {
        let d = instrument(index);
        let cells = travel(d, s.rate());
        let uncut = std::array::from_fn(|i| s.make(d, i, 48 * s.rate(), 0));
        for (i, a) in uncut.iter().enumerate() {
            assert!(s.t.side[i] * if i < 2 { -1 } else { 1 } > 0);
            assert_ne!(a.hit, 0);
        }
        Self { s, d, cells, uncut }
    }
    fn age(&self, i: usize, offset: usize) -> usize {
        self.uncut[i].hit + 2 * self.cells + offset * self.s.q
    }
    fn prepare(&self, i: usize, j: usize) -> Run {
        assert!(j <= (self.s.t.next - 1) * self.s.q);
        let mut r = self.s.make(self.d, i, j, 0);
        r.cut = j;
        r
    }
    fn pair(&self, out: &mut String, pass: &str, bare: &Run, late: &Run) {
        let s = &self.s;
        let m = self.d.receiver;
        let edge = if s.end { "end" } else { "start" };
        let prefix = format!(
            "{pass},{},{},{},{},{edge},{},{}",
            m.mass, m.stiffness, m.grip, s.q, bare.cut, late.cut
        );
        // Fail if a recorded cut would have to be skipped. In particular
        // neither recipient can be replaced after an earlier clearance.
        for c in [bare, late] {
            assert!(c.first == 0 && c.a.reading() && c.a.recipient_energy() > 0.);
            assert!(c.a.line_totals()[0] > 0. && c.a.pointer().x.abs() < MARK);
            assert!(c.a.pointer().v != 0. || c.a.pointer().x != 0.);
        }
        let mut a = bare.a.clone();
        let mut b = late.a.clone();
        a.swap_recipient(&mut b).unwrap();
        let balance = a.energy() + b.energy() - bare.a.energy() - late.a.energy();
        assert!(balance.abs() < 1e-15);
        for (i, r, mixed) in [(3, bare, a), (2, late, b)] {
            let unt = &self.uncut[i];
            let first = self.uncut.each_ref().map(|v| v.x);
            let initial = format!(
                "{prefix},{},{:e},{:e},{:e},{:e},{:e},{:e}",
                HIST[i],
                first[0],
                first[1],
                first[2],
                first[3],
                self.uncut[2].max,
                self.uncut[3].max
            );
            assert_eq!(r.a.local(), mixed.local());
            assert_eq!(r.a.line_totals(), mixed.line_totals());
            let delta = r.a.recipient_energy() - mixed.recipient_energy();
            let impulse = m.mass * (r.a.recipient().v - mixed.recipient().v);
            let mut arms = branches(&mixed);
            let mut light = beam();
            let mut original = Run::from(r.a.clone());
            let mut lit = Run::from(mixed);
            let mut dark = Run::from(r.a.clone());
            let mut change = 0;
            let mut peak = 0f64;
            let mut at = [0.; 4];
            for j in r.cut + 1..=48 * s.rate() {
                for c in &mut arms {
                    c.tick(j)
                }
                s.advance(&mut original, i, j, &mut light);
                s.advance(&mut lit, i, j, &mut light);
                dark.tick(j);
                let [both, left, right, base] = arms.each_ref().map(|c| c.a.pointer());
                assert_eq!(both, lit.a.pointer());
                assert_eq!(original.a.pointer(), dark.a.pointer());
                if j <= r.cut + self.cells {
                    assert_eq!(both, original.a.pointer());
                    assert_eq!(both, left);
                    assert_eq!(right, base);
                }
                if both != original.a.pointer() && change == 0 {
                    change = j;
                }
                if arms[0].first == j {
                    at = [both.x, left.x, right.x, base.x];
                }
                peak = peak.max((both.x - left.x - right.x + base.x).abs());
            }
            assert_eq!((original.first, original.x), (unt.first, unt.x));
            let worst = arms
                .iter()
                .chain([&original, &dark, &lit])
                .map(|c| c.error().abs())
                .fold(0f64, f64::max);
            let [both, left, right, base] = arms;
            let [v, x, y, z] = at;
            let events = format!(
                "{change},{},{:e},{},{}",
                both.first, both.x, both.positive, both.negative
            );
            let peaks = format!(
                "{:e},{:e},{:e},{:e},{:e}",
                both.min, both.max, left.max, right.max, base.max
            );
            writeln!(out,
                "{initial},ok,{delta:e},{impulse:e},{balance:e},{events},{peaks},{v:e},{x:e},{y:e},{z:e},{peak:e},{worst:e},{},{},{}",
                left.positive, right.positive, base.positive
            ).unwrap();
        }
    }
}

pub(super) fn collect(s: &Source<'_>, small: bool) -> String {
    let mut out=String::from("pass,mass,k,g,q,edge,bare_tick,late_tick,host,live,once,late,bare,late_high,bare_high,status,energy,impulse,balance,changed,first,x,positive,negative,low,high,pointer,recipient,line,at_full,at_pointer,at_recipient,at_line,nonadd,error,pos_pointer,pos_recipient,pos_line\n");
    if !small {
        for i in 0..PILOT.len() {
            let b = Bench::new(
                Source {
                    t: s.t,
                    q: 4,
                    end: false,
                },
                i,
            );
            let [bare, late] = [3, 2].map(|j| OFFSETS.map(|o| b.prepare(j, b.age(j, o))));
            for a in &bare {
                for z in &late {
                    b.pair(&mut out, "grid", a, z)
                }
            }
        }
    }
    for q in [2, 4, 8, 16, 32] {
        for end in [false, true] {
            if small && (q != 4 || end) {
                continue;
            }
            let b = Bench::new(Source { t: s.t, q, end }, 0);
            let x = b.age(3, 32);
            let y = b.age(2, 136);
            for (pass, i, j) in [("shift", x, y), ("younger", x, x), ("older", y, y)] {
                b.pair(&mut out, pass, &b.prepare(3, i), &b.prepare(2, j));
            }
        }
    }
    out
}
