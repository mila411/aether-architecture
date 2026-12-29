//! Claims checked separately from agreement with the stored numbers.
use super::{compare, Check};
use std::{collections::BTreeMap, fs, path::Path};
macro_rules! require {
    ($condition:expr) => {
        if !($condition) {
            return Err(format!(
                "physical check failed at line {} ({})",
                line!(),
                stringify!($condition)
            ));
        }
    };
}
type Row = BTreeMap<String, String>;
trait Read {
    fn n(&self, key: &str) -> f64;
}
impl Read for Row {
    fn n(&self, key: &str) -> f64 {
        self[key].parse().expect("expected a measured number")
    }
}
fn rows(dir: &Path, name: &str) -> Check<Vec<Row>> {
    let data = fs::read_to_string(dir.join(format!("{name}.csv"))).map_err(|e| e.to_string())?;
    let mut lines = data.lines();
    let keys = lines.next().ok_or("empty table")?;
    let mut out = Vec::new();
    for line in lines {
        let r: Row = keys
            .split(',')
            .zip(line.split(','))
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        let budget = if matches!(name, "guides" | "bellows") {
            2e-12
        } else {
            5e-13
        };
        for key in ["de", "dp"] {
            if r.contains_key(key) {
                require!((0.0..budget).contains(&r.n(key)));
            }
        }
        out.push(r)
    }
    Ok(out)
}

pub fn cross_platform(a: &str, b: &str) -> Check {
    // Save the one unequal discrete control, including both integers.
    require!(a.lines().count() == 49 && b.lines().count() == 49);
    let keys: Vec<_> = a.lines().next().unwrap().split(',').collect();
    let mut found = 0;
    for (u, v) in a.lines().skip(1).zip(b.lines().skip(1)) {
        let x: Vec<_> = u.split(',').collect();
        let y: Vec<_> = v.split(',').collect();
        require!(x.len() == keys.len() && y.len() == keys.len());
        for (i, &k) in keys.iter().enumerate() {
            if k == "local_prefix" && x[0] == "shorter" && x[1] == "128" {
                require!(x[i] == "900" && y[i] == "899");
                found += 1;
            } else {
                compare("alias", k, x[i], y[i]).map_err(|e| format!("native alias {k} ({e})"))?;
            }
        }
    }
    require!(found == 1);
    Ok(())
}

fn field(dir: &Path) -> Check {
    for r in rows(dir, "identity")? {
        let count = |k| r.n(k);
        match r["case"].as_str() {
            "opposed" | "halves" | "cancel" => {
                for key in [
                    "in_diff",
                    "bend_diff",
                    "skin_diff",
                    "push_diff",
                    "work_diff",
                    "reply_diff",
                ] {
                    require!(count(key) == 0.)
                }
            }
            "negative" | "disjoint" => {
                require!(count("in_diff") > 0. && count("reply_diff") > 0.);
                require!(count("skin_diff") + count("push_diff") + count("work_diff") == 0.);
            }
            "overlap" | "merged" => require!(count("work_diff") > 0. && count("skin_diff") > 0.),
            _ => return Err("unexpected field comparison".into()),
        }
    }
    for four in rows(dir, "matched")?.chunks_exact(4) {
        for r in four {
            for k in ["n", "light", "price", "recoil"] {
                require!(r[k] == four[0][k]);
            }
            require!(
                (r.n("momentum") - (r.n("light") + r.n("left") + r.n("right")) / 8.).abs() < 1e-13
            );
        }
        require!(four[1].n("front") > 1.8 * four[0].n("front"));
    }
    for r in rows(dir, "overlap")? {
        let e = r.n("light");
        require!((e + e * e / 1024. - r.n("price")).abs() < 1e-13);
        require!((e - r.n("left") - r.n("right") - r.n("front")).abs() < 1e-13);
        if r["control"] == "price" {
            require!((e - 0.5).abs() < 1e-13)
        } else if r.n("distance") == 0. && r.n("gap") == 0. {
            require!((e - ((1. + r.n("sign")) / 2.)).abs() < 1e-13)
        }
    }
    for r in rows(dir, "guides")? {
        require!((r.n("two_exit") - r.n("twice_exit")).abs() < 1e-13);
        require!((r.n("two_light") - r.n("twice_light")).abs() < 1e-13);
        require!(r.n("one_exit") > 1.99 * r.n("two_exit"));
    }
    for r in rows(dir, "bellows")? {
        if r.n("delay") == 2. {
            require!(r["order"] == if r["case"] == "loose" { "tie" } else { "R" });
        }
    }
    Ok(())
}

