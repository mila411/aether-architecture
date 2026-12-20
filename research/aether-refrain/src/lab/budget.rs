//! Use identical material, exposure energy, transfer count and eye.
//! Change only the two intervals. Measure without restarting between words.
use super::{intervals, source, transfer, Bounds, Eye, Medium, Trial, SHORT};
use aether_refrain::Tandem;
const DELAY: usize = 13;
const THRESHOLD: f64 = source::SECOND_EYE;

fn carry(gap: usize, generation: usize) -> Medium {
    let mut m = intervals::initial(gap, false);
    for _ in 0..generation {
        m = transfer::successor(&m).0;
    }
    m
}

fn isolated(path: &Tandem, word: &str) -> Trial {
    let fields = super::pass(&mut path.clone(), word);
    Trial::score(fields, Eye::new(THRESHOLD).unwrap(), |k| {
        k >= DELAY && word.as_bytes().get(k - DELAY) == Some(&b'1')
    })
}

fn short_distance(path: &Tandem) -> f64 {
    let mut b = Bounds::new();
    for word in SHORT {
        let t = isolated(path, word);
        b.dark = b.dark.max(t.bounds.dark);
        b.bright = b.bright.min(t.bounds.bright);
    }
    (b.bright - THRESHOLD).min(THRESHOLD - b.dark)
}

struct Partition {
    a: usize,
    b: usize,
    generation: usize,
    path: Tandem,
    distance: f64,
}

impl Partition {
    fn new(a: usize, generation: usize) -> Self {
        let b = DELAY - 1 - a;
        let path = Tandem::new(carry(a, generation), carry(b, generation));
        let distance = short_distance(&path);
        Self {
            a,
            b,
            generation,
            path,
            distance,
        }
    }
    fn measure(&self, selected: bool) {
        let fresh = (0..256)
            .filter(|i| {
                let t = isolated(&self.path, &format!("{i:08b}"));
                t.wanted == t.seen
            })
            .count();
        let eye = Eye::new(THRESHOLD).unwrap();
        for reverse in [false, true] {
            let mut path = self.path.clone();
            let input = source::train(reverse);
            let initial = path.energy();
            let (mut incoming, mut exits, mut cooling) = (0., 0., 0.);
            let (mut missed, mut extra) = (0, 0);
            let mut first_wrong = String::new();
            let mut seen = String::new();
            for (k, u) in input.iter().enumerate() {
                let o = path.step(*u).unwrap();
                incoming += u.energy();
                exits += o.first_x.powi(2) + o.second.energy();
                cooling += o.cooled;
                let lit = eye.sees(o.second.y.powi(2)).unwrap();
                seen.push(if lit { '1' } else { '0' });
                let target = k >= DELAY && input[k - DELAY].x != 0.;
                if lit != target {
                    if first_wrong.is_empty() {
                        first_wrong = k.to_string();
                    }
                    if lit {
                        extra += 1;
                    } else {
                        missed += 1;
                    }
                }
            }
            let remaining = path.energy();
            let error = (initial + incoming - exits - cooling - remaining).abs();
            let transfer_energy = 2. * self.generation as f64 * source::FROZEN_ENERGY;
            println!("{},{},{},{transfer_energy},{:.14e},{selected},{fresh},{reverse},{initial:.14e},{incoming},{exits:.14e},{cooling:.14e},{remaining:.14e},{error:.5e},{first_wrong},{missed},{extra},{seen}",
            self.generation,self.a,self.b,self.distance);
        }
    }
}

pub(super) fn run() {
    println!("generation,first,second,transfer_energy,distance,selected,fresh,reverse,initial,incoming,escaped,cooled,remaining,error,first_wrong,missed,extra,record");
    for generation in [0, 32] {
        let paths: Vec<_> = (1..DELAY - 1)
            .map(|a| Partition::new(a, generation))
            .collect();
        let mut best = &paths[0];
        for p in &paths {
            if p.distance > best.distance {
                best = p;
            }
        }
        for p in &paths {
            p.measure(p.a == best.a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_orders_visit_every_word_with_just_one_padded_tail() {
        for reverse in [false, true] {
            let train = source::train(reverse);
            assert_eq!(train.len(), 2112);
            let mut visited = [false; 256];
            for word in train[..2048].chunks_exact(8) {
                let n = word.iter().fold(0, |n, u| n * 2 + usize::from(u.x > 0.));
                assert!(!visited[n]);
                visited[n] = true;
            }
            assert!(visited.into_iter().all(|v| v));
            assert!(train[2048..].iter().all(|u| u.energy() == 0.));
            assert_eq!(train.iter().map(|u| u.energy()).sum::<f64>(), 16.);
        }
    }
}
