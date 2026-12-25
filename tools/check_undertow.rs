#![forbid(unsafe_code)]
//! Check the Undertow archive without linking either physical solver.
//! A fresh measurement directory must additionally be byte-identical.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
const FILES:&[(&str,usize,&str,u64)]=&[
("exchange",645,"case,coupling,ratio,age,light,flux,variance,odd,local,local_rate,signed_local,curvature,total,standing,stream_gap,local_gap,density_gap,quad_error",0xf9a973cd297b95f0),
("aliases",30,"directions,rate,sites,age,light_gap,density_gap,radius_gap,free_peak,free_difference,positive_peak,negative_peak",0xe99997044260f971),
("separation",54,"halvings,flight,age,ideal_gap,corner_gap,direct_gap,sign,distinct_age,port_gap,local_gap",0xea8c9ebbe52d6228),
("aperture",125,"order,length,age,flight,blind_through,light_a,light_b,flux_a,flux_b,record_error,extra_error,histogram_error",0x831c271e1f11ac97),
("bridge",162,"launch,age,translation,ebb,ebb_arcs_equal,ebb_jobs,ebb_price_paid,uniform,hidden,central,central_hidden,optical_gap",0xc5fb31351a164ae2),
("clock",180,"tick,work,clock,first,second_in,second_back,second_net,price,wire",0x132fb3de69f154ce),
("coherent",32,"case,slices,from,to,routed,incident,coherent,other,discrepancy",0xed225ddc9c1a94eb),
("contact",15,"case,launch,x,tick,threshold,price,episodes,wire,clear,clock,load,total,residual",0x7f179fd4030bb963),
("convergence",26,"directions,rate,sites,sign,dark_peak,dark_rotors,onset_sample,peak_energy,retained,returned,second_optical,second_light,max_drift,reversal",0x9325847c175eb47d),
("curves",390,"launch,rate,turn,age,span,site,light,flux,energy_flux,optical,hidden",0x482ad5c7c99e6f0d),
("field",1094,"launch,age,site,light,optical,internal,u0,u1,u2,u3,u4,u5,u6,u7,u8,u9,u10,u11,u12,u13,u14,u15,u16,u17,u18,u19,u20,u21,u22,u23,u24,u25,u26,u27,u28,u29,u30,u31,u32,u33,u34,u35,u36,u37,u38,u39",0xb97ad621d867def7),
("finite",234,"launch,directions,age,stage,sites,error,exact_peak,comb_peak,return_error",0x3fe3097a9f12f9d5),
("flows",23,"case,index,channel,from,to,incoming,back,net,price,paid",0xfe35b5942faa89ca),
("geometry",30,"case,steps,points,clear,clock,load,max_error",0x571dc14abcf04d99),
("histogram",278,"launch,age,x,light,internal,flux,energy_flux,derivative,m3,m4,m5,m6,m7,m8",0x483b541a2c01fc8f),
("launches",6,"launch,length,total,mean,knots",0x1330f5b13d6d82c7),
("locations",910,"sign,age,x,light,p,q,radius",0x77f9c6c7acac9c73),
("passages",24,"launch,x,flight,sheet,light,flux,optical,internal,total,energy_flux",0x35350ad6ad393fcd),
("powers",490,"order,age,ratio,amplitude,energy_fraction,first_derivative_order",0x4d27cb518ea200f4),
("restart",72,"launch,flight,sites,raw,light,energy,flux,energy_flux,uniform_light,uniform_hidden,peak",0x77b61fb157f4a7eb),
("rotors",650,"law,sign,age,optical,internal,rotors,drift,maximum,mean,radius_zero,radius_one,peak",0xc7f06485d8dc4b4c),
("routed",924,"case,age,x,clear,clock,load,light,clear_energy,clock_energy,load_energy,total_energy",0x19f515be60e909e4),
("sphere",75,"rate,age,rows,rays,light_error,flux_error,energy_error,power_error,inside",0xe0af77c1036d4341),
("spread",903,"width,turn,age,amplitude,power,quadrature_gap",0x42bfc796c58798af),
("surface",644,"launch,x,threshold,opens,first,last,load,paid",0xf85f71c185ff6205),
("twins",129,"age,sites,s_at_port,d_at_port,clear_gap,clock_gap,load_gap,channel_energy_gap,clock_flux_gap,clear_flux_gap",0x735738880c45a04d),
("weight",129,"age,uniform,central,tilt,uniform_energy,central_energy,tilt_energy",0xdc55ea1982f16bd4),
("wires",54,"case,view,rule,wire,replies,copies,originals,duplicates",0x42efe6a3855ae30a),
];
struct Table {
    header: Vec<String>,
    data: Vec<Vec<String>>,
}
#[derive(Clone, Copy)]
struct Row<'a> {
    keys: &'a [String],
    cells: &'a [String],
}
impl<'a> Row<'a> {
    fn s(self, k: &str) -> &'a str {
        &self.cells[self.keys.iter().position(|x| x == k).unwrap()]
    }
    fn n(self, k: &str) -> u64 {
        self.s(k).parse().unwrap()
    }
    fn f(self, k: &str) -> f64 {
        self.s(k).parse().unwrap()
    }
    fn sum(self, ks: &str) -> f64 {
        ks.split_whitespace().map(|k| self.f(k)).sum()
    }
}
impl Table {
    fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        self.data.iter().map(|cells| Row {
            keys: &self.header,
            cells,
        })
    }
}
type Book = BTreeMap<&'static str, Table>;
fn read(dir: &Path, compare: bool) -> Book {
    let names: BTreeSet<_> = fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .filter(|x| x.ends_with(".csv"))
        .collect();
    assert_eq!(
        names,
        FILES
            .iter()
            .map(|(file, ..)| format!("{file}.csv"))
            .collect()
    );
    let mut book = Book::new();
    for &(name, count, expected, checksum) in FILES {
        let width = expected.split(',').count();
        let path = dir.join(format!("{name}.csv"));
        let raw = fs::read_to_string(&path).unwrap();
        if compare {
            let original = fs::read_to_string(format!("docs/undertow/{name}.csv")).unwrap();
            if raw != original {
                let same = raw
                    .lines()
                    .zip(original.lines())
                    .take_while(|(a, b)| a == b)
                    .count();
                panic!("{name} differs after {same} equal lines");
            }
        }
        assert!(raw.ends_with('\n'));
        // FNV-1a is only an accidental edit check, separate from the replay.
        let code = raw.as_bytes().iter().fold(0xcbf29ce484222325_u64, |s, &v| {
            (s ^ v as u64).wrapping_mul(0x100000001b3)
        });
        assert_eq!(code, checksum, "{name} changed since review");
        let mut lines = raw.lines().map(|line| {
            let cells = line.split(',').map(str::to_string).collect::<Vec<_>>();
            assert_eq!(cells.len(), width, "{name}");
            for x in &cells {
                assert!(
                    !x.is_empty()
                        && x.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"_.+-/".contains(&c))
                );
                if let Ok(value) = x.parse::<f64>() {
                    assert!(value.is_finite());
                }
            }
            cells
        });
        let header = lines.next().unwrap();
        assert_eq!(header.join(","), expected);
        assert_eq!(header.iter().collect::<BTreeSet<_>>().len(), width);
        let data: Vec<_> = lines.collect();
        assert_eq!(data.len(), count, "{name}");
        book.insert(name, Table { header, data });
    }
    book
}

