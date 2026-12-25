#![forbid(unsafe_code)]
//! Standalone audit. No crate imports, external packages or network.
//! The inventory detects accidental edits. Physical and probabilistic
//! checks below do not use the checksums as evidence for the laws.
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    env, fs,
    path::Path,
};
const FILES:&[(&str,usize,&str,u64)]=&[
("audition",120,"sites,case,step,local_contact,side,mobile_before,mobile_after,held_before,held_after",0xf07f67d8e7cf3f0a),
("bridge",243,"word,weight,riffle_lit,riffle_a,law,first,entry,period,ever_a,peak",0x258ac61b1d4e7963),
("circuit",516,"sites,case,step,light,senders,pockets,tied2,total2,mobile2,cells",0xa674a6c496e61f4f),
("costs",120,"sites,reader,lap,total,positive,unmarked,locked,tied2_sum,states,alternate_chance,sign_accuracy",0x4c1819f015d9c092),
("curves",570,"sites,eye,steps,words,overlap,mimic,total,accuracy,compatible",0x39a768b7d9213f3f),
("dial",26,"law,step,light,phase,old_lamps,cells,dipole",0x5064e1c09d70c2dd),
("division",128,"copies,law,first_light,first_fraction,peak_fraction,entry,period",0xbdcb8242f77336bb),
("echo_counts",63,"sites,steps,distinct,preparations,p_supported,p_total,q_supported,q_total",0xaf1afe4f21306e41),
("echoes",660,"half,sites,steps,unsigned,energy,preparations,compatible,denominator,accuracy",0xa7ac562351247c5),
("forever",5,"eye,words,overlap,mimic,total,accuracy,compatible",0x8d1246451a2f3d25),
("gaps",300,"supply,frame,memory,immediate,numerator,denominator,eventual",0x1756c77f22dcc9ce),
("rises",7,"case,rule,frames,light,physical,delivered,levels,rises",0xea285c1573cadcf7),
("graph",46,"id,cells,light,closed,fixed,population,field,point,magnitude,presence",0xd8e566a89796559e),
("incoming",342,"source,destination,ways,closed",0x7d94bcf1c188ed72),
("judges",28,"case,sample,reading,verdict,closed,fresh,total",0xa49290a772c8f88d),
("lamps",240,"frame,populations,weight,period4,period12,odd_equal_across_orbit,mixed_after_one_site,max_entry",0xa2bb4cd44543781c),
("locations",285,"sites,first,second,entry,period,peak_tied2,final_tied2,stopped,held_places",0x66359c11dcb6623c),
("masks",3556,"word,mask,first,place,orders,entry,period,peak_again,receipt,rest",0xf7e1fd59b761202e),
("orders",12,"sites,case,states,deliveries,max_packets,halts,repeat_sign_edges,first_latest,shortest_gap,longest_gap",0x42e516eed46f4a21),
("panels",301,"case,word,mask,step,before,after,new,product2,paid,receipt",0x288af184d407241b),
("perturb",99,"time,strength,light,other,difference,scaled",0xe7802dd3629b55e5),
("scales",18,"sites,law,starts,skew,drift,positive,negative,stationary,returns,always_dark,max_entry,max_period",0x8962db0fd37e57e1),
("sevens",128,"word,skew,entry,period,delay,shift,passive_peaks,transactions,strokes,paid_entry,paid_period,after",0x9eff43ace8a69286),
("signs",160,"word,lap,pulse,closed,eye,locked,tied2,light",0x9d7e07955572ab42),
("sizes",62,"sites,energy2,period,bind,release,local_contacts,matching_hole,peak_tied2,two_active,two_tied2,unread_period,unread_entry",0x7fd30acb6b044a6a),
("standby",8,"case,initial,mask,physical,delivered,reply,original_calls",0x9cbc26ea401888bf),
("tracks",315,"case,step,light,cells,senders,energy2,optical,internal,third",0x45a80b390b4e0730),
("twins",1032,"eighths_pi,site,light,other,local_energy,other_energy,current,other_current,internal_speed,other_speed",0x51f088b263e8b63e),
("waited",224,"word,frame,site,peak,after_first,step_to_rest,next_peaks",0x3d82260f77e3bc96),
("walks",10,"clock,mask,steps,light,real_payments,real_site,inferred,inferred_site",0xf77fee6915e567fb),
("wires",164,"case,delivery,site,incoming,outgoing,capture,release,local,eye,pending,lost2,account2",0x9e7d8dfdef1cd734),
];
fn inventory() {
    let root = Path::new("docs/weft");
    let mut args = env::args_os().skip(1);
    let fresh = args.next();
    assert!(args.next().is_none(), "optional replay directory");
    let wanted: Set<_> = FILES.iter().map(|r| format!("{}.csv", r.0)).collect();
    let mut rows = 0;
    for dir in std::iter::once(root).chain(fresh.as_ref().map(Path::new)) {
        let found: Set<_> = fs::read_dir(dir)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .filter(|p| p.ends_with(".csv"))
            .collect();
        assert_eq!(found, wanted, "CSV inventory");
    }
    for &(name, count, head, hash) in FILES {
        let path = format!("{name}.csv");
        let bytes = fs::read(root.join(&path)).unwrap();
        let fingerprint = bytes.iter().fold(0xcbf29ce484222325u64, |a, &b| {
            (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(fingerprint, hash, "{name}");
        if let Some(dir) = &fresh {
            assert!(
                fs::read(Path::new(dir).join(&path)).unwrap() == bytes,
                "fresh {name} differs"
            );
        }
        let data = std::str::from_utf8(&bytes).unwrap();
        assert!(data.ends_with('\n'));
        let mut lines = data.lines();
        assert_eq!(lines.next(), Some(head));
        assert_eq!(lines.clone().count(), count);
        for l in lines {
            assert_eq!(l.split(',').count(), head.split(',').count());
            assert!(l.split(',').all(|f| !f.is_empty() && f.trim() == f))
        }
        rows += count;
    }
    assert_eq!(rows, 9788);
    println!(
        "{} tables, {rows} rows. {}",
        FILES.len(),
        if fresh.is_some() {
            "Fresh measurements match byte for byte."
        } else {
            "Inventory only, no fresh comparison requested."
        }
    );
}

type Row = Vec<String>;
fn rows(key: &str) -> Vec<Row> {
    fs::read_to_string(format!("docs/weft/{key}.csv"))
        .unwrap()
        .lines()
        .skip(1)
        .map(|s| s.split(',').map(String::from).collect())
        .collect()
}
fn number(a: &str) -> usize {
    a.parse().unwrap()
}
fn real(a: &str) -> f64 {
    a.parse().unwrap()
}
fn field(a: &str) -> Vec<i16> {
    a.split_whitespace().map(|x| x.parse().unwrap()).collect()
}
type Pool = [i16; 4];
type State = Vec<Pool>;
const A: Pool = [2, 0, 0, 1];
const B: Pool = [0, 2, 1, 0];
fn cells(a: &str) -> State {
    a.split_whitespace()
        .map(|v| {
            v.split('.')
                .map(|b| b.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect()
}
fn word(w: &str) -> State {
    w.bytes()
        .map(|k| match k {
            b'a' => A,
            b'b' => B,
            _ => panic!(),
        })
        .collect()
}
fn light([a, b, c, d]: Pool) -> i16 {
    a - b + 2 * c - 2 * d
}
fn values(x: &[Pool]) -> Vec<i16> {
    x.iter().copied().map(light).collect()
}
fn energy([a, b, c, d]: Pool) -> i16 {
    a + b + 4 * (c + d)
}
fn pull(x: &mut Pool, c: Pool) -> bool {
    if (0..4).any(|k| x[k] < c[k]) {
        return false;
    }
    for k in 0..4 {
        x[k] -= c[k]
    }
    true
}
fn add(x: &mut Pool, c: Pool) {
    for k in 0..4 {
        x[k] += c[k]
    }
}
fn exchange(mut rest: Pool) -> Pool {
    let mut new = [0; 4];
    while pull(&mut rest, A) {
        add(&mut new, B)
    }
    while pull(&mut rest, B) {
        add(&mut new, A)
    }
    add(&mut new, rest);
    new
}
// Move pairs one by one, retaining at most one singleton of each kind.
fn move_all(s: &[Pool], mask: usize, far: usize) -> State {
    let n = s.len();
    let mut y = vec![[0; 4]; n];
    for (i, &p) in s.iter().enumerate() {
        let v = if (mask >> i) & 1 == 1 { exchange(p) } else { p };
        for (k, mut count) in v.into_iter().enumerate() {
            let d = if k < 2 { 1 } else { far };
            while count > 1 {
                count -= 2;
                y[(i + n - d) % n][k] += 1;
                y[(i + d) % n][k] += 1
            }
            y[i][k] += count;
        }
    }
    y
}
fn advance(s: &[Pool]) -> State {
    move_all(s, usize::MAX, 1)
}
fn bridge() {
    // Four slots of unit size and two of size two at each of four sites.
    // Reconstruct the old direction-resolved choices independently.
    let mut packets = vec![];
    for mask in 0..64 {
        let v: Vec<i16> = (0..6)
            .map(|i| if mask >> i & 1 == 1 { 1 } else { -1 })
            .collect();
        let (l, r, f) = (v[0] + v[1], v[2] + v[3], 2 * (v[4] + v[5]));
        if l + r + f == 0 {
            let tag = if f < 0 {
                'u'
            } else if f > 0 {
                'v'
            } else {
                'h'
            };
            packets.push((tag, l, r, f));
        }
    }
    assert_eq!(packets.len(), 14);
    let mut groups = Map::new();
    for mut id in 0..38416 {
        let mut label = String::new();
        let mut out = [0; 4];
        for i in 0..4 {
            let (tag, l, r, f) = packets[id % 14];
            id /= 14;
            label.push(tag);
            out[(i + 3) % 4] += l;
            out[(i + 1) % 4] += r;
            out[(i + 2) % 4] += f;
        }
        let a = groups.entry(label).or_insert([0usize; 3]);
        a[0] += 1;
        a[1] += usize::from(out != [0; 4]);
        a[2] += usize::from(out == [8, -8, 8, -8]);
    }
    for r in rows("bridge") {
        assert_eq!(groups[&r[0]], [number(&r[1]), number(&r[2]), number(&r[3])]);
        let mut s: State = r[0]
            .chars()
            .map(|t| match t {
                'u' => [4, 0, 0, 2],
                'v' => [0, 4, 2, 0],
                'h' => [2, 2, 1, 1],
                _ => panic!(),
            })
            .collect();
        let mut states = vec![];
        let mut first = -1i32;
        let mut hit = false;
        while !states.contains(&s) {
            let l = values(&s);
            if l != [0; 4] && first < 0 {
                first = states.len() as i32
            }
            hit |= l == [8, -8, 8, -8];
            states.push(s.clone());
            s = move_all(
                &s,
                if r[4] == "through" { 0 } else { 15 },
                if r[4] == "stride" { 2 } else { 1 },
            );
            assert!(states.len() < 128)
        }
        let entry = states.iter().position(|p| p == &s).unwrap();
        assert_eq!(r[5], first.to_string());
        assert_eq!(
            [number(&r[6]), number(&r[7]), number(&r[8])],
            [entry, states.len() - entry, usize::from(hit)]
        );
    }
}

fn lamps() {
    let records = rows("lamps")
        .into_iter()
        .map(|r| (r[0].clone(), r))
        .collect::<Map<_, _>>();
    let mut a = Map::new();
    let mut packets = Map::new();
    for i in 0..64usize {
        let x = (i & 15).count_ones() as i16;
        let z = (i >> 4).count_ones() as i16;
        *packets.entry([x, 4 - x, z, 2 - z]).or_insert(0usize) += 1;
    }
    let packets = packets.into_iter().collect::<Vec<_>>();
    for mut index in 0..15usize.pow(4) {
        let mut weight = 1;
        let mut s: State = (0..4)
            .map(|_| {
                let (p, w) = packets[index % 15];
                index /= 15;
                weight *= w;
                p
            })
            .collect();
        let m = values(&s);
        if m.iter().sum::<i16>() != 0 || (m[0] + m[2]).rem_euclid(4) != 2 {
            continue;
        }
        let key: String = m
            .iter()
            .map(|v| char::from(b'0' + ((v + 8) / 2) as u8))
            .collect();
        let bins = a.entry(key).or_insert([0; 4]);
        bins[0] += 1;
        bins[1] += weight;
        let mut seen = vec![];
        loop {
            if let Some(i) = seen.iter().position(|p| p == &s) {
                match seen.len() - i {
                    4 => bins[2] += weight,
                    12 => bins[3] += weight,
                    _ => panic!(),
                }
                break;
            }
            let l = values(&s);
            assert!(l
                .iter()
                .all(|&v| v.rem_euclid(2) == (seen.len() % 2) as i16));
            if seen.len() == 1 {
                assert_eq!(l[0], l[2]);
                assert_eq!(l[1], l[3])
            }
            if seen.len() % 2 == 0 {
                assert_ne!(l[0].rem_euclid(4), l[2].rem_euclid(4))
            }
            seen.push(s.clone());
            s = advance(&s);
            assert!(seen.len() < 64)
        }
    }
    assert_eq!(a.len(), 240);
    assert_eq!(a.values().map(|v| v[1]).sum::<usize>(), 950784);
    for (key, bins) in a {
        let r = &records[&key];
        assert_eq!(
            bins,
            [number(&r[1]), number(&r[2]), number(&r[3]), number(&r[4])]
        )
    }
}
fn take() {
    let mut n = 0;
    let mut count = [0; 4];
    let mut groups = Map::new();
    for r in rows("sevens") {
        let initial = word(&r[0]);
        let mut rev = initial.clone();
        rev.reverse();
        let skew = (0..7).all(|_| {
            rev.rotate_left(1);
            rev != initial
        });
        assert_eq!(usize::from(skew), number(&r[1]));
        let mut idle = initial.clone();
        let mut history = vec![];
        let mut period = vec![];
        while !history.contains(&idle) {
            history.push(idle.clone());
            idle = advance(&idle);
            if history.len() > 64 {
                panic!()
            }
        }
        let head = history.iter().position(|v| v == &idle).unwrap();
        assert_eq!(head, number(&r[2]));
        assert_eq!(history.len() - head, number(&r[3]));
        if skew {
            assert_eq!((head, history.len() - head), (2, 21));
            let mut rotated = history[2].clone();
            match r[5].as_str() {
                "-1" => rotated.rotate_left(1),
                "1" => rotated.rotate_right(1),
                _ => panic!(),
            }
            assert_eq!(history[5], rotated);
            for i in 1..=21 {
                let l = values(&history[i]);
                let visits = l
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| **v == 4)
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>();
                if i % 3 == 1 {
                    assert_eq!(visits.len(), 1);
                    period.push((i, visits[0]));
                } else {
                    assert!(visits.is_empty())
                }
            }
            assert_eq!(period.iter().map(|v| v.1).collect::<Set<_>>().len(), 7);
        }
        let mut v = initial;
        let mut seen = Set::new();
        let mut payments = 0;
        while seen.insert(v.clone()) {
            v = advance(&v);
            for x in &mut v {
                if light(*x) == 4 && pull(x, [1, 0, 0, 0]) {
                    payments += 1
                }
            }
            assert!(seen.len() < 256)
        }
        assert_eq!(payments, number(&r[7]));
        count[payments] += 1;
        if skew {
            groups.insert(r[0].clone(), period);
        }
    }
    assert_eq!(count, [16, 70, 28, 14]);
    let mut masks = Set::new();
    for row in rows("masks") {
        let id = (&row[0], &row[1]);
        assert!(masks.insert((id.0.clone(), id.1.clone())));
        let mask = id.1.as_bytes();
        let &(t, i) = groups[id.0].iter().find(|(_, j)| mask[*j] == b'1').unwrap();
        assert_eq!((t, i), (number(&row[2]), number(&row[3])));
        let mut y = word(id.0);
        for _ in 0..t {
            y = advance(&y)
        }
        assert!(pull(&mut y[i], [1, 0, 0, 0]));
        for k in t..=128 {
            let l = values(&y);
            assert!(!l.contains(&4));
            assert_eq!(l.iter().sum::<i16>(), -1);
            assert_eq!(
                (-l.iter().enumerate().map(|(j, x)| j as i16 * x).sum::<i16>()).rem_euclid(7),
                i as i16
            );
            let next = advance(&y);
            if next == y {
                assert_eq!(k, number(&row[5]));
                assert_eq!(l, field(&row[9]));
                n += 1;
                break;
            }
            y = next;
        }
    }
    assert_eq!(n, 3556);
}

/// Rebuild each conditional transition by 16 assignments, verify all
/// integer boundary equations and sum the common infinite traces.
// Check every hitting probability by summing the sixteen explicit
// assignments. Record the history category separately from the observer.
fn gaps(states: &[Row], edges: &[Vec<usize>], closed: &[usize]) {
    let light: Vec<_> = states.iter().map(|r| field(&r[2])[0]).collect();
    let data = rows("gaps");
    let mut total = 0;
    for (supply, want, den) in [
        ("all", 113, 192),
        ("lit", 103, 637),
        ("unmarked", 23, 735),
        ("marked", 8, 15),
    ] {
        let mut q = Map::new();
        for r in data.iter().filter(|r| r[0] == supply) {
            assert_eq!(number(&r[5]), den);
            let a = number(&r[4]);
            assert!(a <= den && (a as f64 / den as f64 - real(&r[6])).abs() < 1e-12);
            assert!(q
                .insert((number(&r[1]), r[2].as_str()), (a, number(&r[3])))
                .is_none());
        }
        let mut seen = Set::new();
        let mut stack = vec![];
        for i in 0..16 {
            assert_eq!(q[&(i, "Empty")].0, want);
            stack.push((i, "Empty"));
        }
        let mut back = Map::new();
        let mut path = Set::new();
        while let Some(key @ (i, m)) = stack.pop() {
            if !seen.insert(key) {
                continue;
            }
            let mut sum = 0;
            let mut hits = 0;
            for &j in &edges[i] {
                let y = light[j].abs();
                let sampled = match supply {
                    "all" => true,
                    "lit" => y != 0,
                    _ => light[i] == 0 && y != 0,
                };
                let next = if !sampled {
                    m
                } else if supply == "marked" {
                    match (m, y) {
                        ("Empty", 2) => "Single",
                        ("Empty" | "Many", 4) => "Many",
                        _ => "out",
                    }
                } else if y == 2 {
                    if m == "Many" {
                        "out"
                    } else {
                        "Twos"
                    }
                } else {
                    match m {
                        "Empty" => "First",
                        "Twos" => "out",
                        _ => "Many",
                    }
                };
                if next == "out" {
                    sum += den;
                    hits += 1;
                    path.insert(key);
                } else {
                    let k = (j, next);
                    sum += q[&k].0;
                    stack.push(k);
                    back.entry(k).or_insert_with(Set::new).insert(key);
                }
            }
            assert_eq!((sum, hits), (16 * q[&key].0, q[&key].1))
        }
        assert_eq!(seen.len(), q.len());
        let mut work: Vec<_> = path.iter().copied().collect();
        while let Some(k) = work.pop() {
            if let Some(s) = back.get(&k) {
                for &p in s {
                    if path.insert(p) {
                        work.push(p)
                    }
                }
            }
        }
        for (k, (x, _)) in &q {
            assert_eq!(*x != 0, path.contains(k))
        }
        total += seen.len();
    }
    assert_eq!(total, data.len());
    let trials = rows("rises");
    for row in &trials {
        let ids: Vec<_> = row[2].split_whitespace().map(number).collect();
        assert!(ids[0] < 16);
        for v in ids.windows(2) {
            assert!(edges[v[0]].contains(&v[1]));
            if row[1] == "closed" {
                assert_eq!(closed[v[0]], v[1])
            }
        }
        let values = ids.iter().map(|&i| light[i]).collect::<Vec<_>>();
        assert_eq!(values[1..], field(&row[3]));
        let peaks = values
            .windows(2)
            .filter(|w| w[0] == 0 && w[1] != 0)
            .map(|w| w[1])
            .collect::<Vec<_>>();
        assert_eq!(peaks, field(&row[4]));
        let received = field(&row[5]);
        match row[0].as_str() {
            "lost" => assert_eq!(received, [peaks[0], peaks[2]]),
            "replay" => assert_eq!(received, [peaks[0], peaks[0]]),
            _ => assert_eq!(received, peaks),
        }
        // Directly match the messages against all closed cycles with
        // arbitrary omissions. This check knows no reader states.
        for col in [6, 7] {
            let mut current: Set<_> = (0..16).collect();
            let mut answers = vec![];
            for &v in &received {
                let mut visited = Set::new();
                let mut next = Set::new();
                for mut i in current {
                    while visited.insert(i) {
                        let j = closed[i];
                        if light[j] == v && (col == 6 || light[i] == 0) {
                            next.insert(j);
                        }
                        i = j;
                    }
                }
                current = next;
                answers.push(if current.is_empty() {
                    "ruled-out"
                } else {
                    "possible"
                });
            }
            assert_eq!(row[col], answers.join(" "));
        }
    }
    assert_eq!(trials[1][5..], trials[2][5..]);
    assert_ne!(trials[1][4], trials[2][4])
}
fn verdict() {
    let states = rows("graph");
    let raw = states.iter().map(|r| cells(&r[1])).collect::<Vec<_>>();
    let ids: Map<_, _> = raw
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, s)| (s, i))
        .collect();
    assert_eq!(ids.len(), 46);
    let mut edges = vec![vec![]; 46];
    for r in rows("incoming") {
        let i = number(&r[0]);
        let j = number(&r[1]);
        assert_eq!(usize::from(number(&states[i][3]) == j), number(&r[3]));
        for _ in 0..number(&r[2]) {
            edges[i].push(j)
        }
    }
    let mut closes = vec![];
    for (i, s) in raw.iter().enumerate() {
        if i < 16 {
            assert!(s.iter().all(|c| *c == A || *c == B))
        }
        assert_eq!(values(s), field(&states[i][2]));
        let mut next: Vec<_> = (0..16).map(|k| ids[&move_all(s, k, 1)]).collect();
        next.sort_unstable();
        edges[i].sort_unstable();
        assert_eq!(edges[i], next);
        let closed = ids[&advance(s)];
        closes.push(closed);
        assert_eq!(closed, number(&states[i][3]))
    }
    let fixed: Vec<_> = (0..46).map(|i| edges[i].iter().all(|&k| k == i)).collect();
    assert_eq!(fixed.iter().filter(|&&v| v).count(), 4);
    let mut can = fixed.clone();
    for _ in 0..46 {
        can = edges.iter().map(|r| r.iter().any(|&i| can[i])).collect()
    }
    assert!(can.into_iter().all(|x| x));
    gaps(&states, &edges, &closes);
    let curves = rows("curves");
    for (sensor, record) in rows("forever").iter().enumerate() {
        let label: Vec<Vec<i16>> = raw
            .iter()
            .map(|s| {
                let m = values(s);
                match sensor {
                    0 => s.iter().flatten().copied().collect(),
                    1 => m,
                    2 => vec![m[0]],
                    3 => vec![m[0].abs()],
                    4 => vec![i16::from(m[0] != 0)],
                    _ => panic!(),
                }
            })
            .collect();
        let tail: Vec<_> = states.iter().map(|r| number(&r[5 + sensor])).collect();
        for i in 0..46 {
            assert!(tail[i] <= 30);
            if fixed[i] {
                assert_eq!(tail[i], 30)
            }
            let n: usize = edges[i]
                .iter()
                .filter(|&&j| label[i] == label[j])
                .map(|&j| tail[j])
                .sum();
            assert_eq!(n, tail[i] * 16);
        }
        // Enumerate the closed images. Condition a separate vector of
        // 46 chance weights on each distinct word of the requested length.
        for length in 1..=6 {
            let mut images = Map::new();
            for mut i in 0..16 {
                let mut path = vec![];
                for _ in 0..length {
                    i = closes[i];
                    path.push(&label[i])
                }
                *images.entry(path).or_insert(0usize) += 16usize.pow(length as u32);
            }
            let (mut overlap, mut mimic, mut common, mut accepted) = (0, 0, 0, 0);
            for (word, p) in images {
                let mut current = [0; 46];
                current[..16].fill(1usize);
                for &y in &word {
                    let mut next = [0; 46];
                    for i in 0..46 {
                        for &k in &edges[i] {
                            if label[k] == *y {
                                next[k] += current[i]
                            }
                        }
                    }
                    current = next;
                }
                let q: usize = current.iter().sum();
                overlap += q.min(p);
                mimic += q;
                if length == 6 && word[2..].iter().all(|&x| x == word[2]) {
                    let t: u64 = (0..46).map(|i| (current[i] as u64) * tail[i] as u64).sum();
                    common += t.min(30 * p as u64);
                    accepted += t;
                }
            }
            let r = curves
                .iter()
                .find(|r| r[0] == "4" && r[1] == record[0] && number(&r[2]) == length)
                .unwrap();
            assert_eq!([overlap, mimic], [number(&r[4]), number(&r[5])]);
            if length == 6 {
                assert_eq!(
                    [common, accepted],
                    [
                        record[2].parse::<u64>().unwrap(),
                        record[3].parse::<u64>().unwrap()
                    ]
                );
                assert_eq!(record[4].parse::<u64>().unwrap(), 30 * 16u64.pow(7));
            }
        }
    }
}

fn eyes() {
    for r in rows("circuit") {
        let n = number(&r[0]);
        let t = number(&r[2]);
        let levels = field(&r[3]);
        let s = cells(&r[9]);
        assert_eq!(values(&s), levels);
        assert_eq!(
            s.iter().copied().map(energy).sum::<i16>() as usize + number(&r[6]),
            number(&r[7])
        );
        let mut expected = vec![0; n];
        let k = t % n;
        let sign = if (t / n) % 2 == 0 { 1 } else { -1 };
        if k > 0 {
            expected[0] += sign;
            expected[1] -= sign;
            expected[n - k] -= sign;
            expected[(n - k + 1) % n] += sign;
        }
        match r[1].as_str() {
            "one" | "compare" | "hole" | "mirror" => {
                if r[1] == "mirror" {
                    expected[1..].reverse()
                }
                assert_eq!(levels, expected);
                if r[1] == "one" {
                    assert_eq!(number(&r[6]), if k == 0 { 0 } else { 10 })
                }
            }
            "two" if t >= 1 => {
                assert_eq!(levels[0], 2);
                assert_eq!((levels[1], levels[n - 1]), (-1, -1));
                assert_eq!(r[4], "none");
                assert_eq!(r[6], "20")
            }
            _ => {}
        }
    }
    for r in rows("signs") {
        let t = number(&r[1]);
        let v = r[0].as_bytes();
        let stuck = v[..t].windows(2).any(|z| z[0] == z[1]);
        assert_eq!(number(&r[5]), usize::from(stuck));
        assert_eq!(field(&r[7])[1], if v[t - 1] == b'p' { 1 } else { -1 })
    }
    for r in rows("costs") {
        let n = number(&r[2]);
        assert_eq!(number(&r[3]), 2 << n);
        assert_eq!(number(&r[4]), 1 << n);
        assert_eq!(
            number(&r[6]),
            if r[1] == "Compare" { (2 << n) - 4 } else { 0 }
        );
    }
    for r in rows("audition") {
        let n = number(&r[0]);
        let j = number(&r[3]) - 1;
        assert_eq!(number(&r[2]), [1, n - 1, n][j % 3] + (j / 3) * n)
    }
}

fn elasticity() {
    use std::f64::consts::{FRAC_1_SQRT_2, PI};
    for row in rows("twins") {
        let t = number(&row[0]) as f64 * PI / 8.;
        let x = number(&row[1]) as f64 * PI / 4.;
        let m = -x.cos() * (1.5 * t).sin() * (0.5 * t).sin();
        assert!((m - real(&row[2])).abs() < 3e-14);
        assert_eq!(row[2], row[3]);
        if number(&row[0]) % 16 == 0 {
            let difference = real(&row[4]) - real(&row[5]);
            let expected = x.cos() * FRAC_1_SQRT_2 * (1. - (t * 0.75f64.sqrt()).cos());
            assert!((difference - expected).abs() < 4e-14)
        }
    }
    for row in rows("echo_counts") {
        let n = number(&row[0]);
        let t = number(&row[1]);
        let m = n / 2;
        assert_eq!(number(&row[2]), 3usize.pow(m.min(t) as u32));
        let d = t.saturating_sub(m).min(m) as u32;
        let chance = (3f64 / 8.).powi(d as i32) * if t == n { 0.5 } else { 1. };
        assert_eq!(real(&row[6]) / real(&row[7]), chance);
    }
}
fn main() {
    inventory();
    bridge();
    lamps();
    take();
    verdict();
    eyes();
    elasticity();
    println!("Recounted the old packets, both lamp phases, 3,556 masks, 46 hidden states, five inference ceilings, missed observations, reader contacts and optical twins.");
}
