#![forbid(unsafe_code)]
//! Standalone audit. No crate imports, external packages or network.
//! The inventory detects accidental edits. Independent physical
//! checks below do not use the checksums as evidence for the laws.
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    env, fs,
    path::Path,
};
#[rustfmt::skip]
const FILES: &[(&str, usize, &str, u64)] = &[
    ("boxes", 25, "region,per_unit,scale,at_four_low,at_four_high,first_low,first_high,second_low,second_high,locked_low,locked_high", 0xa3cf4c2c3e413a1e),
    ("bridge", 128, "word,weft_delay,weft_shift,weft_turns,linear,pair_top,at,tail_12,drop,max_error", 0x609bdd49b3541f28),
    ("crossing", 966, "length,k,overlap,time,a,b,reaction,first,second,through,other,travelling,held,remaining,second_power,total", 0xe7aadd627231090),
    ("direction", 1630, "arm,tap,time,one,two,net_one,net_two,kinetic,on_ring,in_arm,left_store,right_store,left_paid,right_paid,total", 0xa3db71bed427377a),
    ("duration", 388, "arm,budget,tap,odd,decay,age_4,age_12,age_40,age_120,asymptote,total", 0x9d866e59eafdfebd),
    ("extrema", 30, "numerator,port,index,age,kind,power", 0x8d1a11d94c5594b7),
    ("flux", 1272, "word,transport,reaction,time,local,peak,cost,energy2", 0xd2d378bb10859099),
    ("fork", 483, "separation,time,one,two_early,two_late,arm_a,arm_b,bright,dark,pair_bright,pair_dark,peaks", 0xe5bdac6e456a5f5e),
    ("late", 481, "frame,time,right_one,right_two,left_one,left_two,vx,vy,one,two", 0xef551f71bac98277),
    ("lengths", 1215, "length,k,overlap,share,first,second,through,other,first_turn,second_turn", 0x520115b334be6776),
    ("marginal", 97, "numerator,re,im,added_input,added_alone,total_input,through,side,increment,closed_increment", 0x2cd391f7afa29ae6),
    ("meters", 18, "shape,instrument,parameter,age,left,right,reader,reply", 0x613efc1774fea4e),
    ("motors", 486, "z,length,overlap,first_at_front,second_at_front,first_48,second_48,lower_a,upper_a,lower_b,upper_b", 0x61fe4a2c79958aad),
    ("orbit", 289, "frame,time,right_one,right_two,left_one,left_two,vx,vy,mass,ring", 0x4dc59cc9872998a0),
    ("places", 65, "position,x,rms,centered_rms", 0x57fa9b0a342fe7be),
    ("refine", 15, "word,per_unit,top,at,tail_12,drop,max_error,local_1", 0x10fae68a64380f85),
    ("regions", 1681, "k,share,first,second,first_turn,second_turn", 0xf69142caac90f02c),
    ("resonance", 804, "numerator,time,input,through,side,closed,held,bought,alone,increment", 0x94e2eacf624beeea),
    ("ring", 385, "frame,time,r_one,l_one,r_two,l_two,body_one,body_two,kinetic,transfer", 0x3eed6e730dfbcc7f),
    ("rises", 8, "case,samples,zeros,prelit,rises,delivered,verdict", 0x33b3f6129b775360),
    ("shafts", 966, "route,z,length,time,speed,arrived,second_in,second_power,first,second,travelling,escaped,diverted,remaining,held,total", 0x899310f90575ba8d),
    ("standby", 45, "region,route,transport,first,second,physical,delivered,reply", 0xc318939447601e5d),
    ("steering", 194, "arm,step,length,one_4,two_4,one_infinite,two_infinite", 0xbe13068b7f2307be),
    ("steps", 30, "separation,beam,rack,per_unit,travel,tail_bound,first,second,incident,reflected,delivered,error", 0x5d5fddac0517ae02),
    ("taps", 576, "shape,c,kind,strength,tau,age,mean_gap,min_gap,max_gap,high,left,right,spent_min,spent_max", 0xbd4b701512b0b5e),
    ("tracks", 1932, "separation,beam,rack,time,amplitude,q,speed,incident,reflected,delivered", 0xa27ee149d9d401f7),
    ("travel", 488, "separation,beam,rack,per_unit,travel,tail_bound,first,second,incident,reflected,delivered,error", 0xe9b1c2ae9a398bce),
];
fn inventory() {
    let root = Path::new("docs/swell");
    let mut args = env::args_os().skip(1);
    let fresh = args.next();
    assert!(args.next().is_none(), "optional replay directory");
    let wanted: Set<_> = FILES.iter().map(|r| format!("{}.csv", r.0)).collect();
    let mut rows = 0;
    for dir in std::iter::once(root).chain(fresh.as_ref().map(Path::new)) {
        let found: Set<_> = fs::read_dir(dir)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .filter(|p| p.ends_with(".csv"))
            .collect();
        assert_eq!(found, wanted, "CSV inventory");
    }
    for &(name, count, head, hash) in FILES {
        let path = format!("{name}.csv");
        let bytes = fs::read(root.join(&path)).unwrap();
        let fingerprint = bytes.iter().fold(0xcbf29ce484222325u64, |a, &b| {
            (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(fingerprint, hash, "{name}");
        if let Some(dir) = &fresh {
            assert!(
                fs::read(Path::new(dir).join(&path)).unwrap() == bytes,
                "fresh {name} differs"
            );
        }
        let data = std::str::from_utf8(&bytes).unwrap();
        assert!(data.ends_with('\n'));
        let mut lines = data.lines();
        assert_eq!(lines.next(), Some(head));
        assert_eq!(lines.clone().count(), count);
        for l in lines {
            assert_eq!(l.split(',').count(), head.split(',').count());
            assert!(l.split(',').all(|f| !f.is_empty() && f.trim() == f))
        }
        rows += count;
    }
    assert_eq!(rows, 14697);
    println!(
        "{} tables, {rows} rows. {}",
        FILES.len(),
        if fresh.is_some() {
            "Fresh measurements match byte for byte."
        } else {
            "Inventory only, no fresh comparison requested."
        }
    );
}

type Row = Vec<String>;
fn rows(key: &str) -> Vec<Row> {
    fs::read_to_string(format!("docs/swell/{key}.csv"))
        .unwrap()
        .lines()
        .skip(1)
        .map(|s| s.split(',').map(String::from).collect())
        .collect()
}
fn number(a: &str) -> usize {
    a.parse().unwrap()
}
fn real(a: &str) -> f64 {
    a.parse().unwrap()
}
use std::f64::consts::{PI, TAU};
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} != {b} at {tol}")
}
fn f(r: &Row, i: usize) -> f64 {
    let x = real(&r[i]);
    assert!(x.is_finite());
    x
}
fn peaks(y: &[f64], wrap: bool) -> usize {
    let n = y.len() - usize::from(wrap);
    if wrap {
        close(y[0], *y.last().unwrap(), 1e-8)
    }
    (0..n)
        .filter(|&i| {
            (wrap || i > 0 && i + 1 < n) && y[i] > y[(i + n - 1) % n] && y[i] > y[(i + 1) % n]
        })
        .count()
}

fn melt() {
    let mut all = Map::new();
    let old = fs::read_to_string("docs/weft/sevens.csv").unwrap();
    for row in old.lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        all.insert(fields[0], [fields[4], fields[5], fields[7]]);
    }
    let (mut lit, mut drift) = (0, 0);
    for r in rows("bridge") {
        assert_eq!(all.remove(r[0].as_str()).unwrap(), [&r[1], &r[2], &r[3]]);
        drift += usize::from(r[2] != "0");
        let word: Vec<_> = r[0]
            .bytes()
            .map(|b| if b == b'a' { 1 } else { -1 })
            .collect();
        // Initial optical derivative of the quadratic law.
        let can_start = (0..7).any(|i| word[(i + 6) % 7] + word[(i + 1) % 7] != 2 * word[i]);
        assert_eq!(f(&r, 5) > 0.1, can_start);
        lit += usize::from(can_start);
        assert!(f(&r, 7) < 0.002 && f(&r, 8) > 0. && f(&r, 9) < 1e-10 && f(&r, 4) < 1e-10);
    }
    assert!(all.is_empty());
    assert_eq!((lit, drift), (126, 28));
    for block in rows("flux").chunks_exact(106) {
        for step in block.windows(2) {
            assert!(f(&step[0], 6) + 1e-10 >= f(&step[1], 6));
            close(f(&step[1], 7), step[1][0].len() as f64 * 6., 1e-9);
            if step[0][1] == "Linear" {
                assert!(f(&step[1], 5) < 1e-9)
            }
        }
    }
    for set in rows("refine").chunks_exact(5) {
        close(f(&set[3], 7), f(&set[4], 7), 2e-9)
    }
}

