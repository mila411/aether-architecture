//! A cold child sees a delayed reference and the parent's entire Y exit.
//! Calibration and scoring take place only after the optical connection ends.
use super::{source, Bounds, Example, Eye, Medium, Setup, EXAMPLES, LEVEL, SHORT};
use aether_refrain::{Intervention, Relay};
use source::{FROZEN_ENERGY, FROZEN_SHARE};

struct Child {
    sample: Medium,
    initial: f64,
    delivered_y: f64,
    escaped: f64,
    cooled: f64,
    parent: f64,
    flight: f64,
    error: f64,
}

#[derive(Clone, Copy)]
struct Split {
    energy: f64,
    share: f64,
}

fn parents() -> [Medium; 4] {
    EXAMPLES.map(|e| source::prepare(Setup::selected(), e))
}

impl Split {
    fn pass(self, old: &Medium) -> Child {
        let mut relay = Relay::new(old.clone(), self.energy, self.share).unwrap();
        let mut sample = Medium::new(Setup::selected().material).unwrap();
        let initial = old.stock().total() + self.energy;
        let (mut escaped, mut cooled, mut delivered_y) = (0., 0., 0.);
        for _ in 0..source::HANDOFF {
            let d = relay.step();
            let o = sample.step(d.arrival).unwrap();
            delivered_y += d.arrival.y.powi(2);
            escaped += d.escaped_x.powi(2) + o.light.energy();
            cooled += d.cooled + o.cooled;
        }
        let flight = relay.in_flight().energy();
        let parent = relay.energy() - flight;
        let error = (initial - parent - flight - sample.stock().total() - escaped - cooled).abs();
        Child {
            sample,
            initial,
            delivered_y,
            escaped,
            cooled,
            parent,
            flight,
            error,
        }
    }
    fn teach(self, old: &[Medium; 4]) -> [Child; 4] {
        std::array::from_fn(|i| self.pass(&old[i]))
    }
}

fn calibration(children: &[Child; 4]) -> Bounds {
    let mut b = Bounds::new();
    for (c, e) in children.iter().zip(EXAMPLES) {
        for word in SHORT {
            for (k, p) in super::probe(&mut c.sample.clone(), word, LEVEL)
                .into_iter()
                .enumerate()
            {
                b.observe(super::target(e, word, k), p);
            }
        }
    }
    b
}

fn settings() -> impl Iterator<Item = Split> {
    [0.5, 2., 8., 32.].into_iter().flat_map(|energy| {
        [
            0.,
            1. / 64.,
            1. / 32.,
            1. / 16.,
            1. / 8.,
            1. / 4.,
            1. / 2.,
            3. / 4.,
            1.,
        ]
        .into_iter()
        .map(move |share| Split { energy, share })
    })
}

fn choose(old: &[Medium; 4], mut record: impl FnMut(Split, Bounds)) -> (Split, Bounds) {
    let mut best: Option<(Split, Bounds)> = None;
    for split in settings() {
        let b = calibration(&split.teach(old));
        if split.share > 0. && split.share < 1. && best.is_none_or(|(_, prev)| b.gap() > prev.gap())
        {
            best = Some((split, b));
        }
        record(split, b);
    }
    best.unwrap()
}

pub(super) fn splits() {
    println!("energy,share,dark,bright,gap,threshold");
    let (s, b) = choose(&parents(), |s, b| {
        println!(
            "{},{},{:.14e},{:.14e},{:.14e},{:.14e}",
            s.energy,
            s.share,
            b.dark,
            b.bright,
            b.gap(),
            b.threshold()
        );
    });
    eprintln!(
        "Largest short gap {:.14e} at energy {}, share {}, eye {:.14e}",
        b.gap(),
        s.energy,
        s.share,
        b.threshold()
    );
}

fn score(label: &str, c: &Child, e: Example, s: Split, b: Bounds, width: usize) {
    let original = Eye::new(source::EYE).unwrap();
    let dim = Eye::new(b.threshold()).unwrap();
    let (mut exact, mut adjusted, mut missed, mut extra) = (0, 0, 0, 0);
    let mut first = String::new();
    let mut measured = Bounds::new();
    let words = 1usize << width;
    for i in 0..words {
        let word = format!("{i:0width$b}");
        let tape = super::probe(&mut c.sample.clone(), &word, LEVEL);
        let want = |k| super::target(e, &word, k);
        let fixed = super::Trial::score(tape, original, want);
        let t = super::Trial::score(tape, dim, want);
        if t.wanted != t.seen && first.is_empty() {
            first = word;
        }
        exact += usize::from(fixed.wanted == fixed.seen);
        adjusted += usize::from(t.wanted == t.seen);
        missed += t.lost();
        extra += t.extra();
        measured.dark = measured.dark.max(t.bounds.dark);
        measured.bright = measured.bright.min(t.bounds.bright);
    }
    let stock = c.sample.stock();
    println!("{label},{},{},{},{words},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.5e},{:.14e},{:.14e},{exact},{adjusted},{missed},{extra},{first},{:.14e},{:.14e}",
        e.name(),s.energy,s.share,c.initial,c.delivered_y,c.escaped,c.cooled,c.parent,c.flight,stock.motion,stock.heat,c.error,
        b.gap(),b.threshold(),measured.dark,measured.bright);
}

