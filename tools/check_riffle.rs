#![forbid(unsafe_code)]
//! Recount Riffle without linking the research library. Each listed table
//! has a schema, row count and regression checksum. A supplied replay
//! must be byte-identical, including all leading zeroes.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};

#[rustfmt::skip]
const FILES:&[(&str,usize,&str,u64)]=&[
    ("ancestry",78,"pairs,before,at_cut,recovered,same,weight,all_weight,all_states,optical",0x7819b6e83222a017),
    ("asynchronous",56,"start,contacts,reachable,unit,missing,at_dark,at_plus,at_minus,optical_288,p_plus,p_dark,share",0xfd4e687609c63d24),
    ("bridge",180,"launch,x,cut,flight,keep,incoming_flux,cold_energy,ordered_light,light,optical,internal,energy,flux",0xab4b1f2f8a051b63),
    ("contacts",4809,"source,target,sector,ways,total,any_switch,first_switch",0xed2203b965e5a9ac),
    ("continuous",1386,"rate,preparation,age,light,flux,energy_mode,energy_flux,share,internal_share",0x9477fffc6b79f1df),
    ("delay",36,"age,view,tv_num,tv_den,accuracy",0xa6cdd2aa1251c82f),
    ("dipoles",16,"sites,layout,birth,draws,step,choices,circuit,prob_birth,prob_shift",0x7707feee9739289e),
    ("drawings",36,"case,step,choice,frame,a,b,c,d,sector,brightness",0x0fcb968e0d492c6c),
    ("edges",1733,"source,target,assignments,ways",0x5d3f7b65c2638157),
    ("encounters",320,"start,keep,steps,spacing,amplitude,share,bins,measured,error",0xff438cd0dc4d1d90),
    ("handed",126,"preparation,hand,bind,age,population,a,b,c,optical,internal,product",0x90413ef7c9d12d25),
    ("lamps",16,"step,lag,a,c,first,second,lit",0x67b42b7e575f36d2),
    ("locations",12,"age,view,outputs,right,ways,accuracy",0x7ac146a3dfb91d35),
    ("movie",36,"reader,steps,num,den,match_probability,uniform_error",0x0e6e6239bc578024),
    ("pairing",16,"layout,sector,offset,lag,states,edges,assignments,neither,near,far,both,changed_sector",0x09dba73b985073fd),
    ("passage",41,"states,orbits,edges,loop_orbits,assignments,expanded,target_mass,step,unit,home,away,waiting,lost,home_floor,home_ceiling",0xd96397b8c596cf86),
    ("paths",56,"case,rule,step,branch,incoming,mask,mobile,optical,internal,bound,signed_sum,events",0x3c44ea9d0ef3c1c4),
    ("products",16,"rule,from,launch_hits,ways,none,one,two,three,old_plus,old_minus,other,source,reverse",0xb2440d9fbc6e975d),
    ("readers",24,"control,step,level,compatible,mixed_likelihood",0xe93450b855546716),
    ("retention",48,"keep,total,view,correct_match,opposite_match,ways,tv_num,tv_den,accuracy,posterior_if_match",0x01a22b8fa6483522),
    ("scans",36,"case,step,branch,arrival,site,mobile,observed,current,cumulative,corrected,true_sum,behind",0x71a817fb3f1506e1),
    ("selection",48,"length,policy,numerator,denominator,probability",0xafb902041d78a764),
    ("shells",489,"frame,a,b,c,d,brightness,sector,weight,flight,pause,from_dark,from_dark_pause,flips,pause_flips",0xf6d7f77b3f5cb38e),
    ("size",60,"sites,copies,slots,log10_match,log10_cycle,first,stationary,uniform_bound",0xac3395884a9bb606),
    ("states",85,"field,a,b,c,d,optical,internal,weight,from_dark,successors",0xf05762776239f25b),
    ("travel",6,"translations,all,aliased,total,probability,brightness_error",0x77611fa90c6499f9),
    ("trough",15,"rate,first_zero,current,first_reverse,negative_light,reverse_share,light_at_pi",0x3b6522bfee3a867b),
    ("wait",9,"age,visit_num,visit_den,seen_num,seen_den,light_num,light_den,at_dark",0xf32b5c0feadb78fb),
    ("widths",34,"sites,layout,classes,even_frames,odd_frames,even_mass,odd_mass,draws,point_plus,point_total,share_num,share_den,return_num,return_den",0xa2224cb43210078d),
    ("windows",64,"mask,sites,views,ambiguous,open,spent,certain_open,certain_spent,errors,ways",0x11ffcfca0529db0a),
    ("wires",30,"case,view,rule,wire,replies,frame,balance",0x1138824ef804b830),
];

