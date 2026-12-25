use crate::{list, name};
use aether_weft::{
    evidence::initial,
    harvest::{first, read, Sweep},
    Material::Free,
    Ring,
};
fn hits(r: &Sweep) -> String {
    if r.hits.is_empty() {
        return "none".to_string();
    }
    list(r.hits.iter().map(|(t, i)| format!("{t}.{i}")))
}
pub fn sevens() {
    println!("word,skew,entry,period,delay,shift,passive_peaks,transactions,strokes,paid_entry,paid_period,after");
    for start in initial(7).unwrap() {
        let word = name(&start);
        let p = start.orbit(128).unwrap();
        let skew = (0..7).all(|i| start.shifted(i) != start.reflected());
        let (d, k) = p.drift().unwrap_or_default();
        let mut visits = vec![];
        for t in 1..=21 {
            for (i, &a) in p.at(t).light().iter().enumerate() {
                if a == 4 {
                    visits.push(format!("{t}.{i}"));
                }
            }
        }
        let s = Sweep::new(&word, "1111111").unwrap();
        println!(
            "{word},{},{},{},{d},{k},{},{},{},{},{},{}",
            u8::from(skew),
            p.entry(),
            p.period(),
            if visits.is_empty() {
                "none".to_owned()
            } else {
                list(visits)
            },
            s.hits.len(),
            hits(&s),
            s.entry,
            s.period,
            list(s.final_light)
        );
    }
}
pub fn masks() {
    println!("word,mask,first,place,orders,entry,period,peak_again,receipt,rest");
    for s in initial(7).unwrap() {
        if (0..7).any(|i| s.shifted(i) == s.reflected()) {
            continue;
        }
        let word = name(&s);
        for k in 1..128 {
            let mask = format!("{k:07b}");
            let sweep = Sweep::new(&word, &mask).unwrap();
            let (t, i) = first(&word, &mask).unwrap().unwrap();
            assert_eq!(sweep.hits, [(t, i)]);
            let p = Ring::take(&word, &mask).unwrap().orbit(128).unwrap();
            let again = p.states()[t..].iter().any(|x| x.light().contains(&4));
            let mark = read(&sweep.final_light).unwrap();
            println!(
                "{word},{mask},{t},{i},{},{},{},{},{},{}",
                sweep.hits.len(),
                sweep.entry,
                sweep.period,
                u8::from(again),
                mark.residue,
                list(&sweep.final_light)
            );
        }
    }
}
pub fn panels() {
    println!("case,word,mask,step,before,after,new,product2,paid,receipt");
    for (label, word, mask) in [
        ("open", "aaabbab", "0000000"),
        ("all", "aaabbab", "1111111"),
        ("away", "aaabbab", "1111101"),
        ("last", "aaabbab", "0000100"),
        ("mirror", "ababbaa", "1111111"),
        ("twice", "abababa", "1111111"),
        ("quiet", "aaaaaaa", "1111111"),
    ] {
        let mut s = Ring::take(word, mask).unwrap();
        for t in 0..=42 {
            let next = s.step();
            let mut incoming = next.light();
            let mut new = vec![];
            for (i, (a, b)) in s.sites().iter().zip(next.sites()).enumerate() {
                if b.units() != a.units() {
                    new.push(i);
                    incoming[i] += 1
                }
            }
            let mark = read(&next.light()).unwrap();
            println!(
                "{label},{word},{mask},{},{},{},{},{},{},{}",
                t + 1,
                list(incoming),
                list(next.light()),
                if new.is_empty() {
                    "none".to_owned()
                } else {
                    list(new)
                },
                next.work(),
                mark.payments,
                mark.residue
            );
            s = next;
        }
    }
}
pub fn walks() {
    println!("clock,mask,steps,light,real_payments,real_site,inferred,inferred_site");
    for (label, stamps) in [
        ("instant", vec![21; 7]),
        ("regular", (1..=7).collect()),
        ("paced", vec![2, 6, 9, 11, 15, 16, 17]),
        ("repeat", vec![23, 27, 30, 32, 36, 37, 38]),
        ("late", vec![44, 48, 51, 53, 57, 58, 59]),
    ] {
        for mask in ["0000000", "1111111"] {
            let p = Ring::take("aaabbab", mask).unwrap().orbit(60).unwrap();
            let l = stamps
                .iter()
                .enumerate()
                .map(|(i, &t)| p.at(t).light()[i])
                .collect::<Vec<_>>();
            let real = read(&p.at(stamps[0]).light()).unwrap();
            assert!(stamps
                .iter()
                .all(|&t| read(&p.at(t).light()).unwrap() == real));
            let inferred = read(&l)
                .map(|x| format!("{},{}", x.payments, x.residue))
                .unwrap_or("invalid,invalid".to_owned());
            println!(
                "{label},{mask},{},{},{},{},{inferred}",
                list(&stamps),
                list(l),
                real.payments,
                real.residue
            );
        }
    }
}
pub fn waited() {
    // An intervention at a chosen date changes the medium. This separately
    // asks whether a late installation can solicit an extra response.
    println!("word,frame,site,peak,after_first,step_to_rest,next_peaks");
    for x in initial(7).unwrap() {
        let word = name(&x);
        let p = x.orbit(128).unwrap();
        if p.drift().is_none() {
            continue;
        }
        for (t, s) in p.states().iter().enumerate() {
            for (i, &a) in s.light().iter().enumerate() {
                if a != 4 {
                    continue;
                }
                let rows = s.sites().iter().map(|v| v.mobile()).collect::<Vec<_>>();
                let paid = Ring::uniform(&rows, aether_weft::Material::Take).unwrap();
                assert_eq!(paid.work(), 1);
                // No later intervention. Free evolution after this debit is
                // tested for another +4 anywhere, including absent sites.
                let after = paid.sites().iter().map(|v| v.mobile()).collect::<Vec<_>>();
                let free = Ring::uniform(&after, Free).unwrap().orbit(128).unwrap();
                let later = free.states().iter().any(|y| y.light().contains(&4));
                println!(
                    "{word},{t},{i},{a},{},{},{}",
                    paid.light()[i],
                    free.entry(),
                    u8::from(later)
                );
            }
        }
    }
}
