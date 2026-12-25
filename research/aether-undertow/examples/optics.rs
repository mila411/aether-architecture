//! Probes of the whole field, controls and restarts.
use aether_ebb::{preparation, press, Field};
use aether_undertow::{Launch, Profile, Sheet};

pub fn launches() {
    println!("launch,length,total,mean,knots");
    for l in Launch::ALL {
        let p = l.profile();
        let knots = p
            .knots()
            .iter()
            .map(f64::to_string)
            .collect::<Vec<_>>()
            .join("/");
        println!(
            "{l:?},{},{:.15},{},{knots}",
            p.length(),
            p.energy(),
            p.mean()
        );
    }
}

pub fn field() {
    print!("launch,age,site,light,optical,internal");
    for i in 0..40 {
        print!(",u{i}")
    }
    println!();
    for launch in Launch::ALL {
        let p = launch.profile();
        let x = match launch {
            Launch::A | Launch::B => 7.,
            Launch::P | Launch::Q => 2.,
            _ => 0.,
        };
        for j in 0..=16 * p.knots().len() {
            let t = j as f64 / 8.;
            let k = p.optical(t);
            print!(
                "{launch:?},{t},{x},{:.12},{k:.12},{:.12}",
                p.light(x, t),
                p.energy() - k
            );
            for i in 0..40 {
                print!(",{:.9}", p.light(i as f64 * p.length() / 40., t))
            }
            println!()
        }
    }
}

fn entropy(mut f: Field, mut t: f64) -> Field {
    while t > 0. {
        let flight = f.flight().unwrap();
        let h = flight.duration().unwrap_or(t).min(t);
        f = flight.at(h).unwrap();
        t -= h;
    }
    f
}

pub fn bridge() {
    println!("launch,age,translation,ebb,ebb_arcs_equal,ebb_jobs,ebb_price_paid,uniform,hidden,central,central_hidden,optical_gap");
    let [a, b] = [false, true].map(|r| preparation::reordered(r).unwrap());
    for (l, o, f) in [(Launch::A, Launch::B, &a), (Launch::B, Launch::A, &b)] {
        let p = l.profile();
        assert_eq!(&Field::through(p.length(), p.knots()).unwrap(), f);
        let mut dates = vec![];
        let paid = press(f.clone(), 5.75, 1. / 16., |t| {
            dates.push(t);
            Ok(())
        })
        .unwrap();
        assert_eq!(dates.len(), paid.strokes);
        for j in 0..=80 {
            let t = j as f64 / 8.;
            let [v, w] = [a.clone(), b.clone()].map(|u| entropy(u, t));
            let e = if l == Launch::A {
                v.energy()
            } else {
                w.energy()
            };
            let jobs = dates.iter().filter(|d| **d <= t).count();
            let eq = u8::from(v.parts() == w.parts());
            let (total, u, c) = (p.energy(), p.optical(t), p.central_optical(t));
            println!(
                "{l:?},{t},{total:.15},{e:.15},{eq},{jobs},{},{u:.15},{:.15},{c:.15},{:.15},{:.15}",
                jobs as f64 / 16.,
                total - u,
                total - c,
                p.distance(&o.profile(), t)
            );
        }
    }
}

pub fn restart() {
    println!(
        "launch,flight,sites,raw,light,energy,flux,energy_flux,uniform_light,uniform_hidden,peak"
    );
    for l in Launch::ALL {
        let p = l.profile();
        let initial = Sheet::capture(&p);
        let other = initial.repeat_column(0);
        for s in [
            -p.half(),
            -1.,
            0.,
            0.125,
            0.5,
            1.,
            2.,
            3.125,
            5.,
            8.,
            20.,
            73.,
        ] {
            let mut max = [0_f64; 8];
            for i in 0..97 {
                let x = i as f64 * p.length() / 97.;
                let t = s + p.half();
                let a = initial.fly(x, s);
                let b = p.read(x, t);
                let c = other.fly(x, s);
                let raw = (0..13)
                    .map(|j| {
                        let v = (j as f64 - 6.) / 6.;
                        (initial.at(x - v * s, v) - p.at(x - v * t)).abs()
                    })
                    .fold(0., f64::max);
                for (q, r) in max.iter_mut().zip([
                    raw,
                    a.light - p.light(x, t),
                    a.energy - b.energy,
                    a.flux - b.flux,
                    a.energy_flux - b.energy_flux,
                    c.light,
                    c.internal() - p.energy() / p.length(),
                    a.light,
                ]) {
                    *q = q.max(r.abs());
                }
            }
            print!("{l:?},{s},97");
            for v in max {
                print!(",{v:.10e}")
            }
            println!()
        }
    }
}

