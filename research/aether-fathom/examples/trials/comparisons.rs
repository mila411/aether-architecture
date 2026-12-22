use super::*;
use aether_fathom::{lamp::*, ruler::*};

// Same empty centre and two opposed launches as the old meeting test.
// No time conversion between the two constitutive laws is assumed.
fn old(d: usize, face: i32) -> (i64, u64) {
    use aether_spindrift::{Beam, Law as Legacy, Sheet, DOSE, H};
    let mid = 4 * d;
    let mut s = Sheet::new(
        8 * d,
        Legacy {
            hops: 8,
            ..Legacy::default()
        },
        0,
    );
    for i in [mid - d, mid + d] {
        s.sites[i].loose = DOSE
    }
    let mut first = -1;
    let mut parts = 0;
    for t in 0..=d {
        s.step(
            |i| {
                let firing = t == 0 && (i == mid - d || (face != 0 && i == mid + d));
                (
                    if firing {
                        Beam::new(H * 4., i == mid + d && face < 0)
                    } else {
                        Beam::default()
                    },
                    true,
                )
            },
            |_, _| {},
            |i, m| {
                if i == mid && m.amount > 0 && first < 0 {
                    first = (t + 1) as i64;
                    parts = m.amount
                }
            },
        );
    }
    (first, parts)
}
/// Make two exactly reflected preparations without relying on cancellation
/// between unequal sums of floating point taper gains.
fn opposed(a: &mut Line, d: f64, work: f64, face: i32) {
    inject(a, -d, work, 1.);
    if face != 0 {
        // Evaluate the same lamp in mirrored coordinates. Do not copy
        // the motion on either side of the line into the other.
        a.sites.reverse();
        inject(a, -d, work, f64::from(face));
        a.sites.reverse();
    }
}
pub fn legacy() {
    println!(
        "distance,face,old_landing,old_parts,drive,peak,first,count,second,sign,first_speed,drift"
    );
    let law = Law::new(0.1);
    for d in (8..=20).step_by(2) {
        for face in [1, -1, 0] {
            let (first, parts) = old(d, face);
            let mut a = Line::new(law, 1240);
            let mid = a.origin();
            let mut hits = vec![];
            let mut peak = 0_f64;
            let mut prior = Sample::default();
            let e = if face == 0 { 14. } else { 28. };
            for t in 0..=ticks(law, 96.) {
                if t == 0 {
                    opposed(&mut a, d as f64, 7., face)
                }
                if t == ticks(law, 1.5) {
                    opposed(&mut a, d as f64 - 2., 7., face)
                }
                let s = Sample::at(&a, mid);
                if s.entered(prior) {
                    hits.push((t as f64 * law.dt, s.q.signum()))
                }
                peak = peak.max(s.q.abs());
                prior = s;
                if t < ticks(law, 96.) {
                    a.step();
                }
            }
            let (start, sign) = hits.first().copied().unwrap_or((-1., 0.));
            let speed = if start > 0. { d as f64 / start } else { 0. };
            let next = hits.get(1).map_or(-1., |x| x.0);
            println!(
                "{d},{face},{first},{parts},{e},{peak},{start},{},{next},{sign},{speed},{}",
                hits.len(),
                a.energy() - e
            );
        }
    }
}

// Double the lengths, wave speed and energy of both flashes. Observe
// corresponding *indices*, so no distance unit passes into the taps.
pub fn scale() {
    println!("lane,step,native_energy,scaled_energy,worst_q,worst_p,unequal,a_events,b_events");
    let law = Law::new(0.1);
    let doubled = Law {
        h: 0.2,
        speed: 2.,
        ..law
    };
    for lane in LANES {
        let mut a = Line::new(law, 1500);
        let mut b = Line::new(doubled, 1500);
        let (mut mq, mut mp) = (0_f64, 0_f64);
        let mut count = 0;
        let mut taps = [0; 2];
        let lamp = lane.lamp;
        let mut prev = [Sample::default(); 2];
        for t in 0..=ticks(law, 132.) {
            if t == 0 || t == ticks(law, lamp.delay) {
                let x = if t == 0 { 0. } else { lamp.offset };
                inject(&mut a, x, lamp.work, 1.);
                taper(&mut b, 2. * x, 2. * lamp.work, 1., 8.);
            }
            for (u, v) in a.sites.iter().zip(&b.sites) {
                mq = mq.max((u.q - v.q).abs());
                mp = mp.max((u.p - v.p).abs());
                count += usize::from(u != v);
            }
            for (k, x) in [160, 201].into_iter().enumerate() {
                let s = Sample::at(&a, a.origin() + x);
                taps[k] += usize::from(s.entered(prev[k]));
                prev[k] = s;
            }
            if t % 240 == 0 {
                println!(
                    "{},{t},{},{},{mq},{mp},{count},{},{}",
                    lane.id,
                    a.energy(),
                    b.energy(),
                    taps[0],
                    taps[1]
                );
            }
            a.step();
            b.step();
        }
    }
}

pub fn aliases() {
    // Necessary condition on the difference of any two compatible signed
    // separations. The orientation of a pair is never supplied.
    println!("lanes,tolerance,component,low,high");
    for tol in [0.1, 0.2, 0.3] {
        let mut v = vec![(0., 128.)];
        for (i, lane) in LANES.iter().enumerate() {
            let mut out = vec![];
            for (lo, hi) in v {
                for k in 0..=80 {
                    let x = 2. * f64::from(k) * lane.pitch;
                    let left = f64::max(lo, x - 2. * tol);
                    let right = f64::min(hi, x + 2. * tol);
                    if left <= right {
                        out.push((left, right))
                    }
                }
            }
            for (j, (x, y)) in out.iter().enumerate() {
                println!("{},{tol},{j},{x},{y}", i + 1)
            }
            v = out;
        }
    }
}