fn blind() {
    let ring = rows("ring");
    for (i, r) in ring.iter().enumerate() {
        close(f(r, 6), f(r, 7), 1e-13);
        let t = f(r, 1);
        let v = f(r, 6);
        close(f(r, 8), v * v, 3e-10);
        close(f(r, 9), 2. * v * (f(r, 2) + f(r, 3) - v), 3e-10);
        if i <= 128 {
            close(v, 8. + t.cos() + t.sin() + (-t).exp(), 1e-10);
        } else {
            let earlier = &ring[i - 128];
            for j in [2, 4] {
                close(f(r, j), f(earlier, 6) - f(earlier, j + 1), 1e-9);
                close(f(r, j + 1), f(earlier, 6) - f(earlier, j), 1e-9);
            }
        }
    }
    for j in 2..=5 {
        let v: Vec<_> = ring[..=128].iter().map(|r| f(r, j)).collect();
        assert_eq!(peaks(&v, true), if j < 4 { 1 } else { 2 });
        close(
            v[..128].iter().map(|x| x * x).sum::<f64>() / 128.,
            16.5 + 9. / 128.,
            1e-9,
        );
    }
    for r in rows("places") {
        close(f(&r, 2), 0.75 * (2. * f(&r, 1)).sin().abs(), 1e-10);
        assert!(f(&r, 3) < 1e-10)
    }
    for r in rows("taps") {
        let (c, s, tau, t) = (f(&r, 1), f(&r, 3), f(&r, 4), f(&r, 5));
        if r[2] != "Calibrated" {
            let expected = if r[2] == "Quartic" && r[0] == "Double" {
                2. * c * s / 3.
            } else {
                0.
            };
            close(f(&r, 6), expected, 1e-9);
        }
        if r[2] == "Quartic" && c.abs() == 0.375 && s == 1. && tau == 256. && t == 512. {
            assert_eq!(number(&r[9]), if r[0] == "Double" { 128 } else { 0 });
        }
        if r[2] == "Calibrated" && c.abs() == 0.375 && s > 0. {
            assert_eq!(number(&r[if r[0] == "Double" { 10 } else { 11 }]), 128);
        }
        assert!(f(&r, 12) >= -1e-9 && f(&r, 12) <= f(&r, 13));
    }
    for (key, offset) in [("orbit", 0), ("late", 120)] {
        let data = rows(key);
        for i in 2..=5 {
            let v: Vec<_> = data.iter().map(|r| f(r, i)).collect();
            assert_eq!(
                peaks(&v, offset == 0),
                if offset != 0 { 10 } else { 1 + (i - 2) % 2 }
            );
            assert!(v.iter().all(|&x| x > 0.9999));
        }
        for r in data {
            close(f(&r, 2) + f(&r, 4), f(&r, 3) + f(&r, 5), 1e-9);
            let t = f(&r, 1);
            if offset == 0 {
                let x = t / 3.;
                let s = (257_f64 / 256.).sqrt();
                for (j, k) in [(2, 6.), (3, 3.)] {
                    let p = 5.
                        + (1. - (10. * x).cos()) / 128.
                        + 2. * ((1. + s) * ((5. - k) * x).cos() + (1. - s) * ((5. + k) * x).cos());
                    close(f(&r, j), p, 1e-9);
                }
            }
        }
    }
}

