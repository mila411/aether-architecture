use aether_wake::{lab::*, opposite::*, *};

pub fn words12() {
    println!("mask,edges,translation,reflection,inlet,first,peak,total,remaining,reverse,linear,delayed,error");
    for m in balanced() {
        let w = signs(m);
        let l = tapped();
        let (d, _, end, err) = observe(w, l, false);
        let (a, b) = opposite::<N>(m as u32);
        let other = [
            observe(w, Law { reverse: true, ..l }, false).0,
            observe(w, Law { twist: 0., ..l }, false).0,
            observe(w, l, true).0,
        ];
        println!(
            "{m:012b},{},{a},{b},{:.10e},{},{:.12e},{:.12e},{end:.12e},{},{},{},{err:.5e}",
            boundaries(m),
            w.common(),
            d.first,
            d.peak,
            d.total,
            other[0].first,
            other[1].first,
            other[2].first
        );
    }
}

#[derive(Default)]
struct Sweep {
    count: usize,
    silence: usize,
    mistake_light: usize,
    mistake_quiet: usize,
    first_light: u32,
    first_quiet: u32,
    last: usize,
    max_silent: f64,
    min_signal: f64,
    example: u32,
    error: f64,
}
impl Sweep {
    fn new() -> Self {
        Self {
            min_signal: f64::INFINITY,
            ..Self::default()
        }
    }
    fn read(&mut self, mask: u32, should_be_quiet: bool, first: usize, relative: f64, error: f64) {
        self.count += 1;
        self.error = self.error.max(error);
        self.last = self.last.max(first);
        if should_be_quiet {
            self.silence += 1;
            self.max_silent = self.max_silent.max(relative);
            if first != 0 {
                self.mistake_light += 1;
                if self.first_light == 0 {
                    self.first_light = mask;
                }
            }
        } else {
            if relative < self.min_signal {
                self.min_signal = relative;
                self.example = mask;
            }
            if first == 0 {
                self.mistake_quiet += 1;
                if self.first_quiet == 0 {
                    self.first_quiet = mask;
                }
            }
        }
    }
    fn print(&self) {
        let sig = if self.min_signal.is_finite() {
            format!("{:.12e}", self.min_signal)
        } else {
            String::new()
        };
        println!(
            ",{},{},{},{},{},{},{},{:.12e},{sig},{},{:.5e}",
            self.count,
            self.silence,
            self.mistake_light,
            self.mistake_quiet,
            self.first_light,
            self.first_quiet,
            self.last,
            self.max_silent,
            self.example,
            self.error
        );
    }
}
const COLUMNS:&str="cases,protected,false_light,false_quiet,first_false_light,first_false_quiet,last,max_protected,min_other,weakest,error";
fn length<const S: usize>() {
    for reverse in [false, true] {
        let mut counts = Sweep::new();
        for m in words::<S>() {
            let (d, _, _, err) = observe(
                word::<S>(m),
                Law {
                    reverse,
                    ..tapped()
                },
                false,
            );
            let (a, b) = opposite::<S>(m);
            counts.read(m, a || b, d.first, d.peak / S as f64, err);
        }
        print!("{S},{}", usize::from(reverse));
        counts.print();
    }
}

pub fn lengths() {
    println!("size,order,{COLUMNS}");
    length::<4>();
    length::<6>();
    length::<8>();
    length::<10>();
    length::<12>();
    length::<14>();
    length::<16>();
}

pub fn optics() {
    println!("factor,value,{COLUMNS}");
    for (name, values) in [
        (
            "intensity",
            &[0.001, 0.01, 0.03, 0.1, 0.25, 0.5, 1., 2., 4., 16., 64.][..],
        ),
        (
            "share",
            &[
                0., 0.00001, 0.0001, 0.001, SHARE, 0.03, 0.1, 0.25, 0.5, 0.75, 1.,
            ],
        ),
        ("window", &[1., 2., 3., 4., 5., 6., 8., 12., 16., 32., 64.]),
        (
            "error",
            &[0., 1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 0.001, 0.01, 0.1, 1.],
        ),
        ("delay", &[0., 1.]),
        ("twist", &[-1., 0., 1.]),
        ("link", &[0., 0.02, 0.1, 0.2, 0.4, 0.8]),
    ] {
        for &v in values {
            let mut an = Sweep::new();
            let mut l = tapped();
            let mut end = WINDOW;
            let mut phase = 0.;
            let mut delay = false;
            let mut amp = 1.;
            match name {
                "intensity" => amp = v.sqrt(),
                "share" => l.leak = v,
                "window" => end = v as usize,
                "error" => phase = v,
                "delay" => delay = v != 0.,
                "twist" => l.twist = v,
                "link" => l.link = v,
                _ => unreachable!(),
            }
            for m in balanced() {
                let mut w = signs(m);
                for x in &mut w.0 {
                    *x = *x * amp;
                }
                w.0[0] = w.0[0].turn(phase);
                let (a, b) = opposite::<N>(m as u32);
                let (d, s, _, err) = observe(w, l, delay);
                let peak = s[..end].iter().map(|p| p.power()).fold(0., f64::max);
                an.read(
                    m as u32,
                    a || b,
                    if d.first <= end { d.first } else { 0 },
                    peak / w.energy(),
                    err,
                );
            }
            print!("{name},{v}");
            an.print();
        }
    }
}
pub fn larger() {
    println!("size,order,{COLUMNS}");
    length::<18>();
    length::<20>();
}

fn front<const S: usize>(base: usize, protected: bool, reverse: bool) {
    let sizes = if protected {
        [6; 6]
    } else {
        [0, 2, 8, 4, 10, 12]
    };
    let mut m = Ring::<S>::still();
    let mut start = 0;
    for (j, x) in sizes.into_iter().enumerate() {
        let end = start + base + x;
        m.0[start..end].fill(if j % 2 == 0 { X } else { X * (-1.) });
        start = end;
    }
    assert_eq!(start, S);
    assert!(m.common() == 0.);
    let l = Law {
        reverse,
        ..tapped()
    };
    let mut out = 0.;
    let mut top = 0f64;
    let mut at = 0;
    for t in 1..=1024 {
        let e = m.step(l);
        out += e.energy();
        let p = collect(&e.leak).power() / S as f64;
        if p > top {
            top = p;
            at = t;
        }
        if [1, 8, 16, 32, 64, 128, 256, 512, 1024].contains(&t) {
            let energy = m.energy();
            let err = (S as f64 - energy - out).abs();
            assert!(err < 1e-8);
            println!("{base},{S},{protected},{},{t},{},{top:.12e},{at},{energy:.12e},{out:.12e},{err:.4e}",usize::from(reverse),t*4<base);
        }
    }
}
pub fn horizon() {
    println!("base,size,protected,order,t,disjoint,peak,peak_at,remaining,exported,error");
    for protected in [false, true] {
        for reverse in [false, true] {
            front::<60>(4, protected, reverse);
            front::<108>(12, protected, reverse);
            front::<252>(36, protected, reverse);
            front::<444>(68, protected, reverse);
            front::<828>(132, protected, reverse);
            front::<1596>(260, protected, reverse);
        }
    }
}
