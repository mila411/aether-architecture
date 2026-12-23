//! Laboratory wiring for the arranged meeting. Every terminal exit, including
//! a misfocused one, contributes to the balance. Numbering never reaches a mode.
use super::{close, flag};
use aether_landfall::{
    energy,
    optics::{flash, split, transpose, QUESTION, START},
    Encounter, Material, NORMAL,
};

const N: usize = 7;

struct Bench {
    kind: Material,
    trace: bool,
    count: usize,
    work: f64,
    reports: f64,
    captured: f64,
    released: f64,
    acts: usize,
    turns: usize,
}

impl Bench {
    fn new(kind: Material, trace: bool) -> Self {
        Self {
            kind,
            trace,
            count: 0,
            work: 0.,
            reports: 0.,
            captured: 0.,
            released: 0.,
            acts: 0,
            turns: 0,
        }
    }
    fn meet(&mut self, step: &str, x: [f64; 4]) -> Encounter {
        let e = self.kind.meet(x);
        self.count += 1;
        self.work += e.work();
        self.reports += e.0.iter().map(|m| m.report).sum::<f64>();
        self.acts += e.acts();
        self.turns += e.bodies();
        close(energy(&x), energy(&e.light()) + e.work());
        if self.trace {
            for (k, m) in e.0.iter().enumerate() {
                println!(
                    "{},{step},{k},{:.17},{:.17},{:.17},{:.17},{:.17},{},{}",
                    self.count,
                    x[k],
                    m.speed,
                    m.light,
                    m.work,
                    m.turns,
                    m.stroke(),
                    flag(m.revolved())
                );
            }
        }
        e
    }
    fn release(&mut self, x: &[f64]) {
        self.released += energy(x);
    }
    fn attenuate(&mut self, x: f64, pass: f64) -> f64 {
        assert!(pass.abs() <= 1.);
        let v = x * pass;
        self.captured += x * x - v * v;
        v
    }
    fn check(&self, input: f64) {
        close(input, self.work + self.captured + self.released);
    }

    // All four branches disperse. Receive the first exit from each
    // crossed group. Three will go onward. Release every other exit.
    fn recover(&mut self, light: [f64; 4]) -> ([f64; 3], [f64; 3]) {
        let [fast, a, b, c] = light;
        let rays = self.meet("fan", split(fast)).light();
        let spread = rays.map(|v| self.meet("spread", split(v)).light());
        let [spare, u, v, w] = transpose(spread).map(|group| {
            let out = self.meet("focus", group).light();
            self.release(&out[1..]);
            out[0]
        });
        self.release(&[spare]);
        let side = [a, b, c].map(|x| self.meet("mist", split(x)).light());
        let quarters = std::array::from_fn(|i| {
            let group = [side[i][0], side[0][i + 1], side[1][i + 1], side[2][i + 1]];
            let out = self.meet("gather", group).light();
            self.release(&out[1..]);
            out[0]
        });
        ([u, v, w], quarters)
    }
    fn question(&mut self, powered: bool, side: [f64; 3], fresh: f64) -> f64 {
        if powered {
            let [a, b, c] = side;
            let light = self.meet("excite", [fresh, a, b, c]).light();
            self.release(&light[1..]);
            light[0]
        } else {
            self.release(&side);
            fresh
        }
    }
}

pub fn events() {
    println!("event,step,port,incoming,speed,outgoing,work,rotation,stroke,body");
    let mut b = Bench::new(NORMAL, true);
    let origin = b.meet("origin", START);
    let (near, side) = b.recover(origin.light());
    let q = b.question(true, side, flash());
    let answer = b.meet("arrive", [q, near[0], near[1], near[2]]);
    assert_eq!(origin, answer);
    b.release(&answer.light());
    b.check(energy(&START) + flash().powi(2));
}