// Independent response for the two equal drives. From the first
// overlap onward the signed input is a single decaying exponential.
fn check_turn(tap: f64, empty: bool, t: f64, matched: bool) -> (f64, f64, f64) {
    if tap == 0. {
        return (0., 0., 0.);
    }
    let d = PI / 3.;
    let g = -(1. - tap).ln() / (2. * TAU);
    let origin = if empty { d } else { 0. };
    let u = (t - origin).max(0.);
    let gain = if matched {
        if empty {
            PI * (-g * d).exp() / 2.
        } else {
            PI / (2. * (g * d).cosh())
        }
    } else {
        tap / (2. * g) * (g * (d - 2. * origin)).exp()
    };
    let rate = 2. * g;
    let net_input = gain * (1. - (-u * rate).exp());
    let held = gain * rate * ((-rate * u).exp() - (-u / 4.).exp()) / (0.25 - rate);
    (held / 4., net_input - held, gain)
}

fn reading() {
    for r in rows("direction") {
        let t = f(&r, 2);
        let (gap, q, _) = check_turn(f(&r, 1), r[0] == "Empty", t, false);
        close(f(&r, 3), -gap, 1e-10);
        close(f(&r, 4), gap, 1e-10);
        close(f(&r, 5), -q, 1e-10);
        close(f(&r, 6), q, 1e-10);
        close(f(&r, 4), (f(&r, 10) - f(&r, 11)) / 4., 1e-9);
        close(f(&r, 6), f(&r, 12) - f(&r, 13), 1e-9);
        close((7..14).map(|j| f(&r, j)).sum(), f(&r, 14), 1e-9);
    }
    for group in rows("direction").chunks_exact(163) {
        for x in group {
            close(f(&group[0], 14), f(x, 14), 1e-9)
        }
    }
    let mut best = [[(-1_f64, 0.); 4]; 2];
    for r in rows("duration") {
        let matched = r[1] == "energy";
        let t = f(&r, 2);
        let empty = r[0] == "Empty";
        if matched {
            close(f(&r, 3), PI, 1e-10);
            close(f(&r, 10), 57.670290807777, 1e-10)
        }
        for (i, end) in [4., 12., 40., 120.].into_iter().enumerate() {
            let (_, q, limit) = check_turn(t, empty, end, matched);
            close(f(&r, i + 5), q, 1e-9);
            close(f(&r, 9), limit, 1e-10);
            let z = &mut best[usize::from(matched)][i];
            if empty && q > z.0 {
                *z = (q, t)
            }
        }
    }
    assert_eq!(
        best.map(|p| p.map(|v| v.1)),
        [[0.81, 0.63, 0.35, 0.17], [0.96, 0.90, 0.54, 0.26]]
    );
    for r in rows("steering") {
        let l = f(&r, 2);
        let g = 2_f64.ln() / TAU;
        let gain = 0.75 / g * (g * l * if r[0] == "Empty" { -1. } else { 1. }).exp();
        close(f(&r, 5), gain * (2. * l).cos(), 1e-10);
        close(f(&r, 6), gain * l.cos(), 1e-10);
        if r[1] == "32" {
            close(f(&r, 5), f(&r, 6), 1e-10)
        }
    }
}