type Row = Vec<String>;
type Book = BTreeMap<String, Vec<Row>>;

fn n(s: &str) -> u128 {
    s.parse().unwrap()
}
fn r(s: &str) -> f64 {
    s.parse().unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 2e-11 * b.abs().max(1.), "{a} != {b}")
}
fn ratio(a: u128, b: u128) -> [u128; 2] {
    assert!(b > 0);
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y)
    }
    [a / x, b / x]
}
fn pair(row: &Row, j: usize) -> [u128; 2] {
    [n(&row[j]), n(&row[j + 1])]
}
fn archive(root: &Path) -> Book {
    let found: BTreeSet<_> = fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|f| f.extension().is_some_and(|ext| ext == "csv"))
        .map(|f| f.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect();
    assert_eq!(found, FILES.iter().map(|t| t.0.to_owned()).collect());
    let mut all = Book::new();
    for &(name, count, header, expected) in FILES {
        let file = root.join(format!("{name}.csv"));
        let raw = fs::read(&file).unwrap();
        let checksum = raw.iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(checksum, expected, "{name} changed");
        let text = std::str::from_utf8(&raw).unwrap();
        assert!(text.ends_with('\n') && !text.contains(['\r', '"', '<', '>']));
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some(header));
        let fields = header.split(',').count();
        let mut rows = vec![];
        for line in lines {
            let row: Row = line.split(',').map(str::to_owned).collect();
            assert_eq!(row.len(), fields);
            for v in &row {
                assert!(!v.is_empty() && v.trim() == v);
                if let Ok(x) = v.parse::<f64>() {
                    assert!(x.is_finite())
                }
            }
            rows.push(row);
        }
        assert_eq!(count, rows.len(), "{name}");
        all.insert(name.to_owned(), rows);
    }
    all
}

fn digits(s: &str) -> [u8; 4] {
    let bytes = s.as_bytes();
    if bytes.len() == 4 {
        std::array::from_fn(|i| bytes[i] - b'0')
    } else {
        assert_eq!(bytes.len(), 8);
        std::array::from_fn(|i| {
            assert_eq!(bytes[2 * i] + bytes[2 * i + 1], 2 * b'0' + 4);
            bytes[2 * i] - b'0'
        })
    }
}