#[derive(Copy, Clone, PartialEq)]
enum Route {
    Parallel,
    Doubled,
    Crossed,
}
const ROUTES: [Route; 3] = [Route::Parallel, Route::Doubled, Route::Crossed];
impl Route {
    fn word(self) -> &'static str {
        match self {
            Self::Parallel => "parallel",
            Self::Doubled => "doubled",
            Self::Crossed => "crossed",
        }
    }
}
fn donors(i: usize, route: Route) -> [usize; 3] {
    let shift = match route {
        Route::Parallel => return [i; 3],
        Route::Doubled => 2,
        Route::Crossed => 5,
    };
    [
        match i {
            0 => 0,
            6 => 1,
            _ => i + 1,
        },
        (i + shift) % N,
        (i + 3) % N,
    ]
}

fn cut(name: &str, target: usize, i: usize, k: usize) -> f64 {
    let offset = (i + N - target) % N;
    let own = offset == 0;
    let catch = match name {
        "turning" => own && k == 0,
        "one_side" => own && k == 1,
        "side" => own && k != 0,
        "all" => own,
        "near_one" => offset == 1 && k == 0,
        "near_two" => offset == 2 && k == 0,
        "near_three" => offset == 3 && k == 0,
        "remote" => offset != 0 && k == 0,
        "remote_all" => offset != 0,
        "far" => offset == 4 && k == 0,
        "five" => offset == 5 && k == 0,
        "six" => offset == 6 && k == 0,
        "flip" => return if own && k == 0 { -1. } else { 1. },
        "none" | "fresh" | "question" => false,
        _ => unreachable!(),
    };
    if catch {
        0.
    } else {
        1.
    }
}

fn trial(route: Route, powered: bool, target: usize, name: &str, show: bool) -> [usize; 3] {
    let mut b = Bench::new(NORMAL, false);
    let mut u = [[0.; 3]; N];
    let mut q = [0.; N];
    let fresh = if powered { flash() } else { QUESTION };
    for i in 0..N {
        let departure = b.meet("origin", START).light();
        let surviving = std::array::from_fn(|p| b.attenuate(departure[p], cut(name, target, i, p)));
        let (near, side) = b.recover(surviving);
        u[i] = near;
        let lamp = b.attenuate(
            fresh,
            if name == "fresh" && i == target {
                0.
            } else {
                1.
            },
        );
        let probe = b.question(powered, side, lamp);
        q[i] = b.attenuate(
            probe,
            if name == "question" && i == target {
                0.
            } else {
                1.
            },
        );
    }
    let mut used = [[false; 3]; N];
    let mut answers = Vec::new();
    for (j, &probe) in q.iter().enumerate() {
        let [x, y, z] = donors(j, route);
        if route == Route::Crossed {
            assert!(x != y && x != z && y != z);
        }
        for (k, i) in [x, y, z].into_iter().enumerate() {
            assert!(!used[i][k]);
            used[i][k] = true;
        }
        let input = [probe, u[x][0], u[y][1], u[z][2]];
        let result = b.meet("arrive", input);
        b.release(&result.light());
        answers.push((input, result));
    }
    assert!(used.into_iter().flatten().all(|v| v));
    let input = (N as f64) * (energy(&START) + fresh * fresh);
    b.check(input);
    let (light, result) = answers[target];
    let [probe, a, d, c] = light;
    let [i, j, k] = donors(target, route);
    let exact = flag(light == START);
    let env = flag(light[1..] == START[1..]);
    let matches = answers.iter().filter(|(l, _)| *l == START).count();
    let bodies: usize = answers.iter().map(|(_, e)| e.bodies()).sum();
    let paid: usize = answers.iter().map(|(_, e)| e.acts()).sum();
    let route = route.word();
    let source = if powered { "formed" } else { "direct" };
    let m = result.0[0];
    if show {
        println!("{route},{source},{target},{name},{i},{j},{k},{probe:.17},{a:.17},{d:.17},{c:.17},{env},{exact},{},{},{:.17},{},{},{matches},{paid},{bodies},{input:.17},{:.17},{:.17},{:.17},{},{},{}",
        m.stroke(),flag(m.revolved()),m.turns,result.acts(),result.bodies(),b.work,b.captured,b.released,b.acts,b.turns,b.count);
    }
    [matches, paid, bodies]
}

