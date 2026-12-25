use crate::{cells, list, name};
use aether_riffle::shell::{self, Layout};
use aether_weft::{
    evidence::initial,
    Cell,
    Material::{Free, Through},
    Ring, A, B, HEAD,
};
use std::collections::BTreeMap;

pub fn bridge() {
    // Reproduce Riffle before discarding the orientations. Group its
    // 14^4 outgoing packets by what the new material actually retains.
    let mut weights = BTreeMap::new();
    let mut original = BTreeMap::new();
    for k in 0..shell::DARK.weight() {
        let f = Layout::Flight.branch(shell::DARK, k).unwrap();
        *original.entry(f).or_insert(0) += 1;
        let mut i = k;
        let mut group = String::new();
        for _ in 0..4 {
            // The first mask is 001111 and the last is 110000.
            group.push(match i % 14 {
                0 => 'u',
                13 => 'v',
                _ => 'h',
            });
            i /= 14;
        }
        let entry = weights.entry(group).or_insert([0u32; 3]);
        entry[0] += 1;
        entry[1] += u32::from(f != shell::DARK);
        entry[2] += u32::from(f == shell::A);
    }
    assert_eq!(original, Layout::Flight.distribute(shell::DARK));
    println!("word,weight,riffle_lit,riffle_a,law,first,entry,period,ever_a,peak");
    for (word, [w, lit, plus]) in weights {
        let c = word
            .chars()
            .map(|v| match v {
                'u' => A.join(A).unwrap(),
                'v' => B.join(B).unwrap(),
                _ => HEAD.join(aether_weft::PAIR).unwrap(),
            })
            .collect::<Vec<_>>();
        for law in ["free", "through", "stride"] {
            let mut x = Ring::uniform(&c, if law == "through" { Through } else { Free }).unwrap();
            let (mut first, mut returned, mut peak) = (-1, 0, 0);
            let mut seen = BTreeMap::new();
            for i in 0..=128 {
                if let Some(&entry) = seen.get(&x) {
                    println!(
                        "{word},{w},{lit},{plus},{law},{first},{entry},{},{returned},{peak}",
                        i - entry
                    );
                    break;
                }
                assert!(i < 128);
                if !x.dark() && first < 0 {
                    first = i
                }
                if x.light() == [8, -8, 8, -8] {
                    returned = 1
                }
                peak = peak.max(x.light().iter().map(|n| n.abs()).max().unwrap());
                let next = if law == "stride" {
                    x.stride().unwrap()
                } else {
                    x.step()
                };
                assert_eq!(x.balance(), next.balance());
                seen.insert(x, i);
                x = next;
            }
        }
    }
}
pub fn division() {
    println!("copies,law,first_light,first_fraction,peak_fraction,entry,period");
    for m in 1..=64 {
        let a = Cell::new([2 * m, 0, 0, m]).unwrap();
        let b = a.inverted();
        for law in [Free, Through] {
            let s = Ring::uniform(&[a, b, a, b], law).unwrap();
            let p = s.orbit(2048).unwrap();
            let e = f64::from(s.energy2()) / 2.;
            let peak = p
                .states()
                .iter()
                .map(|x| x.optical() / e)
                .fold(0., f64::max);
            let first = p.at(1);
            println!(
                "{m},{law:?},{},{:.14},{peak:.14},{},{}",
                first.light()[0],
                first.optical() / e,
                p.entry(),
                p.period()
            );
        }
    }
}
pub fn scales() {
    println!("sites,law,starts,skew,drift,positive,negative,stationary,returns,always_dark,max_entry,max_period");
    for n in 3..=11 {
        let worlds = initial(n).unwrap();
        for law in [Free, Through] {
            let (
                mut skew,
                mut left,
                mut right,
                mut stopped,
                mut returns,
                mut dark,
                mut head,
                mut longest,
            ) = (0, 0, 0, 0, 0, 0, 0, 0);
            for s in &worlds {
                let x = Ring::prepare(&name(s), law).unwrap();
                let p = x.orbit(8192).unwrap();
                let chiral = (0..n).all(|k| x.shifted(k) != x.reflected());
                skew += usize::from(chiral);
                if let Some((_, k)) = p.drift() {
                    assert!(chiral);
                    if k > 0 {
                        right += 1
                    } else {
                        left += 1
                    }
                }
                stopped += usize::from(p.period() == 1);
                returns += usize::from(p.entry() == 0);
                dark += usize::from(p.states().iter().all(Ring::dark));
                head = head.max(p.entry());
                longest = longest.max(p.period());
            }
            println!("{n},{law:?},{},{skew},{},{right},{left},{stopped},{returns},{dark},{head},{longest}",worlds.len(),left+right)
        }
    }
}
pub fn tracks() {
    println!("case,step,light,cells,senders,energy2,optical,internal,third");
    for (label, word, law) in [
        ("still", "aaaa", Free),
        ("paired", "hqhq", Free),
        ("turn", "abab", Free),
        ("through", "abab", Through),
        ("stop", "aabb", Free),
        ("drift", "aaabbab", Free),
        ("mirror", "ababbaa", Free),
        ("small", "aaabab", Free),
        ("wide", "aaaaabbab", Free),
    ] {
        let mut x = Ring::prepare(word, law).unwrap();
        for t in 0..=34 {
            let send = x.active();
            let k = x.optical();
            println!(
                "{label},{t},{},{},{},{},{k:.12},{:.12},{}",
                list(x.light()),
                cells(&x),
                if send.is_empty() {
                    "none".to_string()
                } else {
                    list(send)
                },
                x.energy2(),
                f64::from(x.energy2()) / 2. - k,
                list(x.sites().iter().map(|a| a.mobile().third()))
            );
            x = x.step();
        }
    }
}