fn optical() {
    for r in rows("fork") {
        let t = f(&r, 1);
        let d = f(&r, 0);
        let a = 0.54 / (t - 4.).cosh().powi(2);
        let b = 0.54 / (t - 4. - d).cosh().powi(2);
        close(f(&r, 7), a + b, 1e-9);
        close(f(&r, 8), a - b, 1e-9);
        assert_eq!(&r[7..9], &r[9..11]);
        assert_eq!(
            number(&r[11]),
            if d > 2. * (1. / 3_f64.sqrt()).atanh() {
                2
            } else {
                1
            }
        )
    }
    for r in rows("marginal") {
        let c = f(&r, 0) / 12.;
        let input = 61. / 182. + 86. * c / 2520. + c * c / 15.;
        let output = 19. / 130. + (2. * c * c - c * 31. / 6.) / 630.;
        close(f(&r, 5), input, 2e-11);
        close(f(&r, 6), output, 2e-11);
        close(f(&r, 7), input - output, 2e-11);
        close(f(&r, 8), output - 19. / 130., 2e-11);
        if c == 31. / 12. {
            assert!(f(&r, 4) > 0.021 && f(&r, 8).abs() < 1e-11)
        }
    }
    for r in rows("resonance") {
        let (c, t) = (f(&r, 0) / 12., f(&r, 1));
        let x = (-t).exp();
        let a = x.powi(6) * (12. - 11. * x);
        let b = c * x * (1. - x).powi(2);
        let u = x.powi(4) * (-28. + 108. * x * x - 77. * x.powi(3)) / 3.;
        let w = b * (4. * x - 1.) / 3.;
        close(f(&r, 2), (a + b).powi(2) + b * b, 1e-10);
        close(f(&r, 3), (u + w).powi(2) + w * w, 1e-10);
        close(f(&r, 4), 4. * f(&r, 6), 1e-10);
        close(f(&r, 7) - f(&r, 8), f(&r, 9), 1e-10);
    }
    // Independently count sign changes in the derivative by sampling
    // analytic dP/dx. Integer certification is in the solver.
    for n in [12, 24, 31, 36] {
        let c = f64::from(n) / 12.;
        for port in ["Input", "Through"] {
            let mut roots = Vec::new();
            let mut last = 0.;
            for j in 1..=10000 {
                let x = f64::from(j) * 1e-4;
                let b = c * x * (1. - x).powi(2);
                let db = c * (1. - x) * (1. - 3. * x);
                let (a, da, q, dq) = if port == "Input" {
                    (
                        x.powi(6) * (12. - 11. * x),
                        x.powi(5) * (72. - 77. * x),
                        b,
                        db,
                    )
                } else {
                    (
                        x.powi(4) * (-28. + 108. * x * x - 77. * x.powi(3)) / 3.,
                        x.powi(3) * (-112. + 648. * x * x - 539. * x.powi(3)) / 3.,
                        b * (4. * x - 1.) / 3.,
                        (db * (4. * x - 1.) + 4. * b) / 3.,
                    )
                };
                let v = (a + q) * (da + dq) + q * dq;
                if v * last < 0. {
                    roots.push((x, v < 0.))
                }
                last = v;
            }
            for r in rows("extrema")
                .into_iter()
                .filter(|r| r[0] == n.to_string() && r[1] == port)
            {
                let (x, top) = roots.pop().unwrap();
                close(x, (-f(&r, 3)).exp(), 0.000101);
                assert_eq!(r[4] == "top", top);
                assert!(f(&r, 5) > 0.);
            }
            assert!(roots.is_empty());
        }
    }
}