pub fn crossings() {
    println!("route,question,pair,cut,a_from,b_from,c_from,probe,a,b,c,environment,exact,stroke,body,rotation,acts,bodies,copies,late_acts,late_bodies,input,work,catch,exit,all_acts,all_bodies,meetings");
    for route in ROUTES {
        for powered in [false, true] {
            for target in 0..N {
                for name in [
                    "none",
                    "turning",
                    "one_side",
                    "side",
                    "all",
                    "near_one",
                    "near_two",
                    "near_three",
                    "remote",
                    "remote_all",
                    "far",
                    "five",
                    "six",
                    "fresh",
                    "question",
                    "flip",
                ] {
                    trial(route, powered, target, name, true);
                }
            }
        }
    }
}

pub fn names() {
    fn count(route: Route, p: &mut [usize; N], k: usize, hist: &mut [[usize; N + 1]; N + 1]) {
        if k == N {
            let same = p.iter().enumerate().filter(|(i, j)| *i == **j).count();
            let own = p
                .iter()
                .enumerate()
                .filter(|(i, j)| donors(*i, route).contains(j))
                .count();
            hist[same][own] += 1;
        } else {
            for j in k..N {
                p.swap(k, j);
                count(route, p, k + 1, hist);
                p.swap(k, j);
            }
        }
    }
    println!("route,same_number,contains_paired_ray,pairings,exact,paid,turns");
    for route in ROUTES {
        let [matches, paid, bodies] = trial(route, false, 0, "none", false);
        let mut hist = [[0; N + 1]; N + 1];
        count(route, &mut std::array::from_fn(|i| i), 0, &mut hist);
        assert_eq!(hist.iter().flatten().sum::<usize>(), 5040);
        for (i, row) in hist.iter().enumerate() {
            for (j, n) in row.iter().enumerate() {
                println!("{},{i},{j},{n},{matches},{paid},{bodies}", route.word());
            }
        }
    }
}

pub fn cycles() {
    println!("material,loss_ppm,cycle,probe,a,b,c,exact,max_difference,acts,turns,prior_acts,prior_turns,source,work,catch,released,flying");
    for (name, kind) in [
        ("reference", NORMAL),
        ("half", Material::new(NORMAL.price(), NORMAL.price() / 2.)),
        ("free", Material::new(NORMAL.price(), 0.)),
    ] {
        for lost in [0_u32, 1, 100, 1000, 10000, 100000] {
            let mut b = Bench::new(kind, false);
            let mut previous = b.meet("origin", START).light();
            for n in 1..=32 {
                let remnant = previous.map(|v| b.attenuate(v, 1. - f64::from(lost) / 1e6));
                let (near, side) = b.recover(remnant);
                let q = b.question(true, side, flash());
                let x = [q, near[0], near[1], near[2]];
                let error = x
                    .into_iter()
                    .zip(START)
                    .map(|(u, v)| (u - v).abs())
                    .fold(0., f64::max);
                let other = b.acts;
                let short = b.turns;
                let e = b.meet("arrival", x);
                previous = e.light();
                let source = energy(&START) + f64::from(n) * flash().powi(2);
                let flying = energy(&previous);
                close(source, b.work + b.captured + b.released + flying);
                println!("{name},{lost},{n},{q:.17},{:.17},{:.17},{:.17},{},{error:.17},{},{},{other},{short},{source:.17},{:.17},{:.17},{:.17},{flying:.17}",near[0],near[1],near[2],flag(x==START),e.acts(),e.bodies(),b.work,b.captured,b.released);
            }
        }
    }
}