fn optics(dir: &Path, core: bool) -> Check {
    let mut q = BTreeMap::new();
    for r in rows(dir, "characteristics")? {
        let n = r.n("n") as usize;
        let offset = r.n("offset");
        let points = (5 * n / 4 - 2).saturating_sub((n as f64 * offset) as usize);
        require!(r.n("points") == points as f64 && (r.n("weight") - 0.25).abs() < 1e-14);
        require!((r.n("coefficient") > 0.) == (points > 0));
        require!(q
            .insert(
                (n, r["bend"].clone(), (8. * offset) as usize),
                r.n("coefficient")
            )
            .is_none());
    }
    let mut analytic = BTreeMap::new();
    for r in rows(dir, "weak")? {
        if r["n"] != "16" {
            continue;
        }
        let g = r.n("gap");
        let c = r.n("contrast");
        require!((c > 0.) == (g > 0.75 && g < 3.25));
        require!((r.n("single") - 0.06251669151537712).abs() < 2e-14);
        analytic.insert((g * 8.) as usize, c);
        let i = ((g - 2.).abs() * 8.) as usize;
        for n in [16, 32, 64, 128, 256, 512] {
            let p = q.get(&(n, "cosine".into(), i)).copied().unwrap_or(0.);
            require!((p - c).abs() * ((n * n) as f64) < 0.15);
        }
    }
    let (mut active, mut null) = (0, 0);
    let mut missed = [0; 3];
    for table in ["order", "return", "routes", "refinement"] {
        if core && matches!(table, "routes" | "refinement") {
            continue;
        }
        for r in rows(dir, table)? {
            let n = r.n("n") as usize;
            let (l, h, e, g, d, length) = (
                r.n("left"),
                r.n("right"),
                r.n("dose"),
                r.n("gap"),
                r.n("distance"),
                r.n("length"),
            );
            require!((l + h + r.n("front") - 2. * e).abs() < 1e-13);
            require!(((l - h) / e.powi(2) - r.n("contrast")).abs() < 1e-13);
            let mut baseline = 0.;
            // The nearest image in each direction. Here the length of
            // the characteristic profile is smaller than half a ring.
            for centre in [d, length - d] {
                let u = (g.abs() - centre).rem_euclid(length);
                let off = u.min(length - u);
                let i = (off * 8.) as usize;
                require!(off * 8. == i as f64);
                baseline += q.get(&(n, r["bend"].clone(), i)).copied().unwrap_or(0.);
            }
            for (i, (key, bits)) in [("coarse", 12), ("order", 24), ("fine", 36)]
                .iter()
                .enumerate()
            {
                let a = (l * 2_f64.powi(*bits)).round();
                let b = (h * 2_f64.powi(*bits)).round();
                let answer = if a > b {
                    "L"
                } else if a < b {
                    "R"
                } else {
                    "tie"
                };
                require!(answer == r[*key]);
                if r.n("bias") == 0. && l != h && a == b {
                    missed[i] += 1;
                }
            }
            if r.n("bias") != 0. {
                if g == 1.5 && r.n("bias") == -0.0005 {
                    require!(l < h)
                }
                continue;
            }
            if baseline == 0. {
                require!(l == h);
                null += 1;
            } else {
                require!((l - h) * g > 0.);
                active += 1;
            }
            let value = r.n("contrast").abs();
            require!((baseline - value).abs() < 0.025 * e);
            if table == "refinement" {
                let limit = analytic[&((g.abs() * 8.) as usize)];
                require!((value - limit).abs() < 0.011 * e + 0.15 / (n * n) as f64);
            }
        }
    }
    if core {
        require!((active, null, missed) == (48, 53, [24, 8, 4]))
    } else {
        require!((active, null, missed) == (513, 317, [257, 83, 26]))
    }
    println!("Balanced rows with a raw difference {active}, equal {null}, detector ties among differences {missed:?}");
    Ok(())
}