fn four(b: &Book) {
    // Each mask labels exactly the eight positive motions. Group by
    // row sums before and after applying a permutation of the slots.
    let mut graph = BTreeMap::new();
    let mut weights = BTreeMap::new();
    for mask in 0..=u16::MAX {
        if mask.count_ones() != 8 {
            continue;
        }
        let mut p = [0u8; 4];
        let mut q = [0u8; 4];
        for i in 0..16 {
            if mask & (1 << i) != 0 {
                p[i / 4] += 1;
                q[(i / 4 + [0, 1, 3, 0][i % 4]) % 4] += 1;
            }
        }
        *graph.entry((p, q)).or_insert(0u128) += 1;
        *weights.entry(p).or_insert(0u128) += 1;
    }
    let a = [4, 0, 4, 0];
    let d = [2; 4];
    let k = |p: [u8; 4]| {
        p.iter()
            .map(|x| u128::from(2 * x.abs_diff(2)).pow(2))
            .sum::<u128>()
    };
    assert_eq!((graph.len(), weights.len()), (1733, 85));
    let mut edges = BTreeMap::new();
    for z in &b["edges"] {
        let (p, q) = (digits(&z[0]), digits(&z[1]));
        assert_eq!(n(&z[3]), weights[&p]);
        assert_eq!(graph[&(q, p)], n(&z[2]));
        assert!(edges.insert((p, q), n(&z[2])).is_none());
    }
    assert_eq!(edges, graph);
    for z in &b["states"] {
        let p = digits(&z[0]);
        assert_eq!(n(&z[5]), k(p));
        assert_eq!(n(&z[5]) + n(&z[6]), 64);
        assert_eq!(n(&z[7]), weights[&p]);
        assert_eq!(n(&z[8]), graph.get(&(d, p)).copied().unwrap_or(0));
    }
    let stationary: u128 = weights.iter().map(|(s, w)| k(*s) * w).sum();
    assert_eq!(ratio(stationary, 12870 * 64), [1, 5]);

    let mut active = BTreeMap::from([(d, 1u128)]);
    let mut unseen = active.clone();
    let mut den = 1;
    for z in &b["wait"] {
        let get = |v| active.get(&v).copied().unwrap_or(0);
        assert_eq!(pair(z, 1), ratio(get(a), den));
        assert_eq!(pair(z, 3), ratio(den - unseen.values().sum::<u128>(), den));
        let light: u128 = active.iter().map(|(p, w)| k(*p) * w).sum();
        assert_eq!(pair(z, 5), ratio(light, den * 64));
        if z[0] == "8" {
            break;
        }
        for (i, v) in [&mut active, &mut unseen].into_iter().enumerate() {
            let mut next = BTreeMap::new();
            for (&(p, q), &w) in &graph {
                let m = v.get(&p).copied().unwrap_or(0);
                if i == 0 || q != a {
                    *next.entry(q).or_default() += m * w * (20736 / weights[&p])
                }
            }
            *v = next;
        }
        den *= 20736;
    }
    for z in &b["movie"] {
        let [p, q] = pair(z, 2);
        let age = n(&z[1]) as u32;
        close(r(&z[5]), p as f64 / q as f64 / 2.);
        if z[0] == "Frame" || z[0] == "Energy" {
            let base: u128 = if z[0] == "Frame" { 1296 } else { 648 };
            assert_eq!([p, q], [1, base.pow(age.div_ceil(2))]);
        }
    }
    for z in &b["delay"] {
        let [p, q] = pair(z, 2);
        close(r(&z[4]), 0.5 + 0.5 * p as f64 / q as f64);
    }
    for z in &b["size"] {
        let (sites, m) = (r(&z[0]), r(&z[1]));
        let logchoose = |half: usize| {
            (1..=2 * half)
                .map(|j| {
                    if j <= half {
                        -(j as f64).log10()
                    } else {
                        (j as f64).log10()
                    }
                })
                .sum::<f64>()
        };
        close(-sites * logchoose((2. * m) as usize), r(&z[3]));
        close(logchoose((2. * m * sites) as usize), r(&z[4]));
        close(r(&z[5]), 5. / (8. * (4. * m - 1.)));
        close(r(&z[6]), (sites - 1.) / (4. * m * sites - 1.));
        assert!(r(&z[7]) >= r(&z[5]));
    }
}

type State = [u8; 4];
type Graph = BTreeMap<State, BTreeMap<State, u128>>;

fn sector(p: State) -> usize {
    usize::from((p[0] + p[2]) % 2)
}

// Encode each local contribution as a decimal column. A destination
// receives at most eight. Keep repeated columns as separate choices.
fn rebuild(b: &Book, pause: bool) -> Graph {
    let destinations = if pause {
        [0, 3, 0, 1, 2, 2]
    } else {
        [1, 3, 3, 1, 2, 2]
    };
    let mut stacks = vec![vec![vec![]; 9]; 4];
    for (i, row) in stacks.iter_mut().enumerate() {
        for bits in 0..64 {
            let mut cost = 0;
            let mut code = 0;
            for (j, d) in destinations.into_iter().enumerate() {
                if bits & (1 << j) != 0 {
                    let w = if j >= 4 { 2 } else { 1 };
                    cost += w;
                    code += w * 10usize.pow(((i + d) % 4) as u32);
                }
            }
            row[cost].push(code);
        }
    }
    let mut graph = Graph::new();
    for z in &b["shells"] {
        let s = digits(&z[0]);
        assert_eq!(s.iter().sum::<u8>(), 16);
        let mut out = [0u32; 8889];
        for &a in &stacks[0][s[0] as usize] {
            for &c in &stacks[1][s[1] as usize] {
                for &d in &stacks[2][s[2] as usize] {
                    for &f in &stacks[3][s[3] as usize] {
                        out[a + c + d + f] += 1
                    }
                }
            }
        }
        let mut row = BTreeMap::new();
        for (mut code, &w) in out.iter().enumerate() {
            if w == 0 {
                continue;
            }
            let t = std::array::from_fn(|_| {
                let q = (code % 10) as u8;
                code /= 10;
                q
            });
            row.insert(t, u128::from(w));
        }
        assert_eq!(row.values().sum::<u128>(), n(&z[7]));
        assert_eq!(sector(s), n(&z[6]) as usize);
        let flags: usize = pause.into();
        assert_eq!(n(&z[8 + flags]), row.len() as u128);
        let crossing: u128 = row
            .iter()
            .filter(|(t, _)| sector(**t) != sector(s))
            .map(|(_, w)| w)
            .sum();
        if !pause {
            assert_eq!(crossing, 0)
        }
        assert_eq!(crossing, n(&z[12 + flags]));
        assert_eq!(row.get(&[4; 4]).copied().unwrap_or(0), n(&z[10 + flags]));
        assert!(graph.insert(s, row).is_none());
    }
    graph
}

