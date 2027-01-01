#![forbid(unsafe_code)]
//! Two simultaneous preparations on a long line. No additional light
//! arrives from outside. The distant change cannot enter the new triple
//! in the discrete stencil before the end of this experiment.
mod common;
use aether_loom::{lab::Spot, probe::bound};
use aether_purl::{Medium, Sea};
use std::fmt::Write;
fn prepare<const N: usize>(early: bool) -> Sea<N> {
    let m = Medium::new(1., 1., 2., 64).unwrap();
    let mut w = Sea::resting(aether_loom::Line::straight());
    for i in 0..N {
        let v = if i % 2 == 0 { 1. / 128. } else { -1. / 128. };
        w.line.0[i].a = v;
        w.line.0[i].b = v;
        w.wave[i].r = v;
        w.wave[i].p = v;
    }
    // Prepare one local pulse at release. The alternative rotates
    // the three points into the two variables of the shear wave.
    w.line.0[N - 1].a += 2.25;
    w.line.0[1].a -= 2.25;
    for (i, d) in [(N - 1, -0.875), (1, -0.875), (0, 1.75)] {
        w.line.0[i].b += d;
    }
    if !early {
        for i in [N - 1, 0, 1] {
            std::mem::swap(&mut w.line.0[i].a, &mut w.wave[i].p);
            std::mem::swap(&mut w.line.0[i].b, &mut w.wave[i].r);
        }
    }
    // The same compact, deliberately delayed disturbance in both.
    let mut x = Sea::resting(aether_loom::Line::<64>::straight());
    x.line.0[31].a = 2.25;
    x.line.0[33].a = -2.25;
    x.line.0[31].b = -0.875;
    x.line.0[33].b = -0.875;
    x.line.0[32].b = 1.75;
    x.reverse();
    for _ in 0..3 * 64 {
        m.step(&mut x);
    }
    x.reverse();
    for i in 0..64 {
        let k = N / 2 - 32 + i;
        let q = x.line.0[i];
        w.line.0[k].x += q.x;
        w.line.0[k].y += q.y;
        w.line.0[k].a += q.a;
        w.line.0[k].b += q.b;
        w.wave[k].p += x.wave[i].p;
        w.wave[k].r += x.wave[i].r;
    }
    w
}
struct Stats {
    active: Vec<Spot>,
    energy: f64,
    third: f64,
    sums: [f64; 6],
    error: f64,
    worst: f64,
    last_old: usize,
    first_new: usize,
    last_new: usize,
    old: usize,
    new: usize,
    old_sign: i8,
    new_sign: i8,
    other: usize,
    gap: f64,
    before: f64,
    remote: f64,
}
impl Stats {
    fn init<const N: usize>(w: &Sea<N>) -> Self {
        Self {
            active: vec![Spot::default(); N],
            energy: w.energy(),
            third: w.third(),
            sums: w.sums(),
            error: 0.,
            worst: 0.,
            last_old: 0,
            first_new: 0,
            last_new: 0,
            old: 0,
            new: 0,
            old_sign: 0,
            new_sign: 0,
            other: 0,
            gap: f64::INFINITY,
            before: f64::INFINITY,
            remote: f64::INFINITY,
        }
    }
    fn read<const N: usize>(&mut self, w: &Sea<N>, k: usize, rate: usize) {
        self.error = self.error.max((w.energy() - self.energy).abs());
        for (p, q) in self.sums.into_iter().zip(w.sums()) {
            self.worst = self.worst.max((p - q).abs());
        }
        for (i, s) in self.active.iter_mut().enumerate() {
            let b = w.line.bend(i);
            s.read(k, b.shape());
            if i == 0 {
                if s.two {
                    self.last_old = k;
                }
                if s.fresh && s.run == rate + 1 {
                    self.old = k;
                    self.old_sign = s.side;
                }
            } else if i == N / 2 {
                if s.two {
                    if self.first_new == 0 {
                        self.first_new = k;
                    }
                    self.last_new = k;
                }
                if s.fresh && s.run == rate + 1 {
                    self.new = k;
                    self.new_sign = s.side;
                }
            } else {
                self.other += usize::from(s.two);
            }
        }
    }
    fn step<const N: usize>(
        &mut self,
        m: Medium,
        w: &mut Sea<N>,
        k: usize,
        rate: usize,
        early: bool,
    ) {
        m.inspect(w, |a, b| {
            let check_gap = k > 21 * rate / 8 && k <= 25 * rate / 8;
            if check_gap || (!early && k <= 3 * rate) {
                let v = bound(a, b);
                if check_gap {
                    self.gap = self.gap.min(v);
                }
                if !early && k <= 3 * rate {
                    self.before = self.before.min(v);
                }
            }
            // Even a tilt cannot create two minima on a chord with s>0.
            for i in 0..N {
                if i == N / 2 || i == 0 {
                    continue;
                }
                let l = (i + N - 1) % N;
                self.remote = self
                    .remote
                    .min(2. + a.0[l].x + a.0[i].x)
                    .min(2. + b.0[l].x + b.0[i].x);
            }
        });
    }
}
fn trial<const N: usize>(rate: usize) -> (String, String) {
    let m = Medium::new(1., 1., 2., rate).unwrap();
    let mut a = prepare::<N>(true);
    let mut b = prepare::<N>(false);
    let mut left = Stats::init(&a);
    let mut right = Stats::init(&b);
    assert_eq!(left.energy, right.energy);
    let mut series = String::new();
    let mut result = String::new();
    let mut equal = 0;
    let bound = 37 * 6 * rate;
    let separated = N / 2 > bound + 2;
    for k in 0..=6 * rate {
        if k > 0 {
            left.step(m, &mut a, k, rate, true);
            right.step(m, &mut b, k, rate, false);
        }
        left.read(&a, k, rate);
        right.read(&b, k, rate);
        let j = N / 2;
        let x = a.local(j);
        let y = b.local(j);
        let same = x.values().map(f64::to_bits) == y.values().map(f64::to_bits);
        equal += usize::from(same);
        writeln!(
            series,
            "{N},{rate},{k},{},{},{},{},{},{},{same},{:.10},{:.10},{:.10}",
            left.active[0].side,
            right.active[0].side,
            left.active[0].two,
            right.active[0].two,
            left.active[j].two,
            left.active[j].side,
            x.bend().z,
            x.force(m),
            x.power(m)
        )
        .unwrap();
    }
    if separated {
        assert_eq!(equal, 6 * rate + 1);
    }
    for (arm, v) in [("early", left), ("single", right)] {
        assert!(v.error < 2e-5 && v.worst < 1e-8);
        let start = if arm == "single" { v.before } else { 0. };
        writeln!(result,"{N},{rate},{arm},{bound},{separated},{equal},{:.11},{:.11},{},{},{},{},{},{},{},{},{:.8e},{:.8e},{:.8e},{:.8e},{:.8e}",v.energy,v.third,v.old,v.old_sign,v.last_old,v.first_new,v.new,v.new_sign,v.last_new,v.other,v.gap,start,v.remote,v.error,v.worst).unwrap();
    }
    (result, series)
}
fn main() {
    let r = common::Run::start();
    let small = r.small;
    // The arrays in the full experiment exceed a default thread's stack.
    // A single worker performs every operation in the same order.
    let (summary,series)=std::thread::Builder::new().stack_size(256*1024*1024).spawn(move||{
        let mut a=String::from("n,rate,arm,radius,separated,same,energy,third,early,old_side,old_last,birth,confirm,side,last,other,gap,before,remote,error,sums\n");
        let mut b=String::from("n,rate,k,old_a,old_b,well_a,well_b,place,side,equal,z,force,power\n");
        let mut save=|(u,v):(String,String)|{a.push_str(&u);b.push_str(&v);};
        save(trial::<128>(64));
        save(trial::<128>(128));
        if !small{
            save(trial::<16384>(32));
            save(trial::<32768>(64));
        }
        (a,b)
    }).unwrap().join().unwrap();
    r.write("distance", &summary);
    r.write("unheard", &series);
}