fn strip(dir: &Path, core: bool) -> Check {
    for r in rows(dir, "budget")? {
        let e = r.n("light");
        require!(
            (e - r.n("left") - r.n("right") - r.n("front") - r.n("back") - r.n("work")).abs()
                < 1e-13
        );
        if r.n("yield") == 0.125 {
            let pays = matches!(r["case"].as_str(), "double" | "pair" | "simultaneous");
            require!((r.n("work") > 0.) == pays && (r.n("peak_free") > 0.125) == pays);
        }
    }
    for r in rows(dir, "witness")? {
        match r["case"].as_str() {
            "base" => {
                require!(r.n("last_light") < r.n("first_work"));
                require!(r.n("w1") == r.n("w2") && r.n("work") > 0.);
                require!(r.n("x1") == 0.5 && r.n("x2") == -0.5);
            }
            "free" | "stiff" => require!(r["equal_movie"] == "true" && r.n("work") == 0.),
            "linear" => require!(r["equal_movie"] == "true" && r.n("work") > 0.),
            "shifted" => {
                require!(r["equal_movie"] == "false" && r["equal_ports"] == "true");
                require!(r.n("x1") == 0.5 && r.n("x2") == 0.5 && r.n("prefix") == 12.75 * r.n("n"));
            }
            "earlier" | "reverse" => require!(r["equal_movie"] == "false"),
            _ => return Err("unexpected witness".into()),
        }
    }
    let mut good = [0; 3];
    for name in ["strip", "survey", "limits"] {
        if name != "strip" && core {
            continue;
        }
        for r in rows(dir, name)? {
            let sum = r.n("left") + r.n("right") + r.n("total") + r.n("front") + r.n("back");
            require!((sum - 0.5).abs() < 1e-13 && (r.n("price") - 0.500244140625).abs() < 1e-13);
            let has = r.n("count") >= 2.;
            require!(
                (r["second"] != "none") == has
                    && (r["gap_hat"] != "none") == has
                    && (r["shift_hat"] != "none") == has
            );
            if has {
                require!(r.n("first") - r.n("second") == r.n("gap_hat"));
                require!((r.n("first") + r.n("second")) / 2. == r.n("shift_hat"));
            }
            if name == "survey" {
                let right = has
                    && (r.n("gap_hat") - r.n("gap"))
                        .abs()
                        .max((r.n("shift_hat") - r.n("shift")).abs())
                        < 1e-12;
                require!(right == (r.n("shift").abs() + 0.5 * r.n("gap").abs() <= 0.875));
                good[if right {
                    0
                } else if has {
                    1
                } else {
                    2
                }] += 1;
            }
        }
    }
    if !core {
        require!(good == [171, 132, 156]);
    }
    let data = rows(dir, "marks")?;
    let at = |case: &str, k: usize| {
        data.iter()
            .find(|r| r["case"] == case && r.n("mark") == k as f64)
            .unwrap()
    };
    for i in 1..=2 {
        require!(at("delay", i + 1)["centre"] == at("reverse", i)["centre"]);
        for k in ["edge", "edge_next"] {
            require!(at(k, i).n("width") == 0. && at(k, i).n("centre") == 0.9921875);
        }
        require!(at("edge", i)["work"] != at("edge_next", i)["work"]);
    }
    let map = rows(dir, "bands")?;
    for label in ["delay", "shifted"] {
        let mut sum = 0.;
        for r in map.iter().filter(|r| r["case"] == label) {
            if r.n("work") > 0. {
                require!(r.n("x").abs() < 1. && r.n("pressure") == 0.)
            }
            sum += r.n("work");
        }
        let w = rows(dir, "witness")?
            .into_iter()
            .find(|r| {
                r["n"] == "32" && r["case"] == if label == "delay" { "base" } else { "shifted" }
            })
            .ok_or("missing band reference")?;
        require!((sum - w.n("work")).abs() < 1e-14);
    }
    Ok(())
}