pub fn histogram() {
    println!("launch,age,x,light,internal,flux,energy_flux,derivative,m3,m4,m5,m6,m7,m8");
    for l in Launch::ALL {
        let p = l.profile();
        let t = p.half();
        for j in 0..=4 * p.knots().len() {
            let x = j as f64 / 4.;
            let r = p.read(x, t);
            print!(
                "{l:?},{t},{x},{:.14},{:.14},{:.14},{:.14},{:.14}",
                r.light,
                r.internal(),
                r.flux,
                r.energy_flux,
                p.at(x + t) / t
            );
            for n in 3..=8 {
                print!(",{:.12}", p.moment(x, t, 0, n))
            }
            println!()
        }
    }
}

pub fn finite() {
    println!("launch,directions,age,stage,sites,error,exact_peak,comb_peak,return_error");
    for l in Launch::ALL {
        let p = l.profile();
        for n in [2, 3, 4, 5, 7, 8, 16, 31, 32, 63, 64, 128, 256] {
            let half = n as f64 * p.half();
            for (label, t) in [("fixed", 5.375), ("shift", half), ("whole", 2. * half)] {
                let mut row = [0_f64; 4];
                for j in 0..160 {
                    let x = j as f64 * p.length() / 160.;
                    let a = p.comb(x, t, n);
                    let b = p.light(x, t);
                    let old = p.at(if label == "shift" && n % 2 == 0 {
                        x + p.half()
                    } else {
                        x
                    });
                    for (v, y) in row.iter_mut().zip([a - b, b, a, a - old]) {
                        *v = v.max(y.abs())
                    }
                }
                print!("{l:?},{n},{t},{label},160");
                for v in row {
                    print!(",{v:.10e}")
                }
                println!()
            }
        }
    }
}

/// At the cut y = x + half_period. Equal signed sums of powers of
/// displacements hide the difference from an entire patch of sensors.
fn pair(order: u32) -> [Profile; 2] {
    let count = 1usize << (order + 1);
    let n = 4 * count;
    let first = count - 1;
    let draw = |polarity: f64| {
        let mut v = vec![0.; n];
        for j in 0..count {
            let sign = if j.count_ones() % 2 == 0 { 1. } else { -1. };
            v[(n / 2 + first + 2 * j) % n] = sign * polarity;
        }
        v[n / 2 - count - 1] = 0.25;
        v[n / 2 - count] = -0.25;
        Profile::new(v).unwrap()
    };
    [draw(1.), draw(-1.)]
}

pub fn aperture() {
    println!("order,length,age,flight,blind_through,light_a,light_b,flux_a,flux_b,record_error,extra_error,histogram_error");
    for k in 1..=5 {
        let [a, b] = pair(k);
        let t = a.half();
        let h = t / 2. - 2.;
        for i in 0..=24 {
            let s = if i <= 16 {
                h * i as f64 / 16.
            } else {
                h + (i - 16) as f64 / 4.
            };
            let gap = |j, d| (a.moment(0., t + s, j, d) - b.moment(0., t + s, j, d)).abs();
            let mut low = 0_f64;
            let mut hist = 0_f64;
            for j in 0..=k {
                for d in 1..=6 {
                    let v = gap(j, d);
                    low = low.max(v);
                    if j == 0 {
                        hist = hist.max(v)
                    }
                }
            }
            let (x, y) = (a.read(0., t + s), b.read(0., t + s));
            println!(
                "{k},{},{},{s},{h},{:.14},{:.14},{:.14},{:.14},{low:.10e},{:.10e},{hist:.10e}",
                a.length(),
                t + s,
                x.light,
                y.light,
                x.flux,
                y.flux,
                gap(k + 1, 1)
            );
        }
    }
}