fn components(g: &Graph) -> Vec<(usize, u128)> {
    let mut left: BTreeSet<_> = g.keys().copied().collect();
    let mut groups = vec![];
    while let Some(s) = left.pop_first() {
        let mut todo = vec![s];
        let (mut count, mut w) = (0, 0);
        while let Some(i) = todo.pop() {
            count += 1;
            for (j, u) in &g[&i] {
                assert_eq!(*u, g[j][&i]);
                w += u;
                if left.remove(j) {
                    todo.push(*j)
                }
            }
        }
        groups.push((count, w))
    }
    groups
}
fn shell(b: &Book) {
    let g = rebuild(b, false);
    let p = rebuild(b, true);
    assert_eq!(components(&g), [(249, 950854), (240, 950784)]);
    assert_eq!(components(&p), [(489, 1901638)]);
    for z in &b["pairing"] {
        let graph = if z[0] == "Flight" { &g } else { &p };
        let mut cuts = [0; 4];
        for (s, row) in graph {
            if sector(*s) != n(&z[1]) as usize {
                continue;
            }
            for (t, m) in row {
                let read = if z[3] == "0" { s } else { t };
                let j = n(&z[2]) as usize;
                let first = usize::from(s[0] % 2);
                let second = usize::from(read[j] % 2);
                cuts[first + second * 2] += m;
            }
        }
        assert_eq!(cuts, std::array::from_fn(|i| n(&z[7 + i])));
    }
    for z in &b["travel"] {
        // Sum the positive frame probabilities as fractions, without
        // using the production common denominator.
        let times = n(&z[0]) as u32;
        let (mut yes, mut alias) = (0., 0.);
        for (&s, &m) in &g[&[4; 4]] {
            let mut t = s;
            t.rotate_left(2);
            if t == s {
                continue;
            }
            let amb = t.map(|k| k.abs_diff(4)) == s.map(|k| k.abs_diff(4));
            t.rotate_left(1);
            let row = &g[&s];
            let step = row.get(&t).copied().unwrap_or(0) as f64 / row.values().sum::<u128>() as f64;
            let prob =
                m as f64 / 38416. * step.powi(times as i32) * if times > 0 { 2. } else { 1. };
            yes += prob;
            if amb {
                alias += prob
            }
        }
        assert!(n(&z[2]) <= n(&z[1]) && n(&z[1]) <= n(&z[3]));
        close(r(&z[4]), yes);
        close(r(&z[1]) / r(&z[3]), yes);
        close(r(&z[2]) / r(&z[3]), alias);
        if times > 0 {
            close(0.5 * alias / yes, r(&z[5]))
        }
    }
    for z in &b["retention"] {
        let (k, d) = (n(&z[0]), n(&z[1]));
        let (a, c) = ((d + 13 * k).pow(4), (d - k).pow(4));
        assert_eq!(pair(z, 3), [a, c]);
        assert_eq!(n(&z[5]), (14 * d).pow(4));
        close(r(&z[9]), a as f64 / (a + c) as f64);
        if k == 0 || z[2] == "unsigned" {
            assert_eq!(pair(z, 6), [0, 1])
        }
    }
    let mut contacts = Graph::new();
    for z in &b["contacts"] {
        let a = digits(&z[0]);
        let c = digits(&z[1]);
        assert!(contacts.entry(a).or_default().insert(c, n(&z[3])).is_none());
        assert_eq!(sector(a), sector(c));
        assert_eq!(n(&z[4]), 8 * g[&a].values().sum::<u128>());
        assert_eq!(n(&z[6]), u128::from((a[0] + c[0]) % 2));
    }
    assert_eq!(
        components(&contacts),
        [(249, 950854 * 8), (240, 950784 * 8)]
    );
    for (name, first) in [("cold", [8, 0, 8, 0]), ("dark", [4; 4])] {
        let mut probabilities = BTreeMap::from([(first, 1.)]);
        let mut at = 0;
        for z in b["asynchronous"].iter().filter(|z| z[0] == name) {
            while at < n(&z[1]) {
                let mut next = BTreeMap::new();
                for (s, mass) in probabilities {
                    let row = &contacts[&s];
                    let weight = row.values().sum::<u128>() as f64;
                    for (&v, &w) in row {
                        *next.entry(v).or_insert(0.) += mass * (w as f64 / weight)
                    }
                }
                probabilities = next;
                at += 1;
            }
            assert_eq!(probabilities.len(), n(&z[2]) as usize);
            let at_state = |s| probabilities.get(&s).copied().unwrap_or(0.);
            close(at_state([4; 4]), r(&z[10]));
            close(at_state([8, 0, 8, 0]), r(&z[9]));
            assert!(n(&z[4]) < 1_000_000);
        }
    }
}

