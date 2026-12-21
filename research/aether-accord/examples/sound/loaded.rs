use super::*;
use aether_accord::{eye::compare, service::Mode};
use aether_vigil::{
    circulation::ROUTE,
    lab::packet,
    optics::TOLL,
    returning::{CROSS, DELAY},
};
use std::f64::consts::FRAC_1_SQRT_2 as S;

#[derive(Clone, Copy, PartialEq)]
enum Pickoff {
    Before,
    After,
    Factored,
}

struct Meter {
    body: Witness,
    sample: Section,
    outside: Section,
    lines: [Guide; 2],
    sides: [Guide; 2],
    wire: Wiring,
    pickoff: Pickoff,
    mode: Mode,
}

impl Meter {
    fn energy(&self) -> f64 {
        self.body.motion.energy()
            + self.sample.energy()
            + self.outside.energy()
            + self
                .lines
                .iter()
                .chain(&self.sides)
                .map(Guide::energy)
                .sum::<f64>()
    }
    fn encounter(&mut self, fresh: Ray) -> (bool, f64, f64) {
        let inner = self.sample.pass(self.lines[0].exit(), self.sides[0].exit());
        let outer = self
            .outside
            .pass(self.lines[1].exit(), self.sides[1].exit());
        let mut waste = inner.loss() + outer.loss();
        let reference = if self.mode == Mode::Late {
            waste += 0.5 * inner.through.energy();
            inner.through * S
        } else {
            inner.through
        };
        // Both layouts deliver the same three amplitudes to the eye for
        // given path outputs. At the earlier junction another half of
        // the outer tap and half of the arriving drive go to dumps.
        let (mouth, tap) = if self.pickoff == Pickoff::Before {
            // Standardize the order of evaluation between positions.
            // Factored below retains the literal two split operations.
            let (m, d) = outer.through.mix(fresh, 0.5);
            waste += 0.5 * d.energy() + 0.5 * fresh.energy() + 0.25 * outer.through.energy();
            (m * S, outer.through * S * S)
        } else if self.pickoff == Pickoff::Factored {
            let (m, d) = (outer.through * S).mix(fresh * S, 0.5);
            waste += d.energy() + 0.5 * fresh.energy() + 0.25 * outer.through.energy();
            (m, outer.through * 0.5)
        } else {
            let (m, d) = outer.through.mix(fresh, 0.5);
            waste += d.energy();
            (m * S, m * S)
        };
        let (side, lost) = self.wire.route([reference * S, tap]);
        waste += lost;
        for (g, x) in self.sides.iter_mut().zip(side) {
            g.advance(x);
        }
        let v = compare(&mut self.body, reference * S, mouth);
        let (a, b) = DARK.mix(v.body.report, 0.5);
        let (sent, routed) = DARK.mix(a, 0.5);
        let (c, u) = DARK.mix(b, 0.5);
        let (kept, d) = if self.mode == Mode::Early {
            DARK.mix(c, 0.5)
        } else {
            (c, DARK)
        };
        self.lines[0].advance(kept);
        self.lines[1].advance(sent);
        waste += routed.energy() + u.energy() + d.energy() + v.loss();
        (v.effect(), waste, power(side))
    }
}

#[derive(Clone, Copy)]
struct Setting {
    mode: Mode,
    wire: Wiring,
    flight: usize,
    pickoff: Pickoff,
    period: usize,
    gap: usize,
    scale: f64,
}
#[derive(Default)]
struct ResultRow {
    flags: Vec<bool>,
    extra: usize,
    missed: usize,
    tail: usize,
    peak: f64,
    last: f64,
    offered: usize,
    feedback: f64,
    error: f64,
    retained: f64,
    cost: f64,
    exit: f64,
}

