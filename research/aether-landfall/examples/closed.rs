//! A loaded preparation with no optical drain, plus two follow-up controls.
use super::{close, flag};
use aether_landfall::{
    collector::{collect, Feed},
    energy,
    optics::{launch, spray, QUESTION, START},
    peak_bound, Draw, Material, Pool, Radiance, NORMAL,
};

#[derive(Default)]
struct Proof {
    least: f64,
    aligned: f64,
    opposed: f64,
    total: f64,
}

impl Proof {
    fn applies(&self) -> bool {
        self.least > 0.
            && self.aligned < NORMAL.threshold()
            && self.opposed >= NORMAL.threshold()
            && self.total < 2. * NORMAL.price()
    }
}

// Exterior certificate for any subsequent mixing order. Fixing sum and
// squared norm bounds the projection on any one or three components.
fn certificate(x: &[f64]) -> Proof {
    if x.len() < 4 {
        return Proof::default();
    }
    let n = x.len() as f64;
    let mean = x.iter().sum::<f64>() / n;
    let spread = x.iter().map(|v| (v - mean).powi(2)).sum::<f64>().sqrt();
    let mut together = x.to_vec();
    together.push(1.);
    Proof {
        least: mean - (1. - 1. / n).sqrt() * spread,
        aligned: peak_bound(&together),
        opposed: 0.5 * (1. + 3. * mean - (3. - 9. / n).sqrt() * spread),
        total: energy(&together),
    }
}

pub fn closed() {
    println!("sign,flash,step,a,b,c,d,positive,negative,turns,work,cumulative,remaining,moving");
    for s in [1., -1.] {
        for q in [1., -1.] {
            let mut field = Radiance::new(launch(s).to_vec());
            let mut draw = Draw::new(3);
            let mut source = energy(field.light());
            let mut paid = 0.;
            for k in 1..=16 {
                if k == 9 {
                    field.admit(q);
                    source += q * q;
                }
                let ([a, b, c, d], e) = field.stir(NORMAL, &mut draw).unwrap().unwrap();
                paid += e.work();
                let pos = e.strokes().into_iter().filter(|&v| v == 1).count();
                let left = energy(field.light());
                close(source, left + paid);
                println!("{s},{q},{k},{a:.17},{b:.17},{c:.17},{d:.17},{pos},{},{},{:.17},{paid:.17},{left:.17},{}",e.acts()-pos,e.bodies(),e.work(),field.light().len());
            }
        }
    }
}

struct Trial {
    x: Vec<f64>,
    prep: usize,
    turns: usize,
    proof: Proof,
    same: usize,
    opposite: usize,
    wrong: bool,
    late_bodies: usize,
    energy_error: f64,
}

fn trial(x: &[f64], pause: usize, price: f64, seed: u64) -> Trial {
    let mut field = Radiance::new(x.to_vec());
    let law = NORMAL.with_report(price);
    let mut draw = Draw::new(seed);
    let mut cost = 0.;
    let (mut prep, mut turns) = (0, 0);
    for _ in 0..pause {
        let Some((_, e)) = field.stir(law, &mut draw).unwrap() else {
            break;
        };
        prep += e.acts();
        turns += e.bodies();
        cost += e.work();
    }
    let proof = certificate(field.light());
    let mut counts = [0, 0];
    let mut wrong = false;
    let mut error = 0_f64;
    let mut late_bodies = 0;
    for (count, q) in counts.iter_mut().zip([1., -1.]) {
        let mut child = field.clone();
        child.admit(q);
        let mut pay = cost;
        // Fork only the test. Each new gas sees just one flash.
        let mut dice = draw.clone();
        for _ in 0..64 {
            let Some((_, e)) = child.stir(law, &mut dice).unwrap() else {
                break;
            };
            *count += e.acts();
            late_bodies += e.bodies();
            if q < 0. && e.strokes().contains(&-1) {
                wrong = true;
            }
            pay += e.work();
        }
        let total = energy(x) + q * q;
        close(total, pay + energy(child.light()));
        error = error.max((total - pay - energy(child.light())).abs());
    }
    Trial {
        x: field.light().to_vec(),
        prep,
        turns,
        proof,
        same: counts[0],
        opposite: counts[1],
        wrong,
        late_bodies,
        energy_error: error,
    }
}

fn success(t: &Trial) -> bool {
    t.same == 0 && t.opposite == 1 && !t.wrong
}

fn aggregate(name: &str, launches: &[Vec<f64>], pause: usize, price: f64, count: usize) {
    let mut turns = 0;
    let mut certified = 0;
    let mut correct = 0;
    let mut complete = 0;
    let mut best = None;
    let mut missed = 0;
    let mut error = 0_f64;
    let mut low = usize::MAX;
    let mut high = 0;
    let mut repeats = 0;
    let mut early = 0;
    let mut late = 0;
    for j in 0..count {
        let t = trial(&launches[j % launches.len()], pause, price, j as u64);
        turns += flag(t.turns > 0);
        certified += flag(t.proof.applies());
        correct += flag(success(&t));
        if t.turns > 0 && success(&t) && t.proof.applies() {
            complete += 1;
            best.get_or_insert(j);
        }
        early += flag(t.same > 0);
        missed += flag(t.opposite == 0);
        repeats += flag(t.opposite > 1);
        late += t.late_bodies;
        error = error.max(t.energy_error);
        low = low.min(t.prep);
        high = high.max(t.prep);
    }
    let first = best.map_or_else(|| "-".to_owned(), |s| s.to_string());
    println!("{name},{price},{pause},{count},{turns},{certified},{correct},{complete},{first},{early},{missed},{repeats},{late},{low},{high},{error:.17}");
}