type Six = [u8; 6];

// Use pairs (0,1),(2,3),(4,5), encode p + 5n, and enumerate all
// populations first. This reverses the ordering used in the solver.
fn sort_pairs(mut v: Six) -> Six {
    for j in [0, 2, 4] {
        if v[j] > v[j + 1] {
            v.swap(j, j + 1)
        }
    }
    if v[2..4] > v[4..6] {
        v.swap(2, 4);
        v.swap(3, 5)
    }
    v
}
fn populations(v: &mut Six, i: usize, left: [u8; 2], out: &mut BTreeSet<Six>) -> usize {
    if i == 6 {
        if left != [0, 0] {
            return 0;
        }
        out.insert(sort_pairs(*v));
        return 1;
    }
    let [p, m] = left;
    let mut count = 0;
    for x in 0..=p {
        for y in 0..=m.min(4 - x) {
            v[i] = x + 5 * y;
            count += populations(v, i + 1, [p - x, m - y], out);
        }
    }
    count
}
fn distribute(site: usize, v: u8) -> Vec<Six> {
    let targets: Vec<_> = (0..6).filter(|j| j / 2 != site / 2).collect();
    let mut out = vec![];
    for plus in 0..16u8 {
        if plus.count_ones() as u8 != v % 5 {
            continue;
        }
        for minus in 0..16u8 {
            if minus & plus != 0 || minus.count_ones() as u8 != v / 5 {
                continue;
            }
            let mut sent = [0; 6];
            for (k, &j) in targets.iter().enumerate() {
                sent[j] = ((plus >> k) & 1) + 5 * ((minus >> k) & 1);
            }
            out.push(sent)
        }
    }
    out
}

