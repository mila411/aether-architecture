#![forbid(unsafe_code)]
//! Independent real-arithmetic enclosure for the zero-spread experiment.
//! Integer endpoints in trillionths. All products and quotients act on
//! nonnegative intervals. Every rounding is outwards.
use aether_spindrift::bench::Comb;
use aether_spindrift::Beam;
const S: i128 = 1_000_000_000_000;
#[derive(Clone, Copy, Debug)]
struct Range(i128, i128);
const ONE: Range = Range(S, S);

impl Range {
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.1, self.1 - b.0)
    }
    fn mul(self, b: Self) -> Self {
        assert!(self.0 >= 0 && b.0 >= 0);
        Self(self.0 * b.0 / S, (self.1 * b.1 + S - 1) / S)
    }
    fn ratio(self, b: Self) -> Self {
        assert!(self.0 >= 0 && b.0 > 0);
        Self(self.0 * S / b.1, (self.1 * S + b.0 - 1) / b.0)
    }
    fn half(self) -> Self {
        assert!(self.0 >= 0);
        Self(self.0 / 2, (self.1 + 1) / 2)
    }
    fn sqrt(self) -> Self {
        assert!(self.0 > 0);
        Self((self.0 * S).isqrt(), (self.1 * S - 1).isqrt() + 1)
    }
    fn sq(self) -> Self {
        self.mul(self)
    }
    fn contains(self, y: f64) -> bool {
        let v = y * (S as f64);
        v >= self.0 as f64 && v <= self.1 as f64
    }
}

const W: Range = Range(S / 8, S / 8);
fn crossing(a: Range, b: Range, pair: bool) -> (Range, Range, Range) {
    let (r, l) = if pair {
        let v = ONE
            .sub(ONE.half().half())
            .sqrt()
            .mul(a.add(b))
            .add(W.sqrt().half());
        (v.add(a.sub(b)).half(), v.add(b.sub(a)).half())
    } else {
        (a, b)
    };
    let sum = r.sq().add(l.sq());
    let twice = r.mul(l).add(r.mul(l));
    let offer = twice.sq().ratio(sum).half();
    let keep = ONE.sub(twice.ratio(sum).sq().half()).sqrt();
    (r.mul(keep), l.mul(keep), offer)
}

#[test]
fn the_six_slot_cone_encloses_a_fifth_meeting_on_any_clear_ring() {
    let mut low = [i128::MAX; 5];
    let mut high = [0; 5];
    let mut tail = 0;
    for bits in 0..64 {
        let word: [bool; 6] = std::array::from_fn(|j| bits & (1 << j) != 0);
        let bench = Comb::clear(4);
        let mut ring = bench.sheet(&word);
        let mut hits = [0; 24];
        ring.step(|i| bench.pulse(i), |_, _| {}, |i, k| hits[i] = k.amount);
        // At the first meeting each incident component is 1.6/sqrt(2).
        let start = Range(128 * S / 100, 128 * S / 100).sqrt();
        let mut rays = [(start, start); 6];
        for k in 1..=5 {
            let prior = rays;
            let mut payments = [false; 24];
            let mut offers = [0.; 24];
            let mut next = [0; 24];
            ring.step(
                |_| (Beam::OFF, true),
                |i, e| {
                    payments[i] = e.paid();
                    offers[i] = e.offer;
                },
                |i, k| next[i] = k.amount,
            );
            for j in 0..6 - k {
                let i = j * 4 + k * 2;
                let pair = word[j] && word[j + k];
                let (r, l, offer) = crossing(prior[j].0, prior[j + 1].1, pair);
                assert!(
                    offer.contains(offers[i]),
                    "{bits} {j} {k} {offer:?} {}",
                    offers[i]
                );
                assert_eq!(hits[i] > 0, pair);
                assert_eq!(payments[i], pair && k < 5);
                if pair {
                    low[k - 1] = low[k - 1].min(offer.0);
                    high[k - 1] = high[k - 1].max(offer.1);
                    if k < 5 {
                        assert!(offer.0 > W.1)
                    } else {
                        assert!(offer.1 < W.0)
                    }
                }
                if k == 5 {
                    tail = tail.max(r.1).max(l.1);
                }
                rays[j] = (r, l);
            }
            hits = next;
        }
    }
    println!("Bounds in trillionths: {low:?} {high:?}, residual {tail}");
    assert!(low[3] > 177 * S / 1000 && high[4] < 120 * S / 1000);
    assert!(tail < 270 * S / 1000);
    // A moving half survives only on a ray with no collision since
    // layer five. Both incident components are then still below .270.
    // With nonnegative inputs at most .270 the output components
    // before pickup are each at most (1+c)*.270/2 + sqrt(W)/4.
    let cap = Range(0, 270 * S / 1000);
    let c = ONE.sub(ONE.half().half()).sqrt();
    let bound = ONE.add(c).half().mul(cap).add(W.sqrt().half().half());
    assert!(bound.sq().1 < W.0);
}