// Relative for very small work and very large dates. The absolute
// tolerance in near is only for cancellation in order-one accounts.
fn rel(a: f64, b: f64) {
    assert!(a == b || (a - b).abs() <= 2e-10 * b.abs(), "{a} vs {b}");
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 2e-10 * (1. + b.abs()), "{a} vs {b}");
}

// Independent integration in phase coordinates, walking the broken line
// itself. The rectangular flight code uses a primitive instead.
fn sample(v: &[f64], x: f64) -> f64 {
    let i = x.floor() as i64;
    let k = i.rem_euclid(v.len() as i64) as usize;
    let a = x - i as f64;
    v[k] * (1. - a) + v[(k + 1) % v.len()] * a
}
fn visible(v: &[f64], x: f64, t: f64) -> f64 {
    if t < 1e-12 {
        return sample(v, x);
    }
    let mut integral = 0.;
    for j in (x - t).floor() as i64..(x + t).ceil() as i64 {
        let l = (j as f64).max(x - t);
        let r = ((j + 1) as f64).min(x + t);
        integral += (r - l) * (sample(v, l) + sample(v, r)) / 2.;
    }
    integral / (2. * t)
}
fn energy(name: &str) -> f64 {
    match name {
        "A" | "B" => 41. / 3.,
        "P" | "Q" => 4. / 3.,
        "S" | "D" => 8. / 3.,
        _ => panic!("unknown launch"),
    }
}