fn exercise(s: Setting, peer: bool) -> ResultRow {
    let mut a = Meter {
        body: Witness::default(),
        sample: Section::default(),
        outside: Section::default(),
        lines: std::array::from_fn(|_| Guide::new(ROUTE)),
        sides: std::array::from_fn(|_| Guide::new(s.flight)),
        wire: s.wire,
        pickoff: s.pickoff,
        mode: s.mode,
    };
    let mut b = Witness::default();
    let mut across = Guide::new(CROSS);
    let mut book = Audit::default();
    let mut r = ResultRow::default();
    for j in 1..=1280 {
        let was = a.energy() + b.motion.energy() + across.energy();
        let x = if j <= 1024 {
            packet((j - 1) % s.period + 1, 1, s.gap, H, V) * (4. * s.scale)
        } else {
            DARK
        };
        let source = if peer {
            packet(j, DELAY + 1, s.gap, H, V) * (4. * s.scale)
        } else {
            DARK
        };
        let mut y = source;
        let mut spent = 0.;
        for _ in 0..4 {
            y = y * S;
            spent += y.energy();
        }
        let o = b.contact(y);
        let foreign = across.advance(o.report * S);
        spent += o.dump.energy() + o.reflection.energy() + 0.5 * o.report.energy();
        let (fresh, spare) = x.mix(foreign, 0.5);
        let (hit, waste, sent) = a.encounter(fresh);
        spent += spare.energy() + waste;
        r.retained = a.energy() + b.motion.energy() + across.energy();
        book.book(was, x.energy() + source.energy(), r.retained, spent);
        r.flags.push(hit);
        let extra = hit && x == DARK && foreign == DARK;
        let sufficient = x == DARK && foreign.energy() / 32. >= TOLL;
        r.extra += extra as usize;
        r.offered += sufficient as usize;
        r.missed += (!hit && sufficient) as usize;
        r.tail += (j > 1024 && extra) as usize;
        r.feedback += sent;
        r.last = a.outside.q - a.sample.q;
        r.peak = r.peak.max(r.last.abs());
    }
    r.error = book.peak;
    r.cost = book.input;
    r.exit = book.exit;
    r
}
pub fn repair() {
    println!("mode,tap,wire,flight,period,gap,scale,peer,actions,unsupported,tail,offered,missed,changes,peak_gap,final_gap,feedback,input,exit,stored,error");
    for mode in [Mode::Early, Mode::Late] {
        for pickoff in [Pickoff::After, Pickoff::Before, Pickoff::Factored] {
            for wire in [Wiring::Cross, Wiring::Cut, Wiring::Equal] {
                for flight in [2, 13] {
                    for period in [8, 16] {
                        for gap in [1, 4] {
                            for scale in [1., 2., 4., 8., 12., 16.] {
                                let s = Setting {
                                    mode,
                                    wire,
                                    flight,
                                    pickoff,
                                    period,
                                    gap,
                                    scale,
                                };
                                let quiet = exercise(s, false);
                                let live = exercise(s, true);
                                if pickoff == Pickoff::Before && wire == Wiring::Cut {
                                    let after = Setting {
                                        pickoff: Pickoff::After,
                                        ..s
                                    };
                                    for (r, lit) in [(&quiet, false), (&live, true)] {
                                        let other = exercise(after, lit);
                                        assert_eq!(r.flags, other.flags);
                                        assert_eq!((r.peak, r.last), (other.peak, other.last));
                                    }
                                }
                                let changes = quiet
                                    .flags
                                    .iter()
                                    .zip(&live.flags)
                                    .filter(|(a, b)| a != b)
                                    .count();
                                for (peer, r) in [("silent", quiet), ("live", live)] {
                                    let tap = match pickoff {
                                        Pickoff::Before => "before",
                                        Pickoff::After => "after",
                                        Pickoff::Factored => "factored",
                                    };
                                    println!("{},{tap},{},{flight},{period},{gap},{scale},{peer},{},{},{},{},{},{changes},{},{},{},{},{},{},{}",
                                    mode.name(),wire.name(),r.flags.iter().filter(|&&x|x).count(),r.extra,r.tail,r.offered,r.missed,r.peak,r.last,r.feedback,r.cost,r.exit,r.retained,r.error);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