fn process(dir: &Path, core: bool) -> Check {
    let retry = rows(dir, "retry")?;
    for r in rows(dir, "standby")? {
        require!(r.n("left") == r.n("right") && r["stroke"] == "T" && r["open"] == "false");
        let quiet = r["policy"] == "never";
        require!(r["decision"] == if quiet { "wait" } else { "copy" });
        require!(r.n("extra") == if quiet { 0. } else { r.n("price") });
        let f = if quiet { 0. } else { r.n("flight") };
        let list: Vec<_> = retry.iter().filter(|s| s.n("flight") == f).collect();
        require!(r.n("marks") == list.len() as f64);
        require!(r.n("first") == list[0].n("centre") && r.n("second") == list[1].n("centre"));
        require!((list.iter().map(|s| s.n("cost")).sum::<f64>() - r.n("work")).abs() < 1e-14);
        require!((r["display"] == "exact") == [6., 8.].contains(&f));
        if f == 2. {
            require!(r["display"] == "rounded" && r.n("second") != 0.5)
        }
    }
    let mut verified = 0;
    for r in rows(dir, "alias")? {
        let n = r.n("n");
        require!(r["same_ports"] == "true");
        if r["case"] == "main" {
            require!(r.n("price_a") == 2. * r.n("price_b"));
            require!(
                r["same_two"] == "true" && r.n("delta_state") == 0. && r.n("delta_work") == 0.
            );
            require!(r.n("local_prefix") == n * 12.75 && r.n("work_prefix") == n * 14.75);
            require!(r.n("second_end") < r.n("local_prefix") && r.n("wa") != r.n("wb"));
            verified += 1;
        }
        if matches!(
            r["case"].as_str(),
            "early" | "late" | "quiet" | "equal_length" | "equal_quiet"
        ) {
            require!(r["same_two"] == "false");
        }
    }
    require!(verified == 4);
    if !core {
        let probe = rows(dir, "probe")?;
        for n in [32., 64., 128.] {
            let mut hidden = 0;
            for r in probe.iter().filter(|x| x.n("n") == n) {
                if r["equal_movie"] == "true" {
                    require!(r.n("difference") == 0.);
                    if r["same_pair"] == "false" {
                        hidden += 1;
                    }
                }
                if r.n("position") == 1.5 && r.n("dose") == 1. / 1024. && r.n("start") == 3.5 {
                    require!(
                        r["same_pair"] == "true"
                            && r["same_bin"] == "false"
                            && r.n("difference") > 0.
                    );
                }
            }
            require!(hidden == 8);
        }
    }
    Ok(())
}

pub fn verify(dir: &Path, core: bool) -> Check {
    field(dir)?;
    optics(dir, core)?;
    strip(dir, core)?;
    process(dir, core)?;
    echoes(dir, core)?;
    relaunch(dir, core)
}

