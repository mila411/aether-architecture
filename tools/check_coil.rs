#![forbid(unsafe_code)]
//! Check the scientific claims against the archive and, optionally, a fresh
//! set of tables. Exact comparison includes the binary sections. The
//! --claims mode is useful when diagnosing cross-platform differences.
mod coil_dark;
pub mod compare_tables;
#[path = "../research/aether-coil/src/tail.rs"]
mod tail;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};

const FILES:&[(&str,usize,&str)]=&[
    ("after", 108, "n,collect,slot,start,end,work,impulse,centre,core,middle_l,middle_r"),
    ("aperture", 261, "scan,n,cut,mass,energy,drag,yield_speed,flight,clearance,edge,visits,last_exit,rows,samples,first_difference,left,escaped,closed,first,second,spacing,sign_a,sign_b,work_a,work_b,work_total,centre_a,centre_b,length_a,length_b,direct_mismatch,mirror_mismatch,pair_mismatch,mirror_error,mirror,complete_same,mid_l,mid_r,energy_error,p_error"),
    ("brackets", 14, "n,path,mark,low,high,work_low,margin_low,margin_high,checks,reversals"),
    ("budgets", 154, "case,n,tick,light,caught,work,front,back,guide_a,guide_b,slip_a,slip_b,axial,px_a,pz_a,px_b,pz_b,emitted_a,emitted_b,miss_a,miss_b,energy_error,p_error,x_error,route_error"),
    ("captures", 76, "n,collect,actual_tick,cut,visits,work,after,caught,px,pz,closed,mid_l,mid_r,positive,negative,seal,error,energy_error,p_error"),
    ("certificates", 9, "n,drag,time,light,positive,ticks,conflicts,ambiguous,upper,lower,excess,infinite,quiet,future"),
    ("clients", 30, "case,cut,n,load,visits,closed,work,escaped,planes,octets,prefix,identical,exhausted,wake,dial"),
    ("cycles", 5, "n,drag,last,closed,over_1e_6,over_1e_12,over_1e_16,final_bill,work,round,repeat,ended,error,nominal_in_cycle,unmoved_in_cycle"),
    ("decay", 1728, "n,drag,number,tick,work,sites,core,x"),
    ("duration", 210, "case,n,cut,visits,closed,open,mid_l,mid_r,positive,negative,last,work,light,skin,guide,escaped,span,transverse,limit,complete,px_floor,energy_error,p_error,route_error,ended"),
    ("field", 1061, "case,tick,x0,x1,x2,x3,x4,x5,x6,x7,x8,x9,x10,x11,x12,x13,x14,x15,x16,x17,x18,x19,x20,x21,x22,x23,x24,x25,x26,x27,x28,x29,x30,x31,x32,x33,x34,x35,x36,x37,x38,x39,x40,x41,x42,x43,x44,x45,x46,x47,x48,x49,x50,x51,x52,x53,x54,x55,x56,x57,x58,x59,x60,x61,x62,x63,x64,x65,x66,x67,x68,x69,x70,x71,x72,x73,x74,x75,x76,x77,x78,x79,x80,x81,x82,x83,x84,x85,x86,x87,x88,x89,x90,x91,x92,x93,x94,x95,x96,x97,x98,x99,x100,x101,x102,x103,x104,x105,x106,x107,x108,x109,x110,x111,x112,x113,x114,x115,x116,x117,x118,x119,x120,x121,x122,x123,x124,x125,x126,x127"),
    ("fits", 42, "n,energy,path,ideal,cross,square,m16_measured,m16_predicted,scaled_delay1,scaled_delay2,scaled_delay16"),
    ("frontier", 8, "n,energy,ideal,m1,m2,cross,square"),
    ("gauge", 754, "study,path,n,offset,flight,mass,energy,tap,closed,first,second,sign_a,sign_b,work_a,work_b,x_a,x_b,estimate,error,closest_cell,work,escaped,light,energy_error,p_error"),
    ("marks", 936, "case,n,number,start,end,sign,sites,work,impulse,absolute,centre,core,middle_l,middle_r,peak"),
    ("masses", 165, "n,path,arm_a,arm_b,offset_cells,mass_a,mass_b,energy,price,first_out,across,at_b,last_out,first_loss,returned,skin,back,guide,p_z,work,guide_law_error,p_law_error,lower,span,lead_b,mean_b,sd_b,k_e4,energy_error,p_error,x_error"),
    ("material", 6, "n,ideal,cross,square,m1,m4,m16,loss,steering,p0,pg,symmetry,g_odd_error,v_even_error,even_square,odd_square"),
    ("moving", 6, "n,ideal,cross,square,m1,m4,m16,loss,steering,p0,pg,symmetry,g_odd_error,v_even_error,even_square,odd_square,mean_delay,delay_span,delay_symmetry,shift_area,shift_moment_error,floor"),
    ("pixels", 226, "case,tick,site,impulse,work"),
    ("quiet", 199, "study,n,drag,sampling,bias,dose,clearance,threshold,flight,visits,exit,light,closed,positive,centre_l,centre_r,start_a,start_b,work_a,work_b,x_a,x_b,direct,flipped,paired,peak,total,quiet,next_peak,margin,closed40,extra,energy_error,p_error"),
    ("recovery", 153, "n,path,arm_a,arm_b,offset_cells,mass_a,mass_b,energy,price,first_out,across,at_b,last_out,first_loss,returned,skin,back,guide,p_z,work,guide_law_error,p_law_error,lower,span,lead_b,mean_b,sd_b,k_e4,energy_error,p_error,x_error"),
    ("refined", 24, "n,path,arm_a,arm_b,offset_cells,mass_a,mass_b,energy,price,first_out,across,at_b,last_out,first_loss,returned,skin,back,guide,p_z,work,guide_law_error,p_law_error,lower,span,lead_b,mean_b,sd_b,k_e4,energy_error,p_error,x_error"),
    ("registration", 150, "n,path,arm_a,arm_b,offset_cells,mass_a,mass_b,energy,price,first_out,across,at_b,last_out,first_loss,returned,skin,back,guide,p_z,work,guide_law_error,p_law_error,lower,span,lead_b,mean_b,sd_b,k_e4,energy_error,p_error,x_error"),
    ("sections", 1061, "case,tick,light,faces,bends,arms,span_light,motion,steering,work,escape,width,closed,visits,in_a,in_b,pressed,energy_error,p_error"),
    ("states", 272, "case,n,cut,visits,closed,open,mid_l,mid_r,work,first,second,centre_a,centre_b,flight,reading,light,skin,guide,escaped,transverse,limit,span,slip_a,slip_b,ended,energy_error,p_error,x_error,route_error"),
    ("symmetry", 136, "study,n,drag,sampling,bias,dose,clearance,threshold,flight,visits,exit,light,closed,positive,centre_l,centre_r,start_a,start_b,work_a,work_b,x_a,x_b,direct,flipped,paired,peak,total,quiet,next_peak,margin,closed40,extra,energy_error,p_error"),
    ("tail_inputs", 7680, "n,drag,time,i,front_r,front_l,back_r,back_l"),
    ("taps", 395, "n,path,tap,first,second,peak_a,peak_b,t_a,t_b,i_a,i_b,w_a,w_b,escaped,error"),
    ("visits", 655, "case,n,port,local_visit,start,end,energy,centroid,sd"),
    ("yielding", 28, "n,path,arm_a,arm_b,offset_cells,mass_a,mass_b,energy,price,first_out,across,at_b,last_out,first_loss,returned,skin,back,guide,p_z,work,guide_law_error,p_law_error,lower,span,lead_b,mean_b,sd_b,k_e4,energy_error,p_error,x_error"),
];