fn lifetime(d: f64, k: f64, p: f64, s: f64) -> (f64, f64) {
    let b = d + 0.5;
    let h = 1.4_f64;
    let overlap =
        0.4 * (-0.4 * b).exp() * (24. / h.powi(5) + 12. * b / h.powi(4) + 2. * b * b / h.powi(3));
    let incoming = 2797. / 640. * (-0.4_f64).exp();
    (
        6. * k * (1. - k),
        s * incoming + 3. * (1. - s) * k * k - 2. * p * k * (s * (1. - s)).sqrt() * overlap,
    )
}
fn transfer() {
    for r in rows("lengths") {
        let (a, b) = lifetime(f(&r, 0), f(&r, 1), f(&r, 2), f(&r, 3));
        close(a, f(&r, 4), 1e-10);
        close(b, f(&r, 5), 1e-10);
        close(a + b + f(&r, 6) + f(&r, 7), 6.929508076190129, 1e-10);
        assert_eq!(r[8] == "short", a < 1.);
        assert_eq!(r[9] == "short", b < 1.);
    }
    for u in [0.154531436004674, 4.401722540656942] {
        close(lifetime(u, 0.5, 0.8, 0.5).1, 1., 1e-12);
    }
    let mut totals = [0; 4];
    for r in rows("regions") {
        let (a, b) = lifetime(3., f(&r, 0), 0.8, f(&r, 1));
        close(f(&r, 2), a, 1e-10);
        close(f(&r, 3), b, 1e-10);
        totals[usize::from(b > 1.) + 2 * usize::from(a > 1.)] += 1;
    }
    assert_eq!(totals, [232, 506, 493, 450]);
    for r in rows("crossing") {
        let u = (f(&r, 3) - f(&r, 0)).max(0.);
        close(f(&r, 6), -2. * f(&r, 1) * u * u * (-u).exp(), 1e-9);
        close((7..14).map(|i| f(&r, i)).sum(), f(&r, 15), 1e-9);
        close(f(&r, 15), 6.929508076190129, 1e-9);
    }
}

