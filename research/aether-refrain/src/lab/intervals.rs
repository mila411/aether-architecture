//! The original example lasts the same time for every interval. The
//! expected delay is used for scoring only, including when two add.
use super::{source, transfer, Eye, Light, Medium, Setup, Trial, LEVEL, SAMPLES};
use aether_refrain::Tandem;

pub(super) fn initial(gap: usize, inverted: bool) -> Medium {
    let mut m = Medium::new(Setup::selected().material).unwrap();
    for u in source::interval(gap, inverted).unwrap() {
        m.step(u).unwrap();
    }
    m
}

struct Reading {
    generation: usize,
    first: usize,
    second: Option<usize>,
    sign: f64,
    error: f64,
}

impl Reading {
    fn measure<M: Clone>(&self, m: &M, send: fn(&mut M, Light) -> f64) {
        let delay = self.first + self.second.map_or(0, |d| d + 1);
        let threshold = if self.second.is_some() {
            source::SECOND_EYE
        } else if self.generation == 0 {
            source::EYE
        } else {
            source::STUDENT_EYE
        };
        let eye = Eye::new(threshold).unwrap();
        let fields = |x: &dyn Fn(usize) -> f64| -> [f64; SAMPLES] {
            let mut copy = m.clone();
            std::array::from_fn(|k| send(&mut copy, Light { x: x(k), y: 0. }))
        };
        let y = fields(&|k| if k == 0 { LEVEL } else { 0. });
        let mut peak = 0;
        for k in 1..SAMPLES {
            if y[k].abs() > y[peak].abs() {
                peak = k;
            }
        }
        let level = |k: usize| {
            LEVEL
                * [1., -0.5, 0., 0.25, -1., 1., 0.375, 0.]
                    .get(k)
                    .copied()
                    .unwrap_or_default()
        };
        let signed = fields(&level);
        let (mut dot, mut energy, mut ideal) = (0., 0., 0.);
        for (k, z) in signed.into_iter().enumerate() {
            let wanted = if k < delay {
                0.
            } else {
                self.sign * level(k - delay)
            };
            dot += z * wanted;
            energy += z * z;
            ideal += wanted * wanted;
        }
        let cosine = if energy > 0. {
            format!("{:.14e}", dot / (ideal * energy).sqrt())
        } else {
            String::new()
        };
        let mut exact = String::new();
        let mut first_wrong = String::new();
        // Exploratory control. Compare singles and pairs with the same eye.
        let common = Eye::new(source::SECOND_EYE).unwrap();
        let mut common_exact = String::new();
        if matches!(self.generation, 0 | 1 | 8 | 16 | 32) {
            let mut count = 0;
            let mut shared = 0;
            for i in 0..256 {
                let word = format!("{i:08b}");
                let tape = fields(&|k| source::sample(&word, k, LEVEL).x).map(|z| z * z);
                let want = |k: usize| k >= delay && word.as_bytes().get(k - delay) == Some(&b'1');
                let trial = Trial::score(tape, eye, want);
                let check = Trial::score(tape, common, want);
                shared += usize::from(check.wanted == check.seen);
                if trial.seen == trial.wanted {
                    count += 1;
                } else if first_wrong.is_empty() {
                    first_wrong = word;
                }
            }
            exact = count.to_string();
            common_exact = shared.to_string();
        }
        let second = self.second.map(|d| d.to_string()).unwrap_or_default();
        println!("{},{},{second},{},{delay},{peak},{:.14e},{:.14e},{:.14e},{},{cosine},{energy:.14e},{exact},{first_wrong},{common_exact},{:.5e}",
            self.generation,self.first,self.sign,y[peak],y[delay],threshold,eye.sees(y[peak].powi(2)).unwrap(),self.error);
    }
}

pub(super) fn run() {
    println!("generation,first,second,polarity,delay,peak,at_peak,at_delay,threshold,visible,cosine,energy,exact,first_wrong,common_exact,error");
    for first in 1..=24 {
        let mut sample = initial(first, false);
        let mut error = 0.;
        for generation in 0..=32 {
            if generation > 0 {
                (sample, error) = transfer::successor(&sample);
            }
            Reading {
                generation,
                first,
                second: None,
                sign: 1.,
                error,
            }
            .measure(&sample, |m, u| m.step(u).unwrap().light.y);
        }
    }
    for generation in [0, 32] {
        let mut pairs = Vec::new();
        for gap in [3, 6, 9, 12] {
            let line = |invert| {
                let mut m = initial(gap, invert);
                let mut max = 0_f64;
                for _ in 0..generation {
                    let (child, error) = transfer::successor(&m);
                    max = max.max(error);
                    m = child;
                }
                (m, max)
            };
            pairs.push((gap, line(false), line(true)));
        }
        for (first, positive, negative) in &pairs {
            for (sign, (a, ea)) in [(1., positive), (-1., negative)] {
                for (second, (b, eb), _) in &pairs {
                    let tandem = Tandem::new(a.clone(), b.clone());
                    Reading {
                        generation,
                        first: *first,
                        second: Some(*second),
                        sign,
                        error: ea.max(*eb),
                    }
                    .measure(&tandem, |m, u| m.step(u).unwrap().second.y);
                }
            }
        }
    }
}