pub fn trials() {
    println!("case,price,pause,seeds,prior_turn_runs,certified,passed,both_and_turn,first_seed,aligned_work,opposed_miss,opposed_repeat,late_turns,min_preparation,max_preparation,max_error");
    for name in [
        "four",
        "five",
        "minus",
        "early_unit",
        "rounded",
        "bare",
        "report",
        "heavy",
    ] {
        let mut x = launch(1.).to_vec();
        let mut price = 0.;
        match name {
            "five" => x.push(0.4),
            "minus" => x.push(-0.4),
            "early_unit" => x.push(-1.),
            "rounded" => x = x.into_iter().map(|v| (64. * v).round() / 64.).collect(),
            "bare" => x = vec![0.4; 4],
            "report" => price = 1. / 64.,
            "heavy" => price = 0.25,
            _ => (),
        }
        for pause in [0, 1, 2, 3, 4, 5, 8, 16, 64] {
            aggregate(name, std::slice::from_ref(&x), pause, price, 128);
        }
    }
}

pub fn tolerance() {
    println!("variation,scale,sample,moving,first,turns,least,aligned_ceiling,opposed_floor,total,certified,same,opposite,wrong,passed,remaining");
    let test = |name: &str, scale: f64, j: usize, x: [f64; 4]| {
        let t = trial(&x, 4, 0., j as u64);
        let p = &t.proof;
        println!(
            "{name},{scale},{j},{},{},{},{:.17},{:.17},{:.17},{:.17},{},{},{},{},{},{:.17}",
            t.x.len(),
            t.prep,
            t.turns,
            p.least,
            p.aligned,
            p.opposed,
            p.total,
            flag(p.applies()),
            t.same,
            t.opposite,
            flag(t.wrong),
            flag(success(&t)),
            energy(&t.x)
        );
    };
    for bits in 0..=14 {
        let k = 2_f64.powi(bits);
        test(
            "rounded",
            1. / k,
            0,
            launch(1.).map(|v| (k * v).round() / k),
        );
    }
    for eps in [0.0001, 0.0005, 0.001, 0.002, 0.005, 0.01, 0.02, 0.05] {
        for j in 0..81 {
            let x = std::array::from_fn(|i| {
                launch(1.)[i] + eps * (((j / 3_usize.pow(i as u32)) % 3) as f64 - 1.)
            });
            test("perturb", eps, j, x);
        }
    }
}

// Probability of first work in the collector. Until a payment, no
// trajectory here loses a moving front. Check that assumption on each path.
fn visit(pool: &Pool, step: usize, weight: f64, prob: &mut [f64; 5]) {
    let v = pool.light();
    assert_eq!(v.len(), 5);
    assert!(v.iter().all(|&x| x != 0.));
    let ways = [0, 1, 2, 3, 4].map(|skip| {
        let mut p = [0; 4];
        let mut j = 0;
        for i in 0..5 {
            if i != skip {
                p[j] = i;
                j += 1;
            }
        }
        let w = p.map(|k| v[k] * v[k]).into_iter().product::<f64>();
        (p, w)
    });
    let total = ways.iter().map(|(_, w)| *w).sum::<f64>();
    for (pick, w) in ways {
        let mut next = pool.clone();
        let e = next.collide(NORMAL, pick);
        let mass = weight * w / total;
        if e.acts() > 0 {
            prob[step] += mass;
        } else if step == 3 {
            prob[4] += mass;
        } else {
            visit(&next, step + 1, mass, prob);
        }
    }
}

pub fn delayed() {
    println!("units,carrier,first,second,third,fourth,none");
    for units in 0..=64 {
        let mut light = collect(1., f64::from(units) / 64., Feed::Collect).admitted;
        let c = light[0];
        light.push(-1.);
        let mut p = [0.; 5];
        visit(&Pool::new(light), 0, 1., &mut p);
        close(p.iter().sum(), 1.);
        println!(
            "{units},{c:.17},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}",
            p[0], p[1], p[2], p[3], p[4]
        );
    }
}