pub(super) fn run() {
    println!("bench,example,energy,share,words,initial,delivered_y,escaped,cooled,parent,flight,motion,heat,error,short_gap,threshold,original,adjusted,missed,extra,first_wrong,dark,bright");
    let mut old = parents();
    let (s, b) = choose(&old, |_, _| {});
    for split in settings() {
        let children = split.teach(&old);
        let local = calibration(&children);
        for (c, e) in children.iter().zip(EXAMPLES) {
            score("first", c, e, split, local, 8);
        }
    }
    for (c, e) in s.teach(&old).into_iter().zip(EXAMPLES) {
        score("long", &c, e, s, b, 10);
        score("second", &s.pass(&c.sample), e, s, b, 8);
    }
    for m in &mut old {
        m.intervene(Intervention::Balance);
    }
    for (c, e) in s.teach(&old).iter().zip(EXAMPLES) {
        score("balanced", c, e, s, b, 8);
    }
}

/// Test every interpretation on an independent copy at each generation.
/// None of the audit light is available to the next transfer.
pub(super) struct Audit {
    pub exact: [u32; 4],
    bounds: Bounds,
}

pub(super) fn audit(m: &Medium, original: Example) -> Audit {
    let mut exact = [0; 4];
    let mut bounds = Bounds::new();
    let eye = Eye::new(source::STUDENT_EYE).unwrap();
    for i in 0..256 {
        let word = format!("{i:08b}");
        let tape = super::probe(&mut m.clone(), &word, LEVEL);
        for (e, counter) in EXAMPLES.into_iter().zip(&mut exact) {
            let t = super::Trial::score(tape, eye, |k| super::target(e, &word, k));
            *counter += u32::from(t.wanted == t.seen);
            if e == original {
                bounds.dark = bounds.dark.max(t.bounds.dark);
                bounds.bright = bounds.bright.min(t.bounds.bright);
            }
        }
    }
    Audit { exact, bounds }
}

pub(super) fn successor(old: &Medium) -> (Medium, f64) {
    let child = Split {
        energy: FROZEN_ENERGY,
        share: FROZEN_SHARE,
    }
    .pass(old);
    (child.sample, child.error)
}

pub(super) fn lineage() {
    println!("generation,example,energy,share,delivered_y,motion,heat,single,opposed,aligned,faint,dark,bright,y6,y7,peak,y_energy,error");
    let split = Split {
        energy: FROZEN_ENERGY,
        share: FROZEN_SHARE,
    };
    for e in EXAMPLES {
        let mut old = source::prepare(Setup::selected(), e);
        for generation in 1..=32 {
            let c = split.pass(&old);
            old = c.sample;
            let stock = old.stock();
            let a = audit(&old, e);
            let [single, opposed, aligned, faint] = a.exact;
            let mut copy = old.clone();
            let y: [f64; source::SAMPLES] =
                std::array::from_fn(|k| copy.step(source::sample("1", k, LEVEL)).unwrap().light.y);
            let mut peak = 0;
            for k in 1..y.len() {
                if y[k].abs() > y[peak].abs() {
                    peak = k;
                }
            }
            println!("{generation},{},{},{},{:.14e},{:.14e},{:.14e},{single},{opposed},{aligned},{faint},{:.14e},{:.14e},{:.14e},{:.14e},{peak},{:.14e},{:.5e}",e.name(),split.energy,split.share,c.delivered_y,stock.motion,stock.heat,a.bounds.dark,a.bounds.bright,y[6],y[7],y.iter().map(|v|v*v).sum::<f64>(),c.error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calibration_of_the_selected_split_uses_only_short_examples() {
        let split = Split {
            energy: FROZEN_ENERGY,
            share: FROZEN_SHARE,
        };
        let children = split.teach(&parents());
        let b = calibration(&children);
        assert!(b.gap() > 0.);
        assert!((b.threshold() - source::STUDENT_EYE).abs() < 1e-15);
    }
}
