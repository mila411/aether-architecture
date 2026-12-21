use super::*;

const STEPS: usize = 4096;
type History = [Vec<f64>; 3];
fn record(mut a: World) -> (History, f64) {
    let mut p: History = std::array::from_fn(|_| Vec::with_capacity(STEPS));
    for _ in 0..STEPS {
        let c = a.step();
        for (line, out) in p.iter_mut().zip(c.output) {
            line.push(TAP * energy(&out.field));
        }
    }
    let err = a.error();
    assert!(err < 1e-9);
    (p, err)
}
fn classify(p: &History, n: usize, width: usize, floor: f64) -> [Episodes; 3] {
    std::array::from_fn(|i| episodes(&p[i][..n], width, floor))
}
fn strict([a, b, c]: [Episodes; 3]) -> bool {
    b.after(&a) && c.after(&b) && [a, b, c].iter().all(|x| x.runs == 1 && !x.censored())
}
fn suffix(es: [Episodes; 3], err: f64) {
    for e in es {
        print!(
            ",{},{},{},{},{:.12e},{:.12e},{}",
            e.first,
            e.last,
            e.runs,
            e.lit,
            e.peak,
            e.light,
            e.censored()
        );
    }
    println!(",{},{},{err:.5e}", es[1].after(&es[0]), strict(es));
}
fn head(keys: &str) {
    print!("{keys}");
    for i in 0..3 {
        print!(",first{i},last{i},runs{i},lit{i},peak{i},sum{i},censored{i}");
    }
    println!(",second_after_first,strict,error");
}

pub fn grid() {
    head("exchange,gain,pressure,saturation,early_a,early_b,early_success");
    for exchange in [1. / 256., 1. / 64., 1. / 16., 1. / 4.] {
        for gain in [0.12, 0.18, 0.25, 0.4] {
            for pressure in [3e-4, 1e-6, 1e-11, 1e-16] {
                for saturation in [0.002, 0.02, 0.2] {
                    let law = Law {
                        exchange,
                        gain,
                        pressure,
                        saturation,
                        ..Law::default()
                    };
                    let (p, r) = record(World::new(law, Route::Forward, FLIGHT, flash()));
                    let [a, b, _] = classify(&p, 96 * WIDTH, WIDTH, FLOOR);
                    print!(
                        "{exchange},{gain},{pressure},{saturation},{},{},{}",
                        a.last,
                        b.first,
                        b.after(&a)
                    );
                    suffix(classify(&p, STEPS, WIDTH, FLOOR), r);
                }
            }
        }
    }
}

pub fn change() {
    head("variable,setting");
    let base = relay();
    for name in [
        "dose",
        "gain",
        "pressure",
        "saturation",
        "exchange",
        "link",
        "radiation",
        "loss",
        "leak",
        "flight",
        "sweep",
        "path",
        "start_cell",
        "start_line",
    ] {
        let values: &[f64] = match name {
            "flight" => &[1., 2., 4., 8., 12., 16., 24., 32., 64., 128.],
            "sweep" | "path" => &[0., 1.],
            "start_cell" => &[0., 1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11.],
            "start_line" => &[0., 1., 2.],
            _ => &[0.5, 0.75, 0.9, 0.95, 0.99, 1., 1.01, 1.05, 1.1, 1.25, 1.5],
        };
        for &x in values {
            let mut input = flash();
            let mut law = base;
            let mut flight = FLIGHT;
            let mut path = Route::Forward;
            match name {
                "dose" => input[0][0] = x.sqrt(),
                "gain" => law.gain *= x,
                "pressure" => law.pressure *= x,
                "saturation" => law.saturation *= x,
                "exchange" => law.exchange *= x,
                "link" => law.link *= x,
                "radiation" => law.radiation *= x,
                "loss" => law.loss *= x,
                "leak" => law.leak *= x,
                "flight" => flight = x as usize,
                "sweep" => law.reversed = x > 0.,
                "path" => {
                    if x > 0. {
                        path = Route::Back;
                    }
                }
                "start_cell" => input[0].rotate_right(x as usize),
                "start_line" => input.rotate_right(x as usize),
                _ => unreachable!(),
            }
            let (p, e) = record(World::new(law, path, flight, input));
            print!("{name},{x}");
            suffix(classify(&p, STEPS, WIDTH, FLOOR), e);
        }
    }
}

pub fn scale() {
    head("material,width,relative_floor");
    for (name, law) in [("first", Law::default()), ("relay", relay())] {
        let (p, r) = record(World::new(law, Route::Forward, FLIGHT, flash()));
        for width in [8, 16, 32, 64, 128] {
            for factor in [0.001, 0.01, 0.1, 0.5, 1., 2., 10., 100.] {
                let floor = FLOOR * factor * width as f64 / WIDTH as f64;
                print!("{name},{width},{factor}");
                suffix(classify(&p, STEPS, width, floor), r);
            }
        }
    }
}