fn echoes(dir: &Path, core: bool) -> Check {
    let mut limits = BTreeMap::new();
    for r in rows(dir, "quartic")? {
        let a = r.n("single");
        require!(r.n("bound") < r.n("l1_bound") && r.n("l1_bound") < r.n("quartic"));
        if r["n"] == "256" {
            require!((r.n("momentum") + a / 4.).abs() < 2e-12);
            require!(limits
                .insert(r["profile"].clone(), r.n("quartic"))
                .is_none());
        }
    }
    require!(limits.len() == 2);
    let mut aligned = Vec::new();
    for name in ["normal", "antipodes"] {
        if name == "antipodes" && core {
            continue;
        }
        let mut same = None;
        for r in rows(dir, name)? {
            let (n, d, t, e) = (r.n("n"), r.n("distance"), r.n("gap"), r.n("dose"));
            let (a, b, l, h) = (r.n("a"), r.n("b"), r.n("left"), r.n("right"));
            let (k, p) = (r.n("k"), r.n("p"));
            let s = if r["case"] == "same" { 1. } else { -1. };
            require!(r.n("replay_error") < 1e-13);
            require!((a + b + (a * a + b * b) / 512. - r.n("price")).abs() < 1e-14);
            require!((r.n("recoil") + (a + s * b) / 8.).abs() < 1e-15);
            require!(
                (k + l + h - a - b).abs() < 1e-13 && (p - (a + l + s * (b + h)) / 8.).abs() < 1e-13
            );
            require!(r.n("support") > 0.);
            require!((p * p / 32. - r.n("floor")).abs() <= r.n("floor") * 1e-12);
            require!((p * p / r.n("support") - r.n("sharp")).abs() <= r.n("sharp") * 1e-12);
            require!(r.n("floor") <= r.n("sharp") && r.n("sharp") <= k * (1. + 1e-12));
            require!(k > 0. && (k / e.powi(4) - r.n("quartic")).abs() < 1e-12 * r.n("quartic"));
            match r["case"].as_str() {
                "same" => {
                    if t == d {
                        require!(l > h)
                    }
                    same = Some((a, b, l, r.n("price")));
                }
                "opposed" => {
                    require!(same.take() == Some((a, b, l, r.n("price"))));
                    if t == d {
                        require!(h > l)
                    }
                    if d == 8. && t == 8. {
                        require!(p < 0. && k < r.n("loss") && h > b && r.n("support") <= 2.5);
                        if n == 256. && e == 1. / 16384. {
                            let reference = limits[&r["bend"]];
                            require!((k / e.powi(4) / reference - 1.).abs() < 0.0002);
                        }
                        aligned.push(r);
                    }
                }
                "matched" => require!((b - l).abs() < 1e-13 && d == 8. && t == 8.),
                _ => return Err("unknown orientation".into()),
            }
        }
        require!(same.is_none());
    }
    for name in ["wide", "precision"] {
        if name == "precision" && core {
            continue;
        }
        for r in rows(dir, name)? {
            require!(r.n("de") < 1e-25 && r.n("dp") < 1e-25);
            let (e, k, p) = (r.n("dose"), r.n("k"), r.n("p"));
            require!(k > 0. && p < 0. && (k / e.powi(4) / r.n("quartic") - 1.).abs() < 1e-12);
            require!((p - (k - 2. * r.n("loss")) / 8.).abs() < p.abs() * 1e-12);
            let mut found = false;
            for a in &aligned {
                if r["n"] == a["n"] && r["bend"] == a["bend"] && r["dose"] == a["dose"] {
                    require!((a.n("k") / k - 1.).abs() < 2e-8);
                    require!((a.n("p") / p - 1.).abs() < 2e-8);
                    found = true
                }
            }
            if !core {
                require!(found);
            }
        }
    }
    for r in &aligned {
        if r.n("dose") == 1. / 16384. {
            let a = aligned
                .iter()
                .find(|a| {
                    a["n"] == r["n"] && a["bend"] == r["bend"] && a.n("dose") == 4. * r.n("dose")
                })
                .ok_or("missing neighbouring dose")?;
            let power = (a.n("k") / r.n("k")).log(4.);
            require!((power - 4.).abs() < 0.00003);
        }
    }
    Ok(())
}
fn relaunch(dir: &Path, core: bool) -> Check {
    let mut limits = BTreeMap::new();
    let projection = rows(dir, "quartic")?;
    for (r, q) in rows(dir, "correction")?.into_iter().zip(projection) {
        let n = r.n("n");
        require!(r["bend"] == q["profile"] && r["n"] == q["n"]);
        require!((r.n("loss") - q.n("single")).abs() < 0.021 / n.powi(4));
        require!((0.0..0.007 / n.powi(4)).contains(&r.n("max_p")));
        require!((0.0..2e-14).contains(&r.n("reversal")));
        let (s, f, b) = (r.n("scaled"), r.n("profile"), r.n("backward"));
        require!(0. < f && f < s && s < b && b < q.n("quartic"));
        require!((b - f - r.n("cross")).abs() < 1e-15);
        if r["n"] == "256" {
            require!(limits.insert(r["bend"].clone(), r).is_none());
        }
    }
    require!(limits.len() == 2);
    let mut comparisons = 0;
    let mut groups = 0;
    for (name, base) in [("relaunch", "wide"), ("shapes", "precision")] {
        if name == "shapes" && core {
            continue;
        }
        let data = rows(dir, name)?;
        let equal = rows(dir, base)?;
        require!(data.len() == equal.len() * 3);
        for (triple, control) in data.chunks_exact(3).zip(&equal) {
            let scaled = &triple[0];
            for (r, label) in triple.iter().zip(["scaled", "profile", "backward"]) {
                require!(r["case"] == label);
                if r["n"] == "256" && r.n("dose") == 1. / 16384. {
                    let coefficient = limits[&r["bend"]].n(label);
                    require!((r.n("quartic") / coefficient - 1.).abs() < 0.00043);
                    comparisons += 1;
                }
                for key in ["n", "bend", "dose"] {
                    require!(r[key] == control[key]);
                }
                for key in ["a", "left", "b", "price", "recoil"] {
                    require!(r[key] == scaled[key]);
                }
                let (a, b, k, p) = (r.n("a"), r.n("b"), r.n("k"), r.n("p"));
                require!(a > b && b == r.n("left") && r.n("mismatch").abs() < 1e-27);
                require!(
                    (a - control.n("input")).abs() < 1e-14
                        && (a - b - control.n("loss")).abs() < 1e-14
                );
                require!((a + b + (a * a + b * b) / 512. - r.n("price")).abs() < 1e-14);
                require!((r.n("recoil") + (a - b) / 8.).abs() < 1e-15);
                require!((a - r.n("right") - k).abs() < 1e-14);
                require!(r.n("de") < 1e-25 && r.n("dp") < 1e-25);
                require!(k > 0. && r.n("edge") > 0. && (8. * p / k - 1.).abs() < 1e-11);
                require!((k / r.n("dose").powi(4) / r.n("quartic") - 1.).abs() < 1e-12);
            }
            require!(triple[1].n("k") < scaled.n("k") && scaled.n("k") < triple[2].n("k"));
            require!(triple[2].n("k") < control.n("k"));
            groups += 1;
        }
    }
    require!(groups == if core { 18 } else { 30 });
    require!(comparisons == if core { 0 } else { 6 });
    println!("Matched second inputs in {groups} preparations with three time profiles each");
    Ok(())
}
