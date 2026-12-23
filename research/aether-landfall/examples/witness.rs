//! A deliberately selected rare convergence. No event or client gets
//! the seed, the step number or the past of the offered light.
use super::{close, flag};
use aether_landfall::{
    energy,
    optics::{spray, QUESTION, START},
    Draw, Radiance, NORMAL,
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const PICK: u64 = 327661;

fn start(independent: bool, price: f64) -> Radiance {
    let mut v = Radiance::new(spray(independent, price));
    v.admit(QUESTION);
    v
}

pub fn selection() {
    let beginning = start(false, 0.);
    let mut kept = [0; 4];
    let mut found = None;
    'search: for seed in 0..=PICK {
        let mut space = beginning.clone();
        let mut draw = Draw::new(seed);
        for (k, n) in kept.iter_mut().enumerate() {
            let (input, _) = space.stir(NORMAL, &mut draw).unwrap().unwrap();
            let goal = if k == 3 { START } else { [-0.5, 0.5, 0.5, 0.5] };
            if input != goal {
                continue 'search;
            }
            *n += 1;
        }
        found = Some(seed);
        break;
    }
    assert_eq!(found, Some(PICK));
    println!("begin,end,step,matched");
    for (i, n) in kept.into_iter().enumerate() {
        println!("0,{PICK},{},{n}", i + 1);
    }
}

pub fn trace() {
    println!("seed,units,step,a,b,c,d,exact,positive,negative,turns,reported,work,paid,energy,moving,alias_equal");
    for seed in [PICK - 1, PICK, PICK + 1] {
        for units in [0, 1, 8, 16, 17, 18, 32, 64] {
            let price = f64::from(units) / 64.;
            let law = NORMAL.with_report(price);
            let (mut real, mut other) = (start(false, price), start(true, price));
            let mut draws = Draw::new(seed);
            let mut fresh = Draw::new(seed);
            let initial = energy(real.light());
            let mut paid = 0.;
            assert_eq!(real, other);
            for k in 1..=32 {
                let event = real.stir(law, &mut draws).unwrap();
                assert_eq!(event, other.stir(law, &mut fresh).unwrap());
                assert_eq!(real, other);
                let Some((x, e)) = event else {
                    break;
                };
                let [a, b, c, d] = x;
                paid += e.work();
                let left = energy(real.light());
                let p = e.strokes().into_iter().filter(|&v| v == 1).count();
                let read = e.0.iter().filter(|m| m.report > 0.).count();
                close(initial, left + paid);
                println!("{seed},{units},{k},{a:.17},{b:.17},{c:.17},{d:.17},{},{p},{},{},{read},{:.17},{paid:.17},{left:.17},{},1",
                    flag(x==START),e.acts()-p,e.bodies(),e.work(),real.light().len());
            }
        }
    }
}

fn fresh(args: &[&str], input: &str) -> String {
    let mut path = std::env::current_exe().unwrap();
    path.pop();
    assert!(path.ends_with("examples"));
    path.pop();
    path.push(format!("landfall{}", std::env::consts::EXE_SUFFIX));
    let mut child = Command::new(path)
        .args(args)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    String::from_utf8(result.stdout).unwrap()
}

fn parse(s: &str) -> Vec<f64> {
    s.split_whitespace().map(|x| x.parse().unwrap()).collect()
}

fn one(native: bool, x: [f64; 4], units: usize) -> ([f64; 4], String) {
    let fee = units as f64 / 64.;
    if native {
        let request = x.map(|v| v.to_string()).join(" ");
        let result = if units == 0 {
            fresh(&["meet"], &request)
        } else {
            fresh(&["report", &fee.to_string()], &request)
        };
        let mut lines = result.lines();
        (
            parse(lines.next().unwrap()).try_into().unwrap(),
            lines.collect(),
        )
    } else {
        let e = NORMAL.with_report(fee).meet(x);
        let strokes =
            e.0.into_iter()
                .filter_map(|m| {
                    let v = if units == 0 {
                        m.stroke()
                    } else {
                        m.completion()
                    };
                    match v {
                        1 => Some('+'),
                        -1 => Some('-'),
                        _ => None,
                    }
                })
                .collect();
        (e.light(), strokes)
    }
}

fn service(native: bool, signs: &str) -> (usize, usize) {
    let mut accepted = 0;
    for sign in signs.chars() {
        let accepted_here = if native {
            match fresh(&["serve"], &sign.to_string()).trim() {
                "settle" => true,
                "decline" => false,
                _ => unreachable!(),
            }
        } else {
            sign == '+'
        };
        accepted += flag(accepted_here);
    }
    (accepted, signs.len() - accepted)
}

fn contact(native: bool, past: &str, units: usize, k: usize, x: [f64; 4]) -> [f64; 4] {
    let (y, signs) = one(native, x, units);
    let (accepted, declined) = service(native, &signs);
    let work = energy(&x) - energy(&y);
    let [a, b, c, d] = x;
    let [p, q, r, s] = y;
    println!("{past},{units},{k},{a:.17},{b:.17},{c:.17},{d:.17},{p:.17},{q:.17},{r:.17},{s:.17},{accepted},{declined},{work:.17}");
    y
}

pub fn processes(native: bool) {
    println!("past,units,step,a,b,c,d,out_a,out_b,out_c,out_d,settle,decline,work");
    for past in ["born", "apart"] {
        for units in [0, 1, 18] {
            let price = units as f64 / 64.;
            let prepared = if native {
                parse(&fresh(&["spray", past, &price.to_string()], ""))
            } else {
                spray(past == "apart", price)
            };
            assert_eq!(prepared.len(), 28);
            let mut bag = Radiance::new(prepared);
            bag.admit(QUESTION);
            let mut draw = Draw::new(PICK);
            for k in 1..=4 {
                let x = bag.take(&mut draw).unwrap().unwrap();
                for ray in contact(native, past, units, k, x) {
                    bag.admit(ray);
                }
            }
        }
    }
    for units in [0, 1, 18] {
        contact(native, "no_question", units, 1, [0., 1., 1., 1.]);
        contact(native, "question_only", units, 1, [QUESTION, 0., 0., 0.]);
    }
}