pub fn exchange() {
    println!("case,recipient,probe,a,b,c,stroke,body,rotation,positive,negative,turns,input,work,catch,exit");
    for name in [
        "keep",
        "exchange",
        "one",
        "erase",
        "no_question",
        "turn_question",
        "impostor",
    ] {
        let mut b = Bench::new(NORMAL, false);
        let mut fans = [1., -1.].map(|s| {
            let e = b.meet("start", START.map(|a| a * s));
            let (units, side) = b.recover(e.light());
            b.release(&side);
            units
        });
        let mut input = 2. * (energy(&START) + QUESTION.powi(2));
        match name {
            "exchange" => fans.swap(0, 1),
            "one" => {
                let [a, c] = &mut fans;
                std::mem::swap(&mut a[0], &mut c[0]);
            }
            "erase" | "impostor" => {
                for (i, row) in fans.iter_mut().enumerate() {
                    for x in &mut *row {
                        *x = b.attenuate(*x, 0.);
                    }
                    if name == "impostor" {
                        let sign = if i == 0 { 1. } else { -1. };
                        let separate = [-sign, sign, sign, sign];
                        input += energy(&separate);
                        let groups =
                            transpose(separate.map(|x| b.meet("independent", split(x)).light()));
                        let [spare, x, y, z] = groups.map(|g| {
                            let out = b.meet("stranger", g).light();
                            b.release(&out[1..]);
                            out[0]
                        });
                        b.release(&[spare]);
                        *row = [x, y, z];
                    }
                }
            }
            _ => {}
        }
        let probe = match name {
            "turn_question" => -QUESTION,
            "no_question" => {
                b.captured += 2. * QUESTION.powi(2);
                0.
            }
            _ => QUESTION,
        };
        let results = fans.map(|[a, c, d]| {
            let e = b.meet("arrival", [probe, a, c, d]);
            b.release(&e.light());
            e
        });
        b.check(input);
        for (i, e) in results.iter().enumerate() {
            let [a, c, d] = fans[i];
            let pos = e.strokes().iter().filter(|&&s| s == 1).count();
            let m = e.0[0];
            println!("{name},{i},{probe},{a},{c},{d},{},{},{:.17},{pos},{},{},{input:.17},{:.17},{:.17},{:.17}",m.stroke(),flag(m.revolved()),m.turns,e.acts()-pos,e.bodies(),b.work,b.captured,b.released);
        }
    }
}

pub fn report() {
    println!("units,price,cycle,probe,a,b,c,exact,act,body,read,rotation,source,first_work,second_work,exit,flying,alias_equal,prior_turns");
    for units in 0..=64 {
        let price = f64::from(units) / 64.;
        let mut b = Bench::new(NORMAL.with_report(price), false);
        let mut x = START;
        let mut source = energy(&x);
        for n in 0..=32 {
            let before = b.turns;
            let e = b.meet("arrival", x);
            let mode = e.0[0];
            let flying = energy(&e.light());
            close(source, b.work + b.released + flying);
            // The first renewal also has a disjoint preparation that never
            // paid for the original turn. Compare every output and stroke.
            let alias = if n == 1 {
                let r = (4. - price).sqrt() / 2.;
                let independent = [-r, r, r, r].map(|v| {
                    let item = b.kind.meet(split(v));
                    assert_eq!(item.acts(), 0);
                    item.light()
                });
                let other = transpose(independent).map(|v| {
                    let item = b.kind.meet(v);
                    assert_eq!(item.acts(), 0);
                    item.light()[0]
                });
                let alien = [QUESTION, other[1], other[2], other[3]];
                assert_eq!(alien, x);
                assert_eq!(b.kind.meet(alien), e);
                "1"
            } else {
                "-"
            };
            println!("{units},{price},{n},{:.17},{:.17},{:.17},{:.17},{},{},{},{},{:.17},{source:.17},{:.17},{:.17},{:.17},{flying:.17},{alias},{before}",
                x[0],x[1],x[2],x[3],flag(x==START),mode.stroke(),flag(mode.revolved()),mode.completion(),mode.turns,
                b.work-b.reports,b.reports,b.released);
            if n < 32 {
                let ([a, c, d], side) = b.recover(e.light());
                let q = b.question(true, side, flash());
                source += flash().powi(2);
                x = [q, a, c, d];
            }
        }
    }
}