pub fn prices() {
    println!("units,folded_turn,first_change,gas_turn,gas_report,gas_exact,collector_acts,closed_certificate,closed_pass");
    for units in 0..=64 {
        let price = f64::from(units) / 64.;
        let law: Material = NORMAL.with_report(price);
        let r = law.meet(START).light()[0] / 2.;
        let folded = law.meet([QUESTION, r, r, r]);
        let mut gas = Radiance::new(spray(false, price));
        gas.admit(QUESTION);
        let mut draw = Draw::new(327661);
        let mut changed = 0;
        let mut last = None;
        for i in 1..=4 {
            let (x, e) = gas.stir(law, &mut draw).unwrap().unwrap();
            let h = r / 2.;
            let expected = if i == 4 {
                [QUESTION, r, r, r]
            } else {
                [-h, h, h, h]
            };
            if x != expected && changed == 0 {
                changed = i;
            }
            last = Some((x, e));
        }
        let (x, e) = last.unwrap();
        let c = collect(1., price, Feed::Collect).admitted[0];
        let test = trial(&launch(1.), 4, price, 3);
        println!(
            "{units},{},{changed},{},{},{},{},{},{}",
            folded.bodies(),
            e.bodies(),
            e.0.iter().filter(|m| m.report > 0.).count(),
            flag(x == START),
            law.meet([-1., c, c, c]).acts(),
            flag(test.proof.applies()),
            flag(success(&test))
        );
    }
}

// The fifth front. Exhaust all rank sequences. Identical omissions have
// their own probability mass. No lookahead enters the meeting weights.
fn launch_five(name: &str) -> Vec<f64> {
    match name {
        "added" => {
            let mut v = launch(1.).to_vec();
            v.push(0.4);
            v
        }
        "held" => aether_landfall::optics::five([4, 0, 0, 0]).to_vec(),
        "change" => aether_landfall::optics::five([4, 0, 1, 3]).to_vec(),
        _ => unreachable!(),
    }
}

pub fn five() {
    println!(
        "case,route,probability,turns,acts,changes,uncertain,least,aligned,opposed,total,certified"
    );
    for name in ["added", "held", "change"] {
        let initial = Pool::new(launch_five(name));
        close(initial.energy(), 5. * 0.16 + 6. * NORMAL.price());
        let mut mass = 0.;
        for path in 0..625 {
            let mut gas = initial.clone();
            let mut probability = 1.;
            let (mut turns, mut acts, mut changes, mut uncertain) = (0, 0, 0, 0);
            let mut previous = None;
            let mut route = String::from("p");
            for depth in (0..4).rev() {
                let skip = (path / 5_usize.pow(depth)) % 5;
                route.push_str(&skip.to_string());
                let v = gas.light();
                let held = v[skip];
                if let Some(last) = previous {
                    if held != last {
                        changes += 1;
                    } else if v.iter().filter(|&&a| a == held).count() > 1 {
                        uncertain += 1;
                    }
                }
                previous = Some(held);
                // Product of all five energies cancels.
                probability *=
                    (held * held).recip() / v.iter().map(|x| (x * x).recip()).sum::<f64>();
                let pick = std::array::from_fn(|i| i + flag(i >= skip));
                let e = gas.collide(NORMAL, pick);
                assert!(gas.light().iter().all(|&x| x != 0.));
                turns += e.bodies();
                acts += e.acts();
            }
            let p = certificate(gas.light());
            close(
                initial.energy(),
                gas.energy() + acts as f64 * NORMAL.price(),
            );
            mass += probability;
            println!("{name},{route},{probability:.17e},{turns},{acts},{changes},{uncertain},{:.17},{:.17},{:.17},{:.17},{}",p.least,p.aligned,p.opposed,p.total,flag(p.applies()));
        }
        close(mass, 1.);
    }
}

fn history(seed: u64, print: bool) -> bool {
    let mut draw = Draw::new(seed);
    let mut gas = Radiance::new(launch_five("change"));
    let mut previous = None;
    let mut changed = true;
    let mut turns = 0;
    for step in 1..=4 {
        let before = gas.light().to_vec();
        let (x, e) = gas.stir(NORMAL, &mut draw).unwrap().unwrap();
        let mut v = before;
        for value in x {
            v.remove(v.iter().position(|&x| x == value).unwrap());
        }
        let held = v[0];
        if previous == Some(held) {
            changed = false;
        }
        previous = Some(held);
        turns += e.bodies();
        if print {
            let [a, b, c, d] = x;
            println!(
                "{seed},{step},prepare,{a:.17},{b:.17},{c:.17},{d:.17},{held:.17},{},{},{:.17}",
                e.acts(),
                e.bodies(),
                energy(gas.light())
            );
        }
    }
    let qualifies = turns > 0 && changed && certificate(gas.light()).applies();
    if qualifies && print {
        for (name, q) in [("same", 1.), ("opposed", -1.)] {
            let mut branch = gas.clone();
            let mut dice = draw.clone();
            branch.admit(q);
            for n in 5..=12 {
                let ([a, b, c, d], e) = branch.stir(NORMAL, &mut dice).unwrap().unwrap();
                println!(
                    "{seed},{n},{name},{a:.17},{b:.17},{c:.17},{d:.17},-,{},{},{:.17}",
                    e.acts(),
                    e.bodies(),
                    energy(branch.light())
                );
            }
        }
    }
    qualifies
}

pub fn company() {
    println!("seed,step,case,a,b,c,d,held,acts,turns,remaining");
    let seed = (0..65536)
        .find(|&k| history(k, false))
        .expect("no trajectory in search window");
    assert!(history(seed, true));
}
