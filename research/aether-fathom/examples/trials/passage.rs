use super::*;

pub(super) const DEEP: Kick = Kick {
    radius: 4.,
    rate: 3.,
    tilt: 1.,
};
pub(super) const FAST: Kick = Kick {
    radius: 3.,
    rate: 3.,
    tilt: 2.,
};

pub fn episodes() {
    println!("case,h,dt,half,rate,tilt,radius,drag,harmonic,energy,final,heat,max_error,peak,count,event,begin,end,crown,x,q,width,islands");
    let law = Law::new(0.1);
    for (name, l, half, k) in [
        ("deep", law, 96., DEEP),
        ("wide", law, 144., DEEP),
        ("coarse", Law::new(0.2), 96., DEEP),
        ("short", Law { dt: 0.0125, ..law }, 96., DEEP),
        ("fine", Law::new(0.05), 96., DEEP),
        ("left", law, 96., Kick { tilt: -1., ..DEEP }),
        ("still", law, 96., Kick { tilt: 0., ..DEEP }),
        ("weak", law, 96., Kick { rate: 1., ..DEEP }),
        ("fast", law, 96., FAST),
        (
            "spring",
            Law {
                harmonic: true,
                ..law
            },
            96.,
            DEEP,
        ),
        ("mist", Law { drag: 0.002, ..law }, 96., DEEP),
        ("loss", Law { drag: 0.01, ..law }, 96., DEEP),
    ] {
        let mut a = guide(l, half, k);
        let mut ev = vec![];
        let (energy, mut heat) = (a.energy(), 0.);
        let mut error: f64 = 0.;
        let mut peak: f64 = 0.;
        let n = ticks(l, 80.);
        for t in 0..=n {
            let r = ridge(&a);
            peak = peak.max(r.peak.abs());
            record(&mut ev, t, r);
            error = error.max((a.energy() + heat - energy).abs());
            if t < n {
                heat += a.step();
            }
        }
        let row = format!(
            "{name},{},{},{half},{},{},{},{},{},{energy},{},{heat},{error},{peak},{}",
            l.h,
            l.dt,
            k.rate,
            k.tilt,
            k.radius,
            l.drag,
            flag(l.harmonic),
            a.energy(),
            ev.len()
        );
        if ev.is_empty() {
            println!("{row},0,-1,-1,-1,0,0,0,0")
        }
        for (j, e) in ev.iter().enumerate() {
            let end = if e.end <= n { e.end as i64 } else { -1 };
            println!(
                "{row},{},{},{end},{},{},{},{},{}",
                j + 1,
                e.begin,
                e.crown,
                e.r.place,
                e.r.peak,
                e.r.width,
                e.most
            )
        }
    }
}

/// Full line for the count, central slice for the plot.
pub fn profiles() {
    println!("step,site,q,p,energy");
    let mut a = guide(Law::new(0.1), 96., DEEP);
    for t in 0..=3200 {
        if t % 10 == 0 {
            for j in (-40..=280).step_by(2) {
                let i = (a.origin() as i32 + j) as usize;
                let v = a.sites[i];
                println!("{t},{j},{:.8},{:.8},{:.8}", v.q, v.p, a.energy_at(i));
            }
        }
        a.step();
    }
}

// The pinned endpoints have zero kinetic energy. Include their half-bonds.
fn side(a: &Line, b: usize) -> (f64, f64) {
    let l = a.law();
    let e = (b + 1..a.sites.len()).map(|i| a.energy_at(i)).sum::<f64>();
    let correction = l.h * l.dt * l.dt / 8.
        * (b + 1..a.sites.len() - 1)
            .map(|i| a.acceleration(i).powi(2))
            .sum::<f64>();
    (e, correction)
}

/// Flux to the right across b | b+1. The trapezoid remainder is
/// evaluated independently of both side totals.
fn transfer(a: &Line, d: &Line, b: usize) -> (f64, f64, f64) {
    let l = a.law();
    let q = |i: usize| a.sites[i].q;
    let r = |i: usize| d.sites[i].q;
    let w = |i: usize| a.sites[i].p + 0.5 * l.dt * a.acceleration(i);
    let j = -0.25 * l.dt * (w(b) + w(b + 1)) * (q(b + 1) - q(b) + r(b + 1) - r(b)) / l.h;
    let (mut rem, mut bound) = (0., 0.);
    for i in b + 1..a.sites.len() - 1 {
        rem += q(i).cos() - r(i).cos() - 0.5 * (r(i) - q(i)) * (q(i).sin() + r(i).sin());
        bound += (r(i) - q(i)).abs().powi(3) / 12.;
    }
    (j, l.h * rem, l.h * bound)
}
fn window(a: &Line) -> (f64, f64) {
    let width = 1 + 2 * (3. / a.law().h).round() as usize;
    let energy: Vec<_> = (0..a.sites.len()).map(|i| a.energy_at(i)).collect();
    let mut current: f64 = energy[..width].iter().sum();
    let mut best = current;
    for i in width..energy.len() {
        current += energy[i] - energy[i - width];
        best = best.max(current);
    }
    (best, energy.iter().sum())
}

pub fn blanks() {
    println!("case,h,dt,gap,begin,end,margin,cut,before,after,flux,correction,remainder,bound,residual,min_fraction,max_fraction,quiet,quiet_peak");
    for (name, l, k) in [
        ("deep", Law::new(0.1), DEEP),
        ("fine", Law::new(0.05), DEEP),
        ("fast", Law::new(0.1), FAST),
    ] {
        let mut a = guide(l, 96., k);
        let (ev, _) = sequence(&mut a.clone(), ticks(l, 80.));
        let mut t = 0;
        for (j, pair) in ev.windows(2).enumerate() {
            let first = pair[0].end;
            let last = pair[1].begin - 1;
            while t < first {
                a.step();
                t += 1;
            }
            // Resolve an exact midpoint at a site towards the right bond.
            let index = |e: Episode| (e.r.place / l.h).round() as usize;
            let b = a.origin() + (index(pair[0]) + index(pair[1])) / 2;
            let cut = a.x(b) + l.h / 2.;
            let (before, c0) = side(&a, b);
            let (mut minimum, mut maximum) = (1_f64, 0_f64);
            let (mut quiet, mut quiet_peak) = (t, PI);
            let mut margin = PI;
            let (mut flux, mut rem, mut bound) = (0., 0., 0.);
            loop {
                let (local, total) = window(&a);
                let r = ridge(&a);
                assert_eq!(r.islands, 0);
                if r.peak.abs() < quiet_peak {
                    quiet = t;
                    quiet_peak = r.peak.abs();
                }
                minimum = minimum.min(local / total);
                maximum = maximum.max(local / total);
                if t == last {
                    break;
                }
                margin = margin.min(a.clearance());
                let old = a.clone();
                a.step();
                t += 1;
                let (f, r, bound_step) = transfer(&old, &a, b);
                flux += f;
                rem += r;
                bound += bound_step;
            }
            let (after, c1) = side(&a, b);
            let correction = c1 - c0;
            let residual = after - before - flux - correction - rem;
            assert!(residual.abs() < 1e-10 && rem.abs() <= bound + 1e-12);
            println!("{name},{},{},{},{first},{last},{margin},{cut},{before},{after},{flux},{correction},{rem},{bound},{residual},{minimum},{maximum},{quiet},{quiet_peak}",l.h,l.dt,j+1);
        }
    }
}