#[derive(Clone)]
struct Row(BTreeMap<String, String>);
impl Row {
    fn text(&self, key: &str) -> &str {
        &self.0[key]
    }
    fn x(&self, key: &str) -> f64 {
        let v = self.text(key).parse::<f64>().unwrap();
        assert!(v.is_finite());
        v
    }
    fn num(&self, key: &str) -> usize {
        self.text(key).parse().unwrap()
    }
    fn matches(&self, keys: &[(&str, &str)]) -> bool {
        keys.iter().all(|(k, v)| self.text(k) == *v)
    }
}

struct Book(BTreeMap<String, Vec<Row>>);
impl Book {
    fn get(&self, name: &str) -> &[Row] {
        &self.0[name]
    }
    fn one(&self, name: &str, keys: &[(&str, &str)]) -> &Row {
        let mut found = self.get(name).iter().filter(|r| r.matches(keys));
        let r = found
            .next()
            .unwrap_or_else(|| panic!("missing {name} {keys:?}"));
        assert!(found.next().is_none(), "ambiguous {name} {keys:?}");
        r
    }
}

fn exact(_: &str, _: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    if a == b {
        Ok(0.)
    } else {
        Err("exact reproduction differs")
    }
}
fn load(path: &Path, compare: bool) -> Book {
    let mut tables = BTreeMap::new();
    let mut total = 0;
    let saved = Path::new("docs/coil");
    let names = fs::read_dir(path)
        .unwrap()
        .map(|x| x.unwrap().path())
        .filter(|q| q.extension().is_some_and(|ext| ext == "csv"))
        .map(|x| x.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        names,
        FILES.iter().map(|q| q.0.to_owned()).collect(),
        "unexpected table set"
    );
    for &(name, n, header) in FILES {
        let file = format!("{name}.csv");
        let data = fs::read_to_string(path.join(&file)).unwrap();
        assert!(data.ends_with('\n'));
        if compare {
            let original = fs::read_to_string(saved.join(&file)).unwrap();
            compare_tables::table(exact, name, n, &original, &data)
                .unwrap_or_else(|e| panic!("{name} {e}"));
            assert!(
                data.as_bytes() == original.as_bytes(),
                "different line endings in {name}"
            );
        }
        let mut lines = data.lines();
        assert_eq!(lines.next(), Some(header), "{name}");
        let keys = header.split(',').collect::<Vec<_>>();
        let mut rows = Vec::new();
        for line in lines {
            let cells = line.split(',').collect::<Vec<_>>();
            assert_eq!(cells.len(), keys.len(), "{name}");
            let mut r = BTreeMap::new();
            for (&key, x) in keys.iter().zip(cells) {
                assert!(!x.is_empty());
                if name == "tail_inputs" && key.contains('_') {
                    assert_eq!(x.len(), 16);
                    assert!(f64::from_bits(u64::from_str_radix(x, 16).unwrap()).is_finite());
                } else if !(matches!(key, "case" | "path" | "study" | "sampling" | "scan")
                    || key == "dial" && matches!(x, "UNREADABLE" | "pending"))
                {
                    assert!(
                        x.parse::<f64>().is_ok_and(f64::is_finite),
                        "{name} {key} {x}"
                    );
                }
                assert!(r.insert(key.to_string(), x.to_string()).is_none());
            }
            rows.push(Row(r));
        }
        assert_eq!(rows.len(), n, "{name} row count");
        total += n;
        tables.insert(name.to_string(), rows);
    }
    println!(
        "{} tables with {total} rows in {}",
        FILES.len(),
        path.display()
    );
    Book(tables)
}

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} != {b} within {tol}")
}
fn recovery(b: &Book) {
    for file in ["masses", "recovery", "refined", "registration", "yielding"] {
        for r in b.get(file) {
            let e = r.x("energy");
            let a = r.x("first_out");
            let t = r.x("across");
            let q = r.x("at_b");
            let w = r.x("work");
            let k = r.x("skin");
            let d = r.x("guide");
            near(r.x("price"), e + e * e / 1024., 1e-15);
            near(e, r.x("last_out") + k + w + d, 1e-13 * e);
            assert!(k > 0. && k >= r.x("p_z").powi(2) / 64.);
            near(k / e.powi(4), r.x("k_e4"), 1e-10);
            if r.text("path") == "open" {
                // One sum groups by illuminated plane and the other by cell.
                near(a, r.x("last_out"), 2. * f64::EPSILON * e);
                continue;
            }
            let price = if r.text("path") == "fixed" {
                0.
            } else {
                ((a * a + t * t) / r.x("mass_a") + (t * t + q * q) / r.x("mass_b")) / 128.
            };
            near(d, price, 1e-13 * e);
            near(d, a - q, 1e-13 * e);
            near(8. * r.x("p_z"), k + w + 2. * d, 1e-12 * e);
            near(r.x("returned"), (r.x("last_out") - q) / (e - a), 1e-10);
        }
    }
    let reg = |shift| {
        b.one(
            "registration",
            &[("path", "free"), ("n", "64"), ("offset_cells", shift)],
        )
    };
    let centre = reg("0");
    near(centre.x("skin"), 4.371846175e-8, 1e-16);
    assert!(centre.x("returned") > 0.99998 && centre.x("guide") > 2700. * centre.x("skin"));
    assert!(
        reg("-1").x("skin") > 400. * centre.x("skin")
            && reg("1").x("skin") > 560. * centre.x("skin")
    );
    let f = |path: &str| b.one("fits", &[("n", "512"), ("path", path)]);
    for path in ["free", "material"] {
        let r = f(path);
        near(r.x("m16_predicted"), r.x("m16_measured"), 1e-10);
        assert!(r.x("cross") < 0.);
    }
    near(
        f("free").x("scaled_delay1"),
        b.one("moving", &[("n", "256")]).x("mean_delay"),
        1e-7,
    );
    let projected = b.one("material", &[("n", "256")]);
    near(
        -2. * projected.x("square") / projected.x("cross"),
        9.525,
        0.001,
    );
    for x in b.get("frontier") {
        let n = x.num("n");
        let illum = x.x("energy");
        let terms = |path: &str, m: f64| {
            b.get("refined")
                .iter()
                .find(|r| {
                    r.num("n") == n
                        && r.x("energy") == illum
                        && r.text("path") == path
                        && r.x("mass_a") == m
                })
                .unwrap()
                .x("k_e4")
        };
        let i = terms("fixed", 16.);
        near(
            x.x("cross"),
            4. * (terms("free", 2.) - i) - (terms("free", 1.) - i),
            1e-16,
        );
        assert_eq!(x.x("cross") > 0., n >= 1024);
    }
    let c = |n: usize| {
        b.get("frontier")
            .iter()
            .find(|r| r.num("n") == n && r.x("energy") == 1. / 16384.)
            .unwrap()
            .x("cross")
    };
    let limit = b.one("moving", &[("n", "256")]).x("cross");
    assert!(limit > 0.);
    near(3. * c(1536) - 2. * c(1024), limit, 5e-10);
    println!("First return, moving and material projections, offset and sign checks passed");
}
fn transfers(b: &Book) {
    for r in b.get("states") {
        near(
            r.x("skin") + r.x("guide") + r.x("light") + r.x("escaped") + r.x("work"),
            0.25,
            1e-12,
        );
        near(r.x("span"), 8. + r.x("slip_b") - r.x("slip_a"), 1e-11);
    }
    for r in b.get("duration") {
        near(
            r.x("skin") + r.x("guide") + r.x("light") + r.x("escaped") + r.x("work"),
            0.25,
            1e-11,
        );
        if r.num("complete") == 1 && r.x("limit") > 0. {
            let lower = 0.25 * (r.x("transverse") / r.x("limit")).powi(2);
            near(r.x("px_floor"), lower, 1e-12);
            assert!(r.x("guide") + 1e-12 >= lower);
        }
    }
    let state = |name: &str| b.one("states", &[("case", name), ("n", "64"), ("cut", "35")]);
    for (tag, count) in [("loop", 6), ("edge", 3), ("open_a", 0), ("open_b", 0)] {
        for key in ["closed", "mid_l", "mid_r"] {
            assert_eq!(state(tag).num(key), count)
        }
    }
    let mut total = 0.;
    for k in 1..=6 {
        let r = b.one(
            "marks",
            &[("case", "loop"), ("n", "64"), ("number", &k.to_string())],
        );
        assert_eq!(r.x("sign"), if k % 2 == 1 { 1. } else { -1. });
        assert!(r.x("middle_l") > 0. && r.x("middle_r") > 0.);
        total += r.x("work");
    }
    near(total, state("loop").x("work"), 1e-14);
    for (cut, count) in [("1", 0), ("5", 0), ("9", 3), ("13", 6)] {
        let r = b.one("captures", &[("n", "64"), ("collect", cut), ("cut", "35")]);
        assert_eq!(r.num("closed"), count);
        assert_eq!(r.num("seal"), usize::from(count == 0));
        assert!(r.x("caught") > 0. && r.x("energy_error") < 1e-12);
    }
    let mut goals = 0;
    for r in b
        .get("gauge")
        .iter()
        .filter(|r| r.text("study") == "offset")
    {
        assert_eq!(r.num("closest_cell"), 1);
        near(r.x("estimate"), 4. + 0.5 * (r.x("x_b") - r.x("x_a")), 1e-13);
        assert!((r.x("estimate") - r.x("flight")).abs() < 0.5 / r.x("n"));
        goals += usize::from(r.text("path") == "Free")
    }
    assert_eq!(goals, 180);
    for q in b.get("brackets") {
        let which = if q.num("mark") == 1 { "w_a" } else { "w_b" };
        assert_eq!(q.num("reversals"), 0);
        assert!(q.x("margin_low") > 0. && q.x("margin_high") <= 0.);
        near(q.x("high") - q.x("low"), 1. / 3276800., 1e-15);
        let mut active = true;
        let mut prev = -1.;
        for p in b
            .get("taps")
            .iter()
            .filter(|r| r.text("path") == q.text("path") && r.num("n") == q.num("n"))
        {
            assert!(p.x("tap") > prev);
            prev = p.x("tap");
            if p.x(which) > 0. {
                assert!(active && prev <= q.x("low"))
            } else {
                active = false;
                assert!(prev >= q.x("high"))
            }
        }
        assert_eq!(prev, 1.);
    }
    println!(
        "Work, capture controls, budgets, position readings and the local tap brackets passed"
    );
}
fn witnesses(b: &Book) {
    let records = b
        .get("pixels")
        .iter()
        .map(|r| {
            (
                (r.num("tick"), r.num("site")),
                (r.x("impulse"), r.x("work")),
            )
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(records.len(), 226);
    let mut bill = 0.;
    for (&(j, i), &(q, w)) in &records {
        assert!(q > 0. && w > 0.);
        if j < 1000 {
            assert!((784..799).contains(&j));
            assert_eq!(records.get(&(j + 512, 127 - i)), Some(&(q, w)));
            assert_ne!(records.get(&(j + 512, i)), Some(&(q, w)));
            bill += w;
        }
    }
    near(bill, 0.000762944667385482, 1e-15);
    for t in ["11", "15", "24", "40"] {
        let client = |load: &str| b.one("clients", &[("case", "pair"), ("cut", t), ("load", load)]);
        let seen = client("1");
        let absent = client("0");
        assert_eq!(
            seen.num("closed"),
            match t {
                "11" => 0,
                "15" => 1,
                _ => 2,
            }
        );
        near(seen.x("work"), bill * seen.x("closed"), 1e-14);
        assert_eq!(absent.num("closed"), 0);
        for r in [seen, absent] {
            assert!(r.num("wake") == 1 && r.num("identical") == 1 && r.num("exhausted") == 1);
            assert_eq!(r.num("octets"), 18564);
            assert_eq!(r.num("prefix"), r.num("octets"));
        }
    }
    for r in b.get("clients") {
        assert_eq!(r.num("wake"), usize::from(r.x("escaped") >= 0.125));
        let dial = r.text("dial");
        if r.num("closed") < 2 {
            assert_eq!(dial, "pending");
        } else if matches!(r.text("case"), "pair" | "edge") {
            assert_eq!(dial, "UNREADABLE");
        } else {
            let flight = match r.text("case") {
                "short" => 3.75,
                "long" => 4.25,
                "loop" | "tap-0.05" | "tap-0.14" => 4.0,
                other => panic!("unexpected double stroke for {other}"),
            };
            assert!((r.x("dial") - flight).abs() < 0.5 / r.x("n"));
        }
        if r.num("load") == 0 {
            assert_eq!(r.x("work"), 0.)
        }
        if r.text("case") == "loop" {
            assert!(r.num("octets") == 0 && r.num("wake") == 0)
        }
        if r.text("case") == "tap-0.05" {
            assert_eq!(r.num("identical") == 1, r.num("cut") == 15);
        }
    }
    let mut positive = 0;
    for r in b.get("symmetry") {
        if r.text("sampling") == "paired" {
            assert_eq!(r.num("flipped") == 0, r.x("bias") == 0.);
            positive += usize::from(r.x("bias") == 0.);
        }
    }
    assert_eq!(positive, 34);
    for n in ["16", "32", "64", "128", "256"] {
        let r = b.one("quiet", &[("study", "load"), ("n", n), ("drag", "64")]);
        assert_eq!(r.num("quiet") == 1, r.num("n") <= 64);
        assert_eq!(r.num("closed40"), if r.num("quiet") == 1 { 2 } else { 4 });
    }
    for r in b.get("budgets") {
        let total = [
            "light", "work", "front", "back", "guide_a", "guide_b", "miss_a", "miss_b",
        ]
        .iter()
        .map(|key| r.x(key))
        .sum::<f64>();
        if matches!(r.text("case"), "pair" | "loop" | "edge") {
            near(total, 0.25, 1e-12)
        }
        assert!(r.x("p_error") < 1e-12 && r.x("energy_error") < 1e-12);
    }
    for (s, f) in b.get("sections").iter().zip(b.get("field")) {
        assert_eq!(s.text("case"), f.text("case"));
        assert_eq!(s.num("tick"), f.num("tick"));
        near(
            s.x("light"),
            s.x("arms") + s.x("faces") + s.x("bends") + s.x("span_light"),
            1e-12,
        );
        near(
            s.x("light") + s.x("motion") + s.x("steering") + s.x("work") + s.x("escape"),
            0.25,
            1e-12,
        );
        if s.text("case") == "pair" && s.num("tick") > 640 {
            assert_eq!(s.x("light"), 0.)
        }
    }
    println!("Reflected pair, process transcripts, sampling and frame inventories passed");
}

fn continuation(b: &Book) {
    let mut index = 0;
    let mut rings = BTreeMap::<(usize, usize), Vec<_>>::new();
    let mut circuits = 0;
    for r in b.get("certificates") {
        let n = r.num("n");
        assert_eq!(r.x("light"), 0.);
        let mut cells = Vec::new();
        for (i, q) in b.get("tail_inputs")[index..index + 16 * n]
            .iter()
            .enumerate()
        {
            assert_eq!(q.num("i"), i);
            for key in ["n", "drag", "time"] {
                assert_eq!(q.num(key), r.num(key))
            }
            let data = ["front_r", "front_l", "back_r", "back_l"]
                .map(|k| f64::from_bits(u64::from_str_radix(q.text(k), 16).unwrap()));
            cells.push(data);
        }
        index += cells.len();
        let z = tail::certify(n, &cells);
        assert_eq!(
            (z.lit, z.ticks, z.conflicts, z.ambiguous),
            (
                r.num("positive"),
                r.num("ticks"),
                r.num("conflicts"),
                r.num("ambiguous")
            )
        );
        assert_eq!(r.num("quiet") == 1, z.quiet());
        assert_eq!(r.num("infinite") == 1, r.num("drag") == 4 && z.infinite());
        for (label, value) in [
            ("upper", z.spare_upper),
            ("lower", z.spare_lower),
            ("excess", if z.lit == 0 { 0 } else { z.min_excess }),
        ] {
            assert_eq!(r.x(label), tail::Certificate::units(value));
        }
        if z.infinite() {
            assert!(z.ticks > 0 && z.ticks < 16 * n);
            assert_eq!((z.lit, z.ticks), (4, 2));
            near(z.future_work, r.x("future"), 1e-22);
        }
        if r.num("drag") == 96 {
            assert!(z.quiet() && r.x("upper") > 2e-5)
        }
        if n == 32 && r.num("time") == 512 {
            assert!(z.infinite());
            // Delta <= 2^-18 gives (1/16 + delta/4) <= 65537/2^20.
            // Sum its upper endpoints in units of 2^-96. The resulting
            // strict bound of 6e-9 uses no decimal or floating work value.
            let mut high = 0_i128;
            for &(_, _, low, upper) in &z.active {
                assert!(low > 0 && low <= upper && upper <= 1_i128 << 78);
                high += upper;
            }
            assert!(high.checked_mul(65537 * 1_000_000_000).unwrap() < (6 * n as i128) << 116);
        }
        rings
            .entry((n, r.num("drag")))
            .or_default()
            .push((r.num("time"), cells));
    }
    assert_eq!(index, b.get("tail_inputs").len());
    for r in b.get("cycles") {
        let data = b
            .get("decay")
            .iter()
            .filter(|p| p.num("n") == r.num("n") && p.num("drag") == r.num("drag"))
            .collect::<Vec<_>>();
        let sections = rings.remove(&(r.num("n"), r.num("drag"))).unwrap();
        circuits += coil_dark::replay(&sections, r, &data);
        assert_eq!(data.len(), r.num("closed"));
        assert_eq!(r.num("repeat"), 1);
        near(data.iter().map(|p| p.x("work")).sum(), r.x("work"), 1e-15);
        assert_eq!(r.x("nominal_in_cycle"), r.x("unmoved_in_cycle"));
        if r.num("drag") == 96 {
            assert_eq!(data.len(), 2);
            assert_eq!(r.num("ended"), 1);
        } else {
            assert_eq!(data.iter().filter(|p| p.x("work") >= 1e-6).count(), 16);
            assert_eq!(r.num("ended") == 1, r.num("n") <= 32);
            assert_eq!(r.x("nominal_in_cycle") > 0., r.num("n") > 32);
        }
    }
    assert!(rings.is_empty());
    println!("Saved sections, integer bounds and {circuits} independent dark circuits passed");
}

fn audit(b: &Book) {
    recovery(b);
    transfers(b);
    witnesses(b);
    continuation(b);
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let base = Path::new("docs/coil");
    match args.as_slice() {
        [] => audit(&load(base, false)),
        [flag, dir] if flag == "--claims" => audit(&load(Path::new(dir), false)),
        [dir] => {
            audit(&load(base, false));
            audit(&load(Path::new(dir), true));
            println!("All tables byte-identical");
        }
        _ => panic!("usage: check_coil [--claims] [NEW_TABLE_DIRECTORY]"),
    }
}
