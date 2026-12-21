use super::*;

pub fn crossing() {
    let p = Plan::plain(false, false);
    let q = Plan { right: -1, ..p };
    let n = p.length();
    let mid = n / 2;
    let mut same = p.sheet();
    let mut rev = q.sheet();
    let mut a = p.sheet();
    let mut b = p.sheet();
    println!("t,same,opposite,alone,energy_gap,max_site_gap,strip_gap,superposition,same_overlap,opposite_overlap,same_speed,opposite_speed,different_sites");
    for t in 0..=52 {
        let mut delta = 0f64;
        let mut strip = 0f64;
        let mut mismatch = 0f64;
        let mut different = 0;
        for i in 0..n {
            let x = same.field[i];
            let y = rev.field[i];
            let f = a.field[i];
            let g = b.field[i];
            let h = (x.energy() - y.energy()).abs();
            delta = delta.max(h);
            if i.abs_diff(mid) < p.range - p.width / 2 {
                strip = strip.max(h);
                assert_eq!(x.right, y.right);
                assert_eq!(x.left, -y.left);
                assert_eq!(h, 0.);
            }
            for error in [
                x.right - (f.right + g.right),
                x.left - (f.left + g.left),
                y.right - (f.right - g.right),
                y.left - (f.left - g.left),
            ] {
                mismatch = mismatch.max(error.abs());
            }
            if p.air.transmission(x) != p.air.transmission(y) {
                different += 1;
            }
        }
        let x = View::inspect(&same);
        let y = View::inspect(&rev);
        println!(
            "{t},{},{},{},{},{delta},{strip},{mismatch},{},{},{},{},{different}",
            x.total,
            y.total,
            View::inspect(&a).total + View::inspect(&b).total,
            (x.energy - y.energy).abs(),
            x.overlap,
            y.overlap,
            x.peak,
            y.peak
        );
        same.tick(|i| p.light(t, i));
        rev.tick(|i| q.light(t, i));
        a.tick(|i| if i < mid { p.light(t, i) } else { Beam::OFF });
        b.tick(|i| if i >= mid { p.light(t, i) } else { Beam::OFF });
    }
}

// External probes pay on separate copies. The continuing motion sees none.
pub fn reflection() {
    let p = Plan::plain(true, true);
    let mut s = p.sheet();
    println!("t,first,probe,sites,capacity,return_total,return_far,pass_far,velocity_far,mean,after,heat,error");
    for t in 0..=128 {
        for a in [1, -1] {
            let mut v = s.clone();
            if a < 0 {
                for m in &mut v.field {
                    *m = m.reversed();
                }
            }
            let initial = View::inspect(&v);
            for back in [false, true] {
                let mut copy = v.clone();
                let mut far = Exit::default();
                let mut l = copy.contact(
                    |_| Beam::new(H, back),
                    |i, e| {
                        if i == 0 {
                            far = e
                        }
                    },
                );
                l.add(copy.advance());
                let error = (initial.energy + l.input - l.spent() - copy.energy()).abs();
                println!(
                    "{t},{a},{},{},{},{},{},{},{},{},{},{},{error}",
                    if back { -1 } else { 1 },
                    initial.open,
                    l.transmitted,
                    l.returned,
                    far.reflected.energy(),
                    far.through.energy(),
                    v.field[0].speed(),
                    v.field.iter().map(|m| m.speed()).sum::<f64>() / p.length() as f64,
                    copy.energy(),
                    l.heat
                );
            }
        }
        s.tick(|i| p.light(t, i));
    }
}

/// Repeat Vane's long rest. Different devices, drives and readouts.
/// In the sheet a unit flash at every site reads the whole field once.
pub fn bridge() {
    println!("first,second,vane_writing,vane_read,vane_heat,sheet_writing,sheet_energy,sheet_peak,sheet_read,sheet_reflection,sheet_max,sheet_error");
    for i in [1, 2] {
        for j in [1, 2] {
            let mut vane = aether_vane::Vane::new(-1.);
            let mut s = Plan::plain(true, true).sheet();
            let mut writing = 0.;
            let mut arm = 0.;
            let mut heat = 0.;
            let mut account = Account::default();
            for side in [i, j] {
                writing = 0.;
                arm = 0.;
                let p = Plan {
                    left: if side == 1 { 1 } else { -1 },
                    ..Plan::plain(true, true)
                };
                for t in 0..1033 {
                    let mut ports = aether_vane::QUIET;
                    if t == 0 {
                        ports[side] = H * 8.;
                    }
                    if t == 8 {
                        ports[3 - side] = H * 8.;
                    }
                    let y = vane.contact(ports);
                    writing += y.light[0].energy();
                    heat += y.heat;
                    let f = account.step(&mut s, |k| p.light(t, k));
                    arm += f.transmitted;
                }
            }
            let mut read = 0.;
            for k in 0..512 {
                let y = vane.contact(if k == 0 {
                    [H, DARK, DARK]
                } else {
                    aether_vane::QUIET
                });
                read += y.light[0].energy();
                heat += y.heat;
            }
            let view = View::inspect(&s);
            let mut max = 0f64;
            for m in &s.field {
                max = max.max(m.right.abs()).max(m.left.abs());
            }
            let l = account.step(&mut s, |_| Beam::new(H, false));
            println!(
                "{},{},{writing},{read},{heat},{arm},{},{},{},{},{max},{}",
                if i == 1 { 1 } else { -1 },
                if j == 1 { 1 } else { -1 },
                view.energy,
                view.peak,
                l.transmitted,
                l.returned,
                account.peak
            );
        }
    }
}
