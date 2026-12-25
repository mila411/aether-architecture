use crate::{cells, list};
use aether_weft::{
    reading::{line, sign_word, visits},
    relay::orders,
    Material::{Clasp, Compare},
    Pocket, Ring,
};
pub fn circuit() {
    println!("sites,case,step,light,senders,pockets,tied2,total2,mobile2,cells");
    for n in [3, 4, 5, 7, 9, 12] {
        for kind in ["none", "one", "two", "mirror", "hole", "compare"] {
            let mut s = if kind == "compare" {
                Ring::prepare(&line(n, "one").unwrap(), Compare).unwrap()
            } else {
                Ring::prepare(&line(n, kind).unwrap(), Clasp).unwrap()
            };
            for t in 0..=2 * n {
                let active = s.active();
                let v = if active.is_empty() {
                    "none".to_string()
                } else {
                    list(active.iter())
                };
                println!(
                    "{n},{kind},{t},{},{v},{},{},{},{},{}",
                    list(s.light()),
                    list(s.sites().iter().map(|x| x.pocket().code())),
                    s.tied2(),
                    s.energy2(),
                    s.energy2() - s.tied2(),
                    cells(&s)
                );
                if kind == "none" {
                    s = s.step();
                } else if !active.is_empty() {
                    s = s.contact().unwrap();
                } else {
                    assert_eq!(s, s.step())
                }
            }
        }
    }
}
pub fn audition() {
    println!(
        "sites,case,step,local_contact,side,mobile_before,mobile_after,held_before,held_after"
    );
    for n in [3, 4, 5, 7, 9, 12, 17, 24, 32, 64] {
        for kind in ["one", "mirror"] {
            let mut s = Ring::prepare(&line(n, kind).unwrap(), Clasp).unwrap();
            let i = if kind == "one" { 1 } else { n - 1 };
            let mut tick = 0;
            for t in 1..=2 * n {
                let k = s.active()[0];
                let next = s.contact().unwrap();
                let side = if k == 0 {
                    "near"
                } else if i == k {
                    "out"
                } else {
                    "far"
                };
                if k == i || (i + 1) % n == k || (k + 1) % n == i {
                    tick += 1;
                    let a = s.sites()[i];
                    let b = next.sites()[i];
                    println!(
                        "{n},{kind},{t},{tick},{side},{},{},{},{}",
                        a.mobile(),
                        b.mobile(),
                        a.pocket().code(),
                        b.pocket().code()
                    );
                }
                s = next;
            }
            assert_eq!(tick, 6);
        }
    }
}
pub fn sizes() {
    println!("sites,energy2,period,bind,release,local_contacts,matching_hole,peak_tied2,two_active,two_tied2,unread_period,unread_entry");
    for n in 3..=64 {
        let start = |p| Ring::prepare(&line(n, p).unwrap(), Clasp).unwrap();
        let a = start("one");
        let mut s = a.clone();
        let mut h = start("hole");
        let x = start("two").contact().unwrap();
        let z = start("none").orbit(512).unwrap();
        assert_eq!(x.step(), x);
        assert_eq!(x.tied2(), 20);
        let mut changes = 0;
        let mut peak = 0;
        let mut matching = 0;
        let mut capture = None;
        let mut release = None;
        for t in 1..=2 * n {
            assert_eq!(s.active(), vec![(n + 1 - t % n) % n]);
            let y = s.contact().unwrap();
            assert_eq!(y, s.step());
            assert_eq!(
                y,
                s.inverted().unwrap().contact().unwrap().inverted().unwrap()
            );
            if t < 2 * n {
                assert_ne!(y, a)
            }
            if t == n {
                assert_eq!(y, a.inverted().unwrap())
            }
            if y.sites()[1] != s.sites()[1] {
                changes += 1
            }
            if y.tied2() > s.tied2() {
                capture.get_or_insert(t);
            }
            if y.tied2() < s.tied2() {
                release.get_or_insert(t);
            }
            peak = peak.max(y.tied2());
            s = y;
            h = h.contact().unwrap();
            assert_eq!(s.light(), h.light());
            matching += 1;
        }
        assert_eq!(s, a);
        assert_eq!(changes, 6);
        println!(
            "{n},{},{},{},{},{changes},{matching},{peak},{},{},{},{}",
            a.energy2(),
            2 * n,
            capture.unwrap(),
            release.unwrap(),
            x.active().len(),
            x.tied2(),
            z.period(),
            z.entry()
        );
    }
}
pub fn locations() {
    println!("sites,first,second,entry,period,peak_tied2,final_tied2,stopped,held_places");
    for n in 3..=12 {
        for i in 1..n {
            for j in i..n {
                let word: String = (0..n)
                    .map(|k| {
                        if k == 0 {
                            'a'
                        } else if k == i || k == j {
                            'h'
                        } else {
                            'q'
                        }
                    })
                    .collect();
                let p = Ring::prepare(&word, Clasp).unwrap().orbit(4096).unwrap();
                let peak = p.states().iter().map(Ring::tied2).max().unwrap();
                let f = &p.tail()[0];
                let held: Vec<_> = f
                    .sites()
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| x.pocket() != Pocket::Bare)
                    .map(|(i, _)| i)
                    .collect();
                println!(
                    "{n},{i},{j},{},{},{peak},{},{},{}",
                    p.entry(),
                    p.period(),
                    f.tied2(),
                    u8::from(f.active().is_empty()),
                    if held.is_empty() {
                        "none".into()
                    } else {
                        list(held)
                    }
                );
            }
        }
    }
}
pub fn reordering() {
    println!("sites,case,states,deliveries,max_packets,halts,repeat_sign_edges,first_latest,shortest_gap,longest_gap");
    for n in 3..=6 {
        for kind in ["one", "mirror", "two"] {
            let r = orders(&line(n, kind).unwrap()).unwrap();
            let t = |v: Option<usize>| v.map(|a| a.to_string()).unwrap_or("none".to_owned());
            println!(
                "{n},{kind},{},{},{},{},{},{},{},{}",
                r.states,
                r.edges,
                r.peak,
                r.terminals,
                r.repeats,
                t(r.max_first),
                t(r.min_gap),
                t(r.max_gap)
            );
        }
    }
}
pub fn costs() {
    println!("sites,reader,lap,total,positive,unmarked,locked,tied2_sum,states,alternate_chance,sign_accuracy");
    for n in [3, 7, 12] {
        for law in [Clasp, Compare] {
            for (i, s) in visits(n, 20, law).unwrap().iter().enumerate() {
                let p = 0.5f64.powi(i as i32);
                println!(
                    "{n},{law:?},{},{},{},{},{},{},{},{p:.12},{:.12}",
                    i + 1,
                    s.total,
                    s.positive,
                    s.unmarked,
                    s.trapped,
                    s.charged2,
                    s.histories,
                    1. - 0.5 * p
                );
            }
        }
    }
}
pub fn signs() {
    println!("word,lap,pulse,closed,eye,locked,tied2,light");
    for k in 0..32 {
        let signs: Vec<_> = (0..5)
            .map(|i| if k >> (4 - i) & 1 == 1 { 1 } else { -1 })
            .collect();
        let word: String = signs
            .iter()
            .map(|&s| if s > 0 { 'p' } else { 'm' })
            .collect();
        for (i, (pulse, x)) in sign_word(7, &signs).unwrap().iter().enumerate() {
            let h = x.sites()[1].pocket();
            let compatible = signs[..=i].windows(2).all(|v| v[0] != v[1]);
            assert_ne!(compatible, h.parallel());
            println!(
                "{word},{},{pulse},{},{},{},{},{}",
                i + 1,
                u8::from(compatible),
                h.code(),
                u8::from(h.parallel()),
                x.tied2(),
                list(x.light())
            )
        }
    }
}
