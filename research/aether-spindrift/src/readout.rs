//! A laboratory instrument for the clear, single-pulse, pitch-four family.
//! Only the recorder touches the actual field. The inverse receives two
//! anonymous measurements and enumerates candidates under this preparation.
use crate::{bench::Comb, Beam, DOSE};

/// Read one count per meeting followed by the final spatial piles.
/// Translate and reflect the latter to remove the orientation and origin.
pub fn record(word: &[bool]) -> Vec<u8> {
    let n = word.len();
    assert!((4..=19).contains(&n));
    let drive = Comb::clear(4);
    let mut s = drive.sheet(word);
    let mut key = Vec::new();
    for t in 0..n + 4 {
        let mut count = 0;
        s.step(
            |i| {
                if t == 0 {
                    drive.pulse(i)
                } else {
                    (Beam::OFF, true)
                }
            },
            |_, _| {},
            |_, k| count += k.amount,
        );
        assert_eq!(count % DOSE, 0);
        key.push((count / DOSE) as u8);
    }
    assert_eq!(s.state().flying, 0);
    let stock: Vec<_> = s
        .sites
        .chunks_exact(2)
        .map(|p| {
            assert_eq!(p[1].loose, 0);
            assert_eq!(p[0].loose % DOSE, 0);
            u8::try_from(p[0].loose / DOSE).unwrap()
        })
        .collect();
    key.extend(canonical(&stock));
    key
}

/// Return one representative of each matching dihedral orbit.
/// A record carries no evidence that this preparation actually occurred.
pub fn candidates(n: usize, key: &[u8]) -> Vec<usize> {
    assert!((4..=19).contains(&n));
    (0..1 << n)
        .filter(|&w| representative(w, n) && projection(n, w) == key)
        .collect()
}

pub fn canonical(word: &[u8]) -> Vec<u8> {
    let n = word.len();
    (0..n)
        .flat_map(|offset| {
            [1, n - 1].map(move |d| {
                (0..n)
                    .map(|i| word[(offset + i * d) % n])
                    .collect::<Vec<_>>()
            })
        })
        .min()
        .unwrap()
}

pub fn digits(values: impl Iterator<Item = u8>) -> String {
    values
        .map(|v| char::from_digit(v as u32, 32).unwrap())
        .collect()
}

// Integer projection of just the clear layer dynamics. This is a separate
// prediction by the observer. No site has access to a bit or layer number.
fn rotate(x: usize, k: usize, n: usize) -> usize {
    let i = k % n;
    ((x >> i) | (x << (n - i))) & ((1 << n) - 1)
}
pub fn representative(x: usize, n: usize) -> bool {
    assert!((4..=22).contains(&n));
    let y = x.reverse_bits() >> (usize::BITS as usize - n);
    (0..n).all(|k| rotate(x, k, n) >= x && rotate(y, k, n) >= x)
}
pub fn projection(n: usize, word: usize) -> Vec<u8> {
    let (mut r, mut l) = (word, word);
    assert!((4..=22).contains(&n) && word < 1 << n);
    let mut stock = vec![0; 2 * n];
    let mut key = Vec::new();
    for k in 1..=4 + n {
        let mut hits = r & rotate(l, k, n);
        key.push(hits.count_ones() as u8);
        if k > 4 {
            r ^= hits;
            l ^= rotate(hits, n - k % n, n);
            while hits != 0 {
                let j = hits.trailing_zeros() as usize;
                stock[(2 * j + k) % (2 * n)] += 1;
                hits &= hits - 1;
            }
        }
    }
    assert_eq!((r, l), (0, 0));
    key.extend(canonical(&stock));
    key
}