fn states(b: &Book) {
    let waves: BTreeMap<_, _> = b["launches"]
        .rows()
        .map(|r| {
            let v = r
                .s("knots")
                .split('/')
                .map(|x| x.parse::<f64>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(v.len(), r.n("length") as usize);
            assert_eq!(v.iter().sum::<f64>(), 0.);
            near(r.f("total"), energy(r.s("launch")));
            (r.s("launch"), v)
        })
        .collect();
    for r in b["field"].rows() {
        let name = r.s("launch");
        let t = r.f("age");
        let v = &waves[name];
        near(r.sum("optical internal"), energy(name));
        near(r.f("light"), visible(v, r.f("site"), t));
        assert!(r.f("internal") >= -1e-11 && r.f("optical") >= 0.);
        for (j, u) in r.cells[6..].iter().enumerate() {
            let e = visible(v, v.len() as f64 * j as f64 / 40., t);
            assert!((u.parse::<f64>().unwrap() - e).abs() <= 5.1e-10);
        }
        if t > 0. && (2. * t) % (v.len() as f64) == 0. {
            assert_eq!(r.f("optical"), 0.)
        }
        if t == 6. && name == "P" {
            near(r.f("optical"), 23. / 540.)
        }
        if t == 6. && name == "Q" {
            near(r.f("optical"), 0.)
        }
    }
    for name in ["A", "B"] {
        let mut prev = f64::INFINITY;
        for r in b["bridge"].rows().filter(|r| r.s("launch") == name) {
            let t = r.f("age");
            near(r.sum("uniform hidden"), energy(name));
            near(r.sum("central central_hidden"), energy(name));
            assert!(r.f("central") < prev && r.f("central") > 0.);
            prev = r.f("central");
            if t == 4. {
                near(r.f("ebb"), 5. / 3.);
                assert_eq!(r.n("ebb_arcs_equal"), 1);
                assert_eq!(r.n("ebb_jobs"), u64::from(name == "B"));
                assert!(r.f("optical_gap") > 0.01);
            }
            if t == 2.5 || t == 5. {
                near(r.f("optical_gap"), 0.)
            }
            if t == 2.5 {
                assert!(r.f("uniform") > 5.)
            }
            if t == 5. {
                assert_eq!(r.f("uniform"), 0.)
            }
            if t == 5.5 {
                assert!(r.f("optical_gap") > 0.005)
            }
        }
    }
    for r in b["passages"].rows() {
        let w = &waves[r.s("launch")];
        let a = if r.s("sheet") == "intact" {
            visible(w, r.f("x"), r.f("flight") + w.len() as f64 / 2.)
        } else {
            0.
        };
        near(a, r.f("light"));
        near(a * a / 2., r.f("optical"));
        near(r.sum("internal optical"), r.f("total"));
    }
    for r in b["histogram"].rows() {
        let name = r.s("launch");
        let v = &waves[name];
        let t = r.f("age");
        near(r.f("internal"), energy(name) / v.len() as f64);
        near(r.f("derivative"), sample(v, r.f("x") + t) / t);
        for n in 3_i32..=8 {
            let mut sum = 0.;
            for (i, &a) in v.iter().enumerate() {
                let d = v[(i + 1) % v.len()];
                sum += if a == d {
                    a.powi(n)
                } else {
                    (d.powi(n + 1) - a.powi(n + 1)) / (d - a) / (n + 1) as f64
                }
            }
            near(r.f(&format!("m{n}")), sum / v.len() as f64);
        }
    }
    for r in b["restart"].rows() {
        for k in [
            "raw",
            "light",
            "energy",
            "flux",
            "energy_flux",
            "uniform_light",
            "uniform_hidden",
        ] {
            assert!(r.f(k) < 5e-13)
        }
    }
    for r in b["finite"].rows().filter(|r| r.s("stage") != "fixed") {
        assert!(r.f("return_error") < 1e-12);
        near(r.f("exact_peak"), 0.);
        assert!(r.f("comb_peak") > 0.99)
    }
    for r in b["aperture"].rows() {
        let h = r.f("blind_through");
        if r.f("flight") <= h {
            assert!(r.f("record_error") < 2e-14 && r.f("extra_error") > 1e-8)
        }
        if r.f("flight") == h + 1. {
            near(r.f("light_a") - r.f("light_b"), 0.5 / r.f("age"))
        }
    }
    for r in b["powers"].rows() {
        near(r.f("energy_fraction"), r.f("amplitude").powi(2));
        if r.f("ratio") == 1. {
            assert_eq!(r.f("amplitude"), 0.)
        }
        if r.f("ratio") == 1.5 {
            rel(
                r.f("amplitude"),
                (-2. / (3. * std::f64::consts::PI)).powi(r.n("order") as i32),
            )
        }
    }
    let mut prev = f64::INFINITY;
    for r in b["weight"].rows() {
        assert!(r.f("central") > 0. && r.f("central") < prev && r.f("tilt") > 0.);
        prev = r.f("central");
    }
    for r in b["curves"].rows() {
        let v = &waves[r.s("launch")];
        near(r.f("light"), visible(v, r.f("site"), r.f("span")));
        near(r.sum("optical hidden"), energy(r.s("launch")));
        if r.f("turn") == 0.5 {
            near(r.f("optical"), 0.);
            near(r.f("flux"), 0.);
            near(r.f("energy_flux"), 0.);
        }
        if r.f("turn") == 1. {
            near(r.f("hidden"), 0.)
        }
    }
    for r in b["spread"].rows() {
        assert!(r.f("quadrature_gap") < 2e-11);
        near(r.f("power"), r.f("amplitude").powi(2));
        if r.f("width") > 0. && r.f("age") > 0. {
            assert!(r.f("power") > 0. && r.f("power") < 1.)
        }
    }
    let mut witnesses = (None, None, None);
    for r in b["separation"].rows() {
        let n = r.n("halvings");
        let s = 2f64.powi(-(n as i32));
        rel(r.f("corner_gap"), 8. * s.powi(5) / (15. * (8. + s).powi(2)));
        rel(r.f("corner_gap"), r.f("ideal_gap"));
        assert!(r.f("corner_gap") > 0.);
        if r.f("direct_gap") == 0. {
            witnesses.0.get_or_insert(n);
        }
        if r.f("direct_gap") < 0. {
            witnesses.1.get_or_insert(n);
        }
        if r.n("distinct_age") == 0 {
            witnesses.2.get_or_insert(n);
        }
    }
    assert_eq!(witnesses, (Some(17), Some(28), Some(50)));
    let mut misses = 0;
    for r in b["sphere"].rows() {
        let hit = ["light_error", "flux_error", "energy_error", "power_error"]
            .iter()
            .all(|k| r.f(k).abs() < 6e-4);
        assert_eq!(hit, r.n("inside") == 1);
        if r.n("rows") == 320 {
            assert!(hit)
        }
        if r.n("rows") == 160 && !hit {
            misses += 1;
            assert_eq!(r.f("rate"), 0.)
        }
    }
    assert_eq!(misses, 1);
}

fn label(v: &str) -> &str {
    if v.is_empty() {
        "-"
    } else {
        v
    }
}
fn ports(b: &Book) {
    let find = |s: &str| b["contact"].rows().find(|r| r.s("case") == s).unwrap();
    for r in b["contact"].rows() {
        let name = r.s("case");
        near(r.sum("clear clock load"), energy(r.s("launch")));
        let mut wire = String::new();
        let (mut clock, mut load, mut count) = (0., 0., 0);
        for e in b["flows"].rows().filter(|e| e.s("case") == name) {
            assert_eq!(e.n("index"), count);
            count += 1;
            assert!(e.f("from") < e.f("to") && e.f("incoming") >= 0. && e.f("back") >= 0.);
            near(e.f("net"), e.f("incoming") - e.f("back"));
            let hit = e.f("net") >= r.f("price");
            assert_eq!(hit, e.n("paid") == 1);
            if hit {
                wire.push_str(e.s("channel"))
            }
            if e.s("channel") == "T" {
                clock += e.f("net")
            } else {
                load += e.f("net")
            }
            assert!(clock >= -1e-10 && load >= -1e-10 && clock + load <= r.f("total") + 1e-10);
            if name == "one" {
                near(e.f("from"), 17. / 3.);
                near(e.f("to"), 6.);
            }
            if matches!(name, "single_tick" | "double_peak") && e.s("channel") == "T" {
                near(e.f("from"), (29. - 41_f64.sqrt()) / 20.);
                near(e.f("to"), (29. + 41_f64.sqrt()) / 20.)
            }
            if name == "double_peak" && e.s("channel") == "W" {
                near(e.f("from"), 10. + (1. + 33_f64.sqrt()) / 8.);
                near(e.f("to"), 12. + (65_f64.sqrt() - 1.) / 8.)
            }
        }
        near(clock, r.f("clock"));
        near(load, r.f("load"));
        assert_eq!(count, r.n("episodes"));
        assert_eq!(r.s("wire"), label(&wire));
    }
    near(find("one").f("load"), 19. / 648.);
    near(find("double_peak").f("clock"), 107. * 41_f64.sqrt() / 8000.);
    assert!(find("double_peak").f("load") >= 25. / 396.);
    near(
        find("single_tick").f("clock"),
        find("double_peak").f("clock"),
    );
    for (s, w) in [
        ("quiet", "-"),
        ("miss", "-"),
        ("clock", "TW"),
        ("repeat", "WW"),
        ("cheap", "TWW"),
        ("single_tick", "T"),
        ("double_peak", "TW"),
    ] {
        assert_eq!(find(s).s("wire"), w)
    }
    for r in b["coherent"].rows() {
        near(r.sum("coherent other"), r.f("incident"));
        assert!(r.f("other") >= 0. && r.f("coherent") >= 0.);
        if r.n("slices") == 128 {
            assert!(r.f("discrepancy") < 1e-8);
            if r.s("case") == "one" {
                near(r.f("coherent"), 0.01368947498148)
            }
        }
    }
    for r in b["geometry"].rows() {
        let a = find(r.s("case"));
        let error = ["clear", "load", "clock"]
            .iter()
            .map(|k| (a.f(k) - r.f(k)).abs())
            .fold(0., f64::max);
        near(error, r.f("max_error"));
        if r.n("steps") == 512 {
            assert!(error < 2e-4)
        }
    }
    for r in b["clock"].rows() {
        near(r.f("second_in") - r.f("second_back"), r.f("second_net"));
        near(r.f("first"), 0.19217180687992);
        if r.f("price") == 1. / 32. && (0.08..=0.54).contains(&r.f("tick")) {
            assert_eq!(r.s("wire"), "TW")
        }
    }
    for r in b["surface"].rows() {
        assert_eq!(r.n("opens") == 0, r.s("first") == "none");
        assert!(r.n("paid") <= r.n("opens"))
    }
    for r in b["twins"].rows() {
        near(r.f("clock_gap"), 0.);
        near(r.f("clock_flux_gap"), 0.);
        if r.f("age") == 8. {
            near(r.sum("clear_gap load_gap channel_energy_gap"), 0.);
            assert!(r.f("clear_flux_gap") >= 0.24)
        }
        if r.f("age") == 12. {
            near(r.f("s_at_port"), 0.);
            near(r.f("d_at_port"), -1. / 6.)
        }
    }
    for r in b["routed"].rows() {
        near(r.sum("clear clock load"), r.f("light"));
        near(
            r.sum("clear_energy clock_energy load_energy"),
            r.f("total_energy"),
        );
    }
    for r in b["wires"].rows() {
        let input = find(r.s("case")).s("wire");
        let seq = if r.s("view") == "fresh" {
            input.split_once('W').unwrap().1
        } else {
            input
        };
        assert_eq!(seq, r.s("wire"));
        let mut acted = false;
        let mut ticks = 0;
        let mut responses = vec![];
        for ch in seq.chars() {
            match ch {
                'T' => {
                    ticks += 1;
                    if !acted && Some(ticks) == r.s("rule").parse::<usize>().ok() {
                        acted = true;
                        responses.push("copy")
                    } else {
                        responses.push("wait")
                    }
                }
                'W' => {
                    responses.push(if acted { "duplicate" } else { "original" });
                    acted = true
                }
                '-' => assert_eq!(seq, "-"),
                _ => panic!("unknown letter"),
            }
        }
        assert_eq!(r.s("replies"), label(&responses.join(".")));
    }
}

fn mechanics(b: &Book) {
    for r in b["rotors"].rows() {
        near(r.sum("optical internal rotors"), 0.5 + 2f64.powi(-20));
        assert!(r.f("drift").abs() < 1e-12);
        if r.s("law") == "motor" {
            if r.f("age") <= 1. {
                assert_eq!(r.f("rotors"), 0.)
            }
            if r.f("age") == 1.25 {
                let (a, b) = if r.f("sign") > 0. {
                    ("radius_zero", "radius_one")
                } else {
                    ("radius_one", "radius_zero")
                };
                assert!(r.f(a) > 1e-3 && r.f(b) == 0.);
            }
        }
    }
    for r in b["convergence"].rows() {
        assert_eq!(r.n("sites"), 4 * r.n("rate") * r.n("directions"));
        assert!(r.f("dark_peak") < 1e-13 && r.f("dark_rotors") == 0.);
        rel(r.f("peak_energy"), r.sum("retained returned"));
        assert!(r.f("returned") > 0. && r.f("retained") > 0. && r.f("second_light") > 1e-6);
        assert!(r.f("max_drift") < 1e-12 && r.f("reversal") < 1e-12)
    }
    for r in b["aliases"].rows() {
        let n = r.n("directions");
        let eta = 1. / 1024.;
        if r.f("age") == 1. {
            near(r.f("light_gap"), 0.);
            near(r.f("radius_gap"), 0.);
            near(r.f("density_gap"), if n == 4 { eta } else { 0. })
        }
        if r.f("age") == 2. {
            near(r.f("free_peak"), if n == 4 || n == 6 { eta } else { 0. });
            assert!(r.f("light_gap") > 1e-6);
        }
    }
    for r in b["locations"].rows() {
        near(r.f("radius"), r.f("p").hypot(r.f("q")));
        if r.f("age") == 1. {
            near(r.f("light"), 0.);
            near(r.f("radius"), 0.)
        }
    }
}

// The solver integrates streams. Here the product of two cosines reduces
// to their sum and difference frequencies, including the prepared run.
fn exchange(book: &Book) {
    let s = |x: f64| if x.abs() < 1e-8 { 1. } else { x.sin() / x };
    let ds = |x: f64| {
        if x.abs() < 1e-8 {
            -x / 3.
        } else {
            (x.cos() - s(x)) / x
        }
    };
    let dds = |x: f64| {
        if x.abs() < 1e-8 {
            -1. / 3.
        } else {
            -s(x) - 2. * ds(x) / x
        }
    };
    // Each entry is a cosine's weight, argument at speed one and
    // derivative of that argument. Integrate its square by pair products.
    let moments = |terms: &[(f64, f64, f64)]| {
        let mut square = 0.;
        let mut rate = 0.;
        for &(a, x, v) in terms {
            for &(b, y, u) in terms {
                square += a * b * (s(x - y) + s(x + y)) * 0.5;
                rate += a * b * ((v - u) * ds(x - y) + (v + u) * ds(x + y)) * 0.5;
            }
        }
        (square, rate)
    };
    let z0 = 4.493409457909064;
    let q = -s(z0);
    near(ds(z0), 0.);
    for (i, row) in book["exchange"].rows().enumerate() {
        let k = row.f("coupling");
        let j = i / 129;
        assert_eq!(
            row.s("case"),
            ["free", "weak", "touch", "strong", "prepared"][j]
        );
        near(k, [0., 0.25, q.sqrt(), 0.5, q.sqrt()][j]);
        let r = (i % 129) as f64 / 32.;
        near(row.f("ratio"), r);
        let w = (1. + k * k).sqrt();
        let d = k * k / (w * w);
        let h = 1. - d;
        let z = r * z0;
        near(row.f("age"), z / w);
        near(row.f("total"), 1.);
        near(row.f("light").powi(2) + row.sum("variance odd local"), 1.);
        assert!(row.f("quad_error") < 2.1e-11);
        let mut wave = d + h * s(z);
        let mut slope = h * ds(z);
        let mut curve = h * dds(z);
        let mut g = vec![(1., 0., 0.), (-1., z, w)];
        let mut a = vec![(d, 0., 0.), (h, z, w)];
        if j == 4 {
            let y = z - z0;
            wave -= 2. * h * d * (1. - s(z0) - s(y) + (s(z0 + y) + s(z0 - y)) * 0.5);
            slope -= 2. * h * d * (-ds(y) + (ds(z0 + y) - ds(z0 - y)) * 0.5);
            curve -= 2. * h * d * (-dds(y) + (dds(z0 + y) + dds(z0 - y)) * 0.5);
            g = vec![
                (1. - 2. * h, 0., 0.),
                (2. * h, z0, 0.),
                (-h, z, w),
                (-2. * d, y, w),
                (d, y - z0, w),
            ];
            a = vec![
                (d - 2. * h * d, 0., 0.),
                (2. * h * d, z0, 0.),
                (h * h, z, w),
                (2. * h * d, y, w),
                (-h * d, y - z0, w),
            ];
            near(row.f("standing"), -d);
            if r == 1. {
                near(row.f("stream_gap"), 0.);
                near(row.f("density_gap"), 0.);
                near(row.f("flux"), 0.);
                near(row.f("local"), q * (3. + q) / (2. * (1. + q)));
                assert!(row.f("local_gap") > 1.5);
            }
            if r == 2. {
                near(row.f("light"), -2. * d);
            }
        } else {
            let c2 = (1. + s(2. * z)) * 0.5;
            near(row.f("variance"), h * h * (c2 - s(z).powi(2)));
            near(row.f("odd"), h * (1. - c2));
            near(row.f("local"), h * d * (1. - 2. * s(z) + c2));
            near(row.f("standing"), d);
            near(row.f("stream_gap"), 0.);
            if j == 2 && r == 2. {
                near(row.f("light"), q)
            }
        }
        near(row.f("light"), wave);
        near(row.f("flux"), -w * slope);
        near(row.f("curvature"), w * w * curve);
        near(
            row.f("signed_local"),
            k * h * g.iter().map(|(b, x, _)| b * s(*x)).sum::<f64>(),
        );
        let (g2, rate) = moments(&g);
        let (a2, _) = moments(&a);
        near(row.f("local_rate"), d * h * rate);
        near(row.f("local"), d * h * g2);
        near(row.f("variance"), a2 - wave * wave);
        near(row.f("odd"), 1. - a2 - d * h * g2);
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let fresh = args.next();
    assert!(args.next().is_none());
    let b = read(
        Path::new(fresh.as_deref().unwrap_or("docs/undertow")),
        fresh.is_some(),
    );
    states(&b);
    ports(&b);
    mechanics(&b);
    exchange(&b);
    println!(
        "Undertow — {} tables, {} rows verified{}",
        b.len(),
        b.values().map(|t| t.data.len()).sum::<usize>(),
        if fresh.is_some() {
            " against the archive"
        } else {
            ""
        }
    );
}