/// Full trace of the cases presented in the room. No intervention is
/// conditional on the current output of the material.
pub fn paths() {
    println!("case,block,line,incident,tap,charged,spent,work,motion,heat,thermal_available,flight,exports,bound,error");
    for (name, law, route, first, hide, at) in [
        ("first", Law::default(), Route::Forward, flash(), 0, STEPS),
        ("relay", relay(), Route::Forward, flash(), 0, STEPS),
        ("cut", relay(), Route::Forward, flash(), 1, 256),
        ("late", relay(), Route::Forward, flash(), 1, 320),
        ("balanced", relay(), Route::Comb, twins(), 0, STEPS),
        ("loss", relay(), Route::Comb, twins(), 1, 256),
        ("both", relay(), Route::Comb, twins(), 3, 256),
        ("miss", relay(), Route::Comb, twins(), 1, 320),
        ("diffuse", relay(), Route::Diffuse, twins(), 1, 256),
        ("still", relay(), Route::Forward, NIGHT, 0, STEPS),
    ] {
        let mut a = World::new(law, route, FLIGHT, first);
        let mut prev = a.available();
        for block in 1..=STEPS / WIDTH {
            let (mut receipt, mut p, mut credit, mut debit) = ([0.; 3], [0.; 3], [0.; 3], [0.; 3]);
            for j in 0..WIDTH {
                let t = (block - 1) * WIDTH + j;
                let r = a.expose(std::array::from_fn(|k| t < at || hide >> k & 1 == 0));
                for i in 0..3 {
                    receipt[i] += energy(&r.input[i]);
                    p[i] += TAP * energy(&r.output[i].field);
                    credit[i] += r.output[i].charged.iter().sum::<f64>();
                    debit[i] += r.output[i].spent.iter().sum::<f64>();
                }
            }
            let u = a.available();
            assert!(u + a.exports <= prev + 1e-10 && a.error() < 1e-10);
            prev = u + a.exports;
            for (i, s) in a.sheets.iter().enumerate() {
                println!("{name},{block},{i},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{u:.12e},{:.5e}",receipt[i],p[i],credit[i],debit[i],s.stored(),s.motion(),s.heat(),s.available_heat(),a.guides.contents(),a.exports,a.error());
            }
        }
    }
}

pub fn profile() {
    println!("case,contact,bond,temperature,work,velocity,strain,charge,tap");
    for (name, law, input) in [
        ("first", Law::default(), flash()[0]),
        ("relay", relay(), flash()[0]),
        ("bars", Law::default(), seams::pulse(0b101010101010)),
        ("half", Law::default(), seams::pulse(63)),
    ] {
        let mut a = Sheet::new(law, [AMBIENT; N]).unwrap();
        for n in 1..=1024 {
            let r = a.step(if n == 1 { &input } else { &DARK });
            if n <= 4 || n % 16 == 0 {
                for j in 0..N {
                    println!(
                        "{name},{n},{j},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                        a.temperatures()[j],
                        a.reserves()[j],
                        a.velocity()[j],
                        a.strain()[j],
                        r.charged[j],
                        TAP * r.field[j].powi(2)
                    );
                }
            }
        }
    }
}

pub fn isolate() {
    println!("case,from,to,contact,mode,pre_work,pre_motion,pre_availability,work,thermal,received,spent,radiated,first,last,runs,peak,final,error");
    for (name, law, route, first, cut, from, to) in [
        (
            "first",
            Law::default(),
            Route::Forward,
            flash(),
            STEPS,
            0,
            1,
        ),
        ("relay", relay(), Route::Forward, flash(), STEPS, 0, 1),
        ("next", relay(), Route::Forward, flash(), STEPS, 1, 2),
        ("loss", relay(), Route::Comb, twins(), 256, 1, 2),
    ] {
        let mut a = World::new(law, route, FLIGHT, first);
        for t in 0..=1024 {
            if t % 32 == 0 || t % 32 == FLIGHT {
                let s = &a.sheets[to];
                for mode in ["isolate", "quench", "continue"] {
                    let mut w = a.clone();
                    if mode == "quench" {
                        w.sheets[to].quench();
                    }
                    let onset = w.sheets[to].clone();
                    let mut inputs = 0.;
                    let mut spent = 0.;
                    let mut sent = 0.;
                    let mut p = [0.; 32];
                    for j in 0..1024 {
                        let r = if mode == "continue" {
                            let c = w.expose([t + j < cut, true, true]);
                            inputs += energy(&c.input[to]);
                            c.output[to]
                        } else {
                            w.sheets[to].step(&DARK)
                        };
                        spent += r.spent.iter().sum::<f64>();
                        let light = energy(&r.field);
                        p[j / WIDTH] += TAP * light;
                        sent += light;
                    }
                    let e = episodes(&p, 1, FLOOR);
                    let left = w.sheets[to].total();
                    let err = (onset.total() + inputs - sent - left).abs();
                    assert!(err < 1e-10 && sent <= onset.available() + inputs + 1e-10);
                    println!("{name},{from},{to},{t},{mode},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{inputs:.12e},{spent:.12e},{sent:.12e},{},{},{},{:.12e},{left:.12e},{err:.5e}",s.stored(),s.motion(),s.available(),onset.stored(),onset.available_heat(),e.first,e.last,e.runs,e.peak);
                }
            }
            a.expose([t < cut, true, true]);
        }
    }
}