fn runner() {
    // Explicit midpoint, separate from the solver RK4 path.
    for gap in [true, false] {
        let (mut q, mut v) = (0., 0.);
        let h = 1. / 5000.;
        let slope = |t: f64, q: f64, v: f64| {
            let f = 0.54 * ((t - 4.).cosh().powi(-2) + (t - 5.5).cosh().powi(-2));
            let load = if gap && q < 1. {
                0.
            } else {
                20. * (PI * q).sin().powi(2) * v.powi(3)
            };
            (2. * f - v - load) / 0.3
        };
        for j in 0..120000 {
            let t = h * f64::from(j);
            let vm = v + 0.5 * h * slope(t, q, v);
            v += h * slope(t + h / 2., q + h * v / 2., vm);
            q += h * vm;
        }
        let law = if gap { "Gap" } else { "Teeth" };
        let r = rows("travel")
            .into_iter()
            .find(|r| r[0] == "1.50" && r[1] == "Sum" && r[2] == law)
            .unwrap();
        close(q, f(&r, 4), 1e-6);
        assert_eq!(q > 2., gap);
    }
    for s in rows("steps").chunks_exact(6) {
        close(f(&s[5], 4), f(&s[4], 4), 2e-7);
        assert!(f(&s[5], 11) < 1e-7);
    }
    for set in rows("travel").chunks_exact(8) {
        close(f(&set[3], 8), f(&set[1], 8) + f(&set[2], 8), 1e-9);
        for r in set {
            close(f(r, 8), f(r, 9) + f(r, 10), 1e-7);
            assert!(f(r, 5) < 1e-10);
            assert_eq!(r[7] == "unseen", f(r, 4) < 2.);
        }
    }
    for set in rows("tracks").chunks_exact(161) {
        for r in set {
            close(f(r, 7) - f(r, 8) - f(r, 9), 0.15 * f(r, 6).powi(2), 1e-7);
        }
    }
}

// Direct integration at the recipient, with the roots of the torque
// balance taken in a different form from the solver. This is a check
// on the enclosures, not a second interval proof.
fn shaft(z: f64, d: f64, p: f64, s: f64) -> [f64; 4] {
    let speed = |t: f64| {
        if t < 0. {
            0.
        } else {
            ((1. + 8. * z * t.powi(4) * (-2. * t).exp()).sqrt() - 1.) / (2. * z)
        }
    };
    let mut q = [0.; 4];
    let end = 64 * 512;
    for j in 0..=end {
        let t = f64::from(j) / 512.;
        let h = (if j == 0 || j == end {
            1.
        } else if j % 2 == 0 {
            2.
        } else {
            4.
        }) / (3. * 512.);
        let a = speed(t);
        let r = (z * (1. - s)).sqrt() * speed(t - d);
        let b = s.sqrt() * (t + 0.5).powi(2) * (-0.4 * (t + 0.5)).exp() / 5.;
        if t < 4. {
            q[0] += h * a
        } else if t == 4. {
            q[0] += h * a * 0.5
        }
        q[1] += h * a;
        q[2] += h * ((b - p * r).powi(2) + (1. - p * p) * r * r);
        q[3] += h * b * b;
    }
    q
}