fn passage(b: &Book) {
    let mut all = BTreeSet::new();
    assert_eq!(populations(&mut [0; 6], 0, [4, 4], &mut all), 14160);
    assert_eq!(all.len(), 1265);
    let keys: Vec<_> = all.into_iter().collect();
    let home = keys.binary_search(&[0, 0, 6, 6, 6, 6]).unwrap();
    let mut graph = vec![];
    let mut values = vec![[0., 0.]; keys.len()];
    let mut fixed = vec![false; keys.len()];
    let mut index = std::collections::HashMap::new();
    for (i, &k) in keys.iter().enumerate() {
        index.insert(k, i);
    }
    let mut expanded = 0;
    let mut edges = 0;
    for (i, &s) in keys.iter().enumerate() {
        let mut ways = vec![0u32; keys.len()];
        let outgoing: Vec<_> = s
            .iter()
            .enumerate()
            .map(|(j, &c)| distribute(j, c))
            .collect();
        let mut work = vec![[0u8; 6]];
        for parts in outgoing {
            let mut next = Vec::with_capacity(work.len() * parts.len());
            for packet in parts {
                for t in &work {
                    next.push(std::array::from_fn(|j| packet[j] + t[j]))
                }
            }
            work = next;
        }
        let size = work.len();
        expanded += size;
        for v in work {
            ways[index[&sort_pairs(v)]] += 1
        }
        let mut row = vec![];
        for (j, m) in ways.into_iter().enumerate() {
            if m != 0 {
                row.push((j, f64::from(m) / size as f64))
            }
        }
        edges += row.len();
        graph.push(row);
        if let Some(j) = s.iter().position(|&x| x == 3) {
            fixed[i] = true;
            values[i][usize::from(j >= 2)] = 1.;
        }
    }
    assert_eq!((expanded, edges), (4759173, 245654));
    // Backward hitting probabilities with absorbing boundary data.
    // Floating agreement checks the separately certified integer bounds.
    let mut age = 0;
    let mut next = values.clone();
    for z in &b["passage"] {
        while age < n(&z[7]) {
            for (i, row) in graph.iter().enumerate() {
                if fixed[i] {
                    continue;
                }
                let (mut a, mut c) = (0., 0.);
                for &(j, m) in row {
                    a += values[j][0] * m;
                    c += values[j][1] * m
                }
                next[i] = [a, c];
            }
            std::mem::swap(&mut values, &mut next);
            age += 1;
        }
        let unit = n(&z[8]);
        assert_eq!((9..13).map(|j| n(&z[j])).sum::<u128>(), unit);
        for j in 0..2 {
            let h = values[home][j];
            let low = n(&z[9 + j]) as f64 / unit as f64;
            let gap = n(&z[12]) as f64 / unit as f64;
            assert!(h + 1e-13 >= low && h <= low + gap + 1e-13);
        }
    }
    assert_eq!(age, 512);
}

fn masks(b: &Book) {
    // Exhaust all choices of one positive and one negative destination
    // per occupied site. No code reuse with the compressed passage law.
    let v: Vec<_> = [1, 2, 4, 5]
        .into_iter()
        .map(|j| {
            let mut pairs = vec![];
            for p in 0..6 {
                for m in 0..6 {
                    if p != m && p % 3 != j % 3 && m % 3 != j % 3 {
                        pairs.push((p, m))
                    }
                }
            }
            pairs
        })
        .collect();
    let mut raw = BTreeMap::new();
    for mut k in 0..20736 {
        let mut plus = [0i8; 6];
        let mut minus = [0i8; 6];
        for draws in &v {
            let (p, m) = draws[k % 12];
            k /= 12;
            plus[p] += 1;
            minus[m] += 1;
        }
        let mut hits = 0;
        let light: [i8; 6] = std::array::from_fn(|i| {
            if (plus[i], minus[i]) == (3, 0) {
                assert!(i == 0 || i == 3);
                hits += 1;
                0
            } else {
                plus[i] - minus[i]
            }
        });
        *raw.entry((light, hits)).or_insert(0u128) += 1;
    }
    for z in &b["windows"] {
        let mask = n(&z[0]);
        let mut hist = BTreeMap::new();
        for (&(mut field, j), v) in &raw {
            for (i, m) in field.iter_mut().enumerate() {
                if mask & (1 << i) == 0 {
                    *m = 0
                }
            }
            hist.entry(field).or_insert([0u128; 2])[j] += v;
        }
        let mixed = hist.values().filter(|[a, b]| *a != 0 && *b != 0).count();
        assert_eq!(mixed, n(&z[3]) as usize);
        assert_eq!(mixed == 0, mask == 63);
        assert_eq!(n(&z[8]), hist.values().map(|[a, b]| *a.min(b)).sum());
    }
}