fn shafts() {
    for r in rows("shafts") {
        let z = f(&r, 1);
        let t = f(&r, 3);
        let v = f(&r, 4);
        if r[0] != "Locked" {
            close(v + z * v * v, 2. * t.powi(4) * (-2. * t).exp(), 1e-9)
        }
        let before = t <= f(&r, 2) || r[0] != "Coupled";
        if before {
            close(f(&r, 5), 0., 1e-12)
        }
        let incident = f(&r, 6) * 0.45_f64.sqrt();
        let rx = f(&r, 5) * 0.55_f64.sqrt();
        close(
            f(&r, 7),
            incident * incident + rx * rx + 1.8 * incident * rx,
            1e-9,
        );
        assert!(f(&r, 7) > 0.);
        close((8..15).map(|i| f(&r, i)).sum(), f(&r, 15), 1e-9);
        close(f(&r, 15), 6.929508076190129, 2e-9);
    }
    for r in rows("motors") {
        assert!(f(&r, 5) >= f(&r, 7) - 1e-8 && f(&r, 5) <= f(&r, 8) + 1e-8);
        assert!(f(&r, 6) >= f(&r, 9) - 1e-8 && f(&r, 6) <= f(&r, 10) + 1e-8);
        if r[1] == "4" && r[2] == "0.9" && f(&r, 0) > 0. {
            let y = shaft(f(&r, 0), 4., 0.9, 0.45);
            close(y[1], f(&r, 5), 1e-8);
            close(y[2], f(&r, 6), 1e-8);
        }
    }
    for sets in rows("boxes").chunks_exact(5) {
        let region = sets[0][0].as_str();
        let inside = |value: [f64; 4]| {
            for r in sets {
                assert_eq!(r[2], "100000000000000");
                for (i, x) in value.into_iter().enumerate() {
                    let l = f(r, 3 + 2 * i) / 1e14;
                    let h = f(r, 4 + 2 * i) / 1e14;
                    assert!(l - 1e-10 <= x && x <= h + 1e-10, "{region} {i} {l} {x} {h}");
                }
            }
        };
        if region == "Box" {
            for z in [0.98, 1.02] {
                for d in [4., 4.04] {
                    for p in [0.89, 0.91] {
                        for s in [0.448, 0.452] {
                            inside(shaft(z, d, p, s));
                        }
                    }
                }
            }
        } else {
            let (z, d) = match region {
                "Heavy" => (3., 4.),
                "Weak" => (0.1, 4.),
                "Long" => (1., 10.),
                "Nominal" => (1., 4.),
                _ => panic!(),
            };
            inside(shaft(z, d, 0.9, 0.45));
        }
        let r = &sets[3];
        let n = 100_000_000_000_000u128;
        let q = |j: usize| r[j].parse::<u128>().unwrap();
        assert!(q(9) > n && q(10) < 2 * n);
        if region == "Heavy" {
            assert!(q(6) < n)
        } else {
            assert!(q(5) > n && q(6) < 2 * n)
        }
        if matches!(region, "Box" | "Nominal") {
            assert!(q(3) > n)
        }
        if matches!(region, "Weak" | "Long") {
            assert!(q(7) > n && q(8) < 2 * n)
        } else {
            assert!(q(8) < n)
        }
    }
}

fn processes() {
    let rises = rows("rises");
    assert_eq!(rises[0][5], rises[1][5]);
    assert_eq!(rises[2][4], "none");
    assert_ne!(rises[4][4], rises[6][4]);
    assert_eq!(&rises[4][5..], &rises[6][5..]);
    for r in rows("meters") {
        let d = f(&r, 4) - f(&r, 5);
        let verdict = if r[6] == "Order" {
            if d > 0. {
                "left"
            } else if d < 0. {
                "right"
            } else {
                "even"
            }
        } else if d.abs() > 0.125 {
            "high"
        } else {
            "low"
        };
        assert_eq!(r[7], verdict);
    }
    for r in rows("standby") {
        let first = usize::from(r[1] != "locked" && r[0] != "heavy");
        let second = usize::from(r[1] != "coupled" || matches!(r[0].as_str(), "weak" | "long"));
        assert_eq!((number(&r[3]), number(&r[4])), (first, second));
        let n = first + second;
        let m = match r[2].as_str() {
            "faithful" => n,
            "drop_last" => n.saturating_sub(1),
            "repeat" => 2 * n,
            _ => panic!(),
        };
        let words = |s: &str, x: usize| {
            if x == 0 {
                "none".into()
            } else {
                vec![s; x].join(" ")
            }
        };
        assert_eq!(r[5], words("W", n));
        assert_eq!(r[6], words("W", m));
        assert_eq!(
            r[7],
            words("duplicate", m).replacen("duplicate", "original", 1)
        );
    }
}
fn main() {
    inventory();
    melt();
    blind();
    reading();
    optical();
    transfer();
    runner();
    shafts();
    processes();
    println!("Verified the Weft bridge, optical records, paid comparisons, travel, bounds and process outcomes.");
}