fn evidence(b: &Book) {
    for z in &b["bridge"] {
        let keep = r(&z[4]);
        close(r(&z[8]), r(&z[7]) * keep);
        close(r(&z[9]), 0.5 * r(&z[8]).powi(2));
        close(r(&z[9]) + r(&z[10]), r(&z[11]));
        if keep == 0. {
            close(r(&z[11]), r(&z[6]));
            assert_eq!(r(&z[8]), 0.)
        }
    }
    for z in &b["encounters"] {
        close(r(&z[8]), (r(&z[4]) - r(&z[7])).abs());
        if z[6] == "512" {
            assert!(r(&z[8]) < 1.28e-6)
        }
        if z[1] == "0" {
            let h = r(&z[3]);
            let target = if z[0] == "dark" {
                0.
            } else {
                (h.sin() / h).powi(n(&z[2]) as i32)
            };
            close(r(&z[4]), target);
        }
    }
    for z in &b["trough"] {
        let g = r(&z[0]);
        if g >= 2. {
            assert_eq!(z[1], "none");
            assert!(r(&z[6]) > 0.);
        } else {
            let rev = std::f64::consts::PI / (1. - g * g / 4.).sqrt();
            close(r(&z[3]), rev);
            close(r(&z[5]).ln(), -g * rev);
        }
    }
    for z in &b["continuous"] {
        close(r(&z[7]), r(&z[3]).powi(2));
        close(r(&z[7]) + r(&z[8]), 1.);
        if z[1] == "erased" {
            assert_eq!(r(&z[3]), 0.)
        }
        // H >= 0 for all x reduces to checking both extrema of cos(2x).
        assert!(1. + r(&z[5]) + 1e-10 >= 2. * r(&z[7]));
        assert!(1. + 1e-10 >= r(&z[5]));
    }
    for z in &b["handed"] {
        close(r(&z[8]) + r(&z[9]) + r(&z[10]), 2.);
    }
    for k in 0..6 {
        let rows: Vec<_> = b["ancestry"].iter().filter(|z| n(&z[0]) == k).collect();
        assert_eq!(rows.len() as u128, 4 * k + 3);
        assert_eq!(rows.iter().filter(|z| z[4] == "1").count(), 1);
        assert_eq!(rows.iter().map(|z| n(&z[5])).sum::<u128>(), n(&rows[0][6]));
    }
    for z in &b["paths"] {
        assert_eq!(n(&z[7]) + n(&z[8]) + n(&z[9]), 32);
        if z[1] == "Three" {
            close(r(&z[10]), -3. * r(&z[11]));
            assert!(n(&z[11]) <= 1);
        }
    }
    let records = &b["wires"];
    let find = |label: &str, view: &str| {
        records
            .iter()
            .find(|z| z[0] == label && z[1] == view)
            .unwrap()
    };
    for name in ["unasked", "inverted", "opposite", "late"] {
        assert_eq!(find(name, "live")[1..], find("launch", "live")[1..]);
    }
    assert_eq!(find("drawing", "live")[3], "none");
    for name in ["split", "symmetric", "cheap"] {
        assert_eq!(find(name, "live")[4], "original.duplicate");
        assert_eq!(find(name, "fresh")[4], "original");
    }
    for part in b["scans"].chunks_exact(6) {
        let (mut sum, mut flow) = (0., 0.);
        for z in part {
            sum += r(&z[6]);
            close(sum + flow, r(&z[9]));
            flow += r(&z[7]);
        }
        let end = &part[5];
        close(sum + flow, r(&end[10]) + 3. * r(&end[11]));
    }
    for z in &b["lamps"] {
        if z[1] == "0" {
            assert_eq!(z[6], "1")
        } else {
            assert_ne!(z[6], "1")
        }
    }
    for (u, v) in b["readers"][..8].iter().zip(&b["readers"][8..16]) {
        assert_eq!(&u[1..], &v[1..]);
    }
}

fn main() {
    let mut args = env::args_os().skip(1);
    let dir = Path::new("docs/riffle");
    let tables = archive(dir);
    if let Some(path) = args.next() {
        assert!(
            args.next().is_none(),
            "expected at most one replay directory"
        );
        let p = Path::new(&path);
        assert_ne!(
            p.canonicalize().unwrap(),
            dir.canonicalize().unwrap(),
            "supply a fresh replay"
        );
        archive(p);
        for (name, _, _, _) in FILES {
            let f = format!("{name}.csv");
            assert!(
                fs::read(p.join(&f)).unwrap() == fs::read(dir.join(&f)).unwrap(),
                "{name} diverges"
            );
        }
        println!("Replay agrees byte for byte.");
    }
    four(&tables);
    shell(&tables);
    masks(&tables);
    passage(&tables);
    evidence(&tables);
    println!(
        "{} tables, {} rows. Recounted flights, components, masks and backward absorption.",
        tables.len(),
        tables.values().map(Vec::len).sum::<usize>()
    );
}
