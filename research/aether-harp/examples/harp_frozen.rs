#![forbid(unsafe_code)]
//! A one-way control. The two measured Coil impulses drive resting oscillators.
//! No Harp state or light enters this calculation. See docs/harp/FROZEN.md.
use std::{env, f64::consts::TAU, fs, path::Path};

const N: usize = 64;
const H: f64 = 1. / N as f64;
const SITES: usize = 2 * N;
const START: usize = 784;
const WIDTH: usize = 15;
const GAP: usize = 512; // first onset to second onset
const GRID: usize = 131_072;
const LAST: usize = 4096;
const LOCAL_MASS: f64 = H; // reduced mass density 1
const POOLED_MASS: f64 = SITES as f64 * LOCAL_MASS;

type Frame = [f64; SITES + 1]; // last entry is an independent spatial sum

fn read(path: &Path) -> Vec<Frame> {
    let data = fs::read_to_string(path).expect("cannot read Coil impulse table");
    let mut lines = data.lines();
    assert_eq!(lines.next(), Some("case,tick,site,impulse,work"));
    let mut input = vec![[0.; SITES + 1]; GAP + WIDTH];
    let mut count = 0;
    for line in lines {
        let mut cols = line.split(',');
        assert_eq!(cols.next(), Some("pair"));
        let tick: usize = cols.next().unwrap().parse().unwrap();
        let site: usize = cols.next().unwrap().parse().unwrap();
        let j: f64 = cols.next().unwrap().parse().unwrap();
        assert!(cols.next().is_some() && cols.next().is_none()); // ignore work
        let t = tick.checked_sub(START).expect("early row");
        assert!(t < WIDTH || (GAP..GAP + WIDTH).contains(&t));
        assert!(site < SITES && j.is_finite() && j > 0.);
        assert_eq!(input[t][site], 0., "duplicate impulse");
        input[t][site] = j;
        count += 1;
    }
    assert_eq!(count, 226);
    for frame in &mut input {
        frame[SITES] = frame[..SITES].iter().sum();
    }
    for t in 0..WIDTH {
        assert!(input[t][SITES] > 0.);
        for i in 0..SITES {
            assert_eq!(input[t][i], input[GAP + t][SITES - 1 - i]);
        }
        // Strict witness used in the proof of a nonzero odd part.
        if (1..=4).contains(&t) {
            assert!(input[t][69] > input[t][58]);
        } else {
            assert_eq!(input[t][69], input[t][58]);
        }
    }
    input
}

// Time domain. J is a cell impulse, so use the actual reduced mass of
// this oscillator. Solve for midpoint displacement and apply the kick.
fn direct(input: &[Frame], site: usize, mass: f64, omega: f64) -> (f64, f64) {
    let k = mass * omega * omega;
    let mut first = 0.;
    let (mut p, mut q) = (0., 0.);
    let mut work = 0.;
    for (t, row) in input.iter().enumerate() {
        let j = row[site];
        let mid_q = (q + 0.5 * H * (p + 0.5 * j) / mass) / (1. + 0.25 * H * H * k / mass);
        let dp = j - H * k * mid_q;
        let mid_v = (p + 0.5 * dp) / mass;
        q += H * mid_v;
        p += dp;
        work += j * mid_v;
        if t + 1 == WIDTH {
            first = 0.5 * (p * p / mass + k * q * q);
        }
    }
    let last = 0.5 * (p * p / mass + k * q * q);
    assert!((last - work).abs() <= 1e-11 * (first + last));
    (first, last)
}

fn norm(a: [f64; 2]) -> f64 {
    a[0] * a[0] + a[1] * a[1]
}

fn measure(input: &[Frame], m: usize) -> [f64; 16] {
    assert!(m <= LAST);
    let theta = TAU * m as f64 / GRID as f64;
    let omega = 2. * (0.5 * theta).tan() / H;
    // Frequency domain. Transform only the first pulse. The endpoint
    // response per impulse at age l is cos(theta/2) exp(i(l+1/2)theta).
    let factor = (0.5 * theta).cos();
    let mut a = [[0.; 2]; SITES];
    for (t, frame) in input[..WIDTH].iter().enumerate() {
        let (sin, cos) = (((WIDTH - t) as f64 - 0.5) * theta).sin_cos();
        for (z, j) in a.iter_mut().zip(frame) {
            let amp = j * factor;
            z[0] += amp * cos;
            z[1] += amp * sin;
        }
    }
    let mut pooled = [0.; 2];
    let (mut first, mut even, mut odd) = (0., 0., 0.);
    let (mut first_time, mut last_time) = (0., 0.);
    for (i, &z) in a.iter().enumerate() {
        let y = a[SITES - 1 - i];
        pooled[0] += z[0];
        pooled[1] += z[1];
        first += norm(z) / (2. * LOCAL_MASS);
        even += norm([z[0] + y[0], z[1] + y[1]]) / (8. * LOCAL_MASS);
        odd += norm([z[0] - y[0], z[1] - y[1]]) / (8. * LOCAL_MASS);
        if input[..WIDTH]
            .iter()
            .any(|row| row[i] > 0. || row[SITES - 1 - i] > 0.)
        {
            let (e1, e2) = direct(input, i, LOCAL_MASS, omega);
            first_time += e1;
            last_time += e2;
        }
    }
    let pooled_first = norm(pooled) / (2. * POOLED_MASS);
    assert!(pooled_first > 0. && even > 0. && odd > 0.);
    assert!((even + odd - first).abs() < 1e-13 * first);
    // At whole and half turns the zero follows from integer arithmetic.
    // Never round small direct responses down to zero.
    let (gain_even, gain_odd) = gains(m, GRID / GAP);
    let last = gain_even * even + gain_odd * odd;
    let (p1, p2) = direct(input, SITES, POOLED_MASS, omega);
    let local_ratio = last / first;
    let error = (last_time / first_time - local_ratio)
        .abs()
        .max((p2 / p1 - gain_even).abs());
    assert!((first_time / first - 1.).abs() < 1e-12);
    assert!((p1 / pooled_first - 1.).abs() < 1e-12);
    assert!(error < 1e-11);
    [
        theta,
        omega,
        GAP as f64 * theta,
        first,
        last,
        local_ratio,
        pooled_first,
        pooled_first * gain_even,
        gain_even,
        even,
        odd,
        even * gain_even,
        odd * gain_odd,
        last_time / first_time,
        p2 / p1,
        error,
    ]
}

fn gains(i: usize, period: usize) -> (f64, f64) {
    match i % period {
        0 => (4., 0.),
        r if r == period / 2 => (0., 4.),
        r => {
            let (s, c) = (0.5 * TAU * r as f64 / period as f64).sin_cos();
            (4. * c * c, 4. * s * s)
        }
    }
}

// Dense control. Form two real autocorrelations before choosing a
// frequency. The common mass, midpoint and projection factors cancel.
type Polynomial = [[f64; 2]; WIDTH];
const BAND: usize = 65_536;

fn coefficients(input: &[Frame]) -> Polynomial {
    let mut coeff = [[0.; 2]; WIDTH];
    for (d, pair) in coeff.iter_mut().enumerate() {
        for t in 0..WIDTH - d {
            let (a, b) = (&input[t], &input[t + d]);
            for i in 0..SITES / 2 {
                let k = SITES - 1 - i;
                pair[0] += (a[i] + a[k]) * (b[i] + b[k]);
                pair[1] += (a[i] - a[k]) * (b[i] - b[k]);
            }
        }
    }
    coeff
}

fn ratio(coeff: &Polynomial, j: usize) -> f64 {
    let theta = TAU * j as f64 / (GAP * BAND) as f64;
    let x = theta.cos();
    let (mut prev, mut curr) = (1., x);
    let [mut even, mut odd] = coeff[0];
    for [a, b] in &coeff[1..] {
        even += 2. * a * curr;
        odd += 2. * b * curr;
        (prev, curr) = (curr, 2. * x * curr - prev);
    }
    assert!(even > 0. && odd > 0.);
    let (a, b) = gains(j, BAND);
    (a * even + b * odd) / (even + odd)
}

fn dense(input: &[Frame]) {
    let coeff = coefficients(input);
    println!("band,index,minimum,half,pooled");
    for i in 0..16 {
        let start = i * BAND;
        let (mut index, mut minimum) = (start, f64::INFINITY);
        for j in start..start + BAND {
            let value = ratio(&coeff, j);
            if value < minimum {
                (index, minimum) = (j, value);
            }
        }
        let middle = start + BAND / 2;
        let half = ratio(&coeff, middle);
        let pooled = gains(middle, BAND).0;
        println!("{i},{index},{minimum:.16e},{half:.16e},{pooled:.16e}");
    }
}

fn main() {
    let (mut fine, mut file) = (false, None);
    for arg in env::args_os().skip(1) {
        if arg == "--dense" {
            assert!(!fine, "duplicate --dense");
            fine = true;
        } else {
            assert!(
                file.replace(arg).is_none(),
                "usage: harp_frozen [--dense] [pixels.csv]"
            );
        }
    }
    let file = file.unwrap_or_else(|| "docs/coil/pixels.csv".into());
    let input = read(Path::new(&file));
    if fine {
        return dense(&input);
    }
    println!("m,theta,omega,phase,local_first,local_second,local_ratio,pooled_first,pooled_second,pooled_ratio,even_first,odd_first,even_second,odd_second,local_direct,pooled_direct,direct_error");
    for m in 0..=LAST {
        print!("{m}");
        for value in measure(&input, m) {
            print!(",{value:.16e}");
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampled_turns() {
        let base = option_env!("CARGO_MANIFEST_DIR")
            .map_or_else(|| Path::new(".").to_owned(), |p| Path::new(p).join("../.."));
        let input = read(&base.join("docs/coil/pixels.csv"));
        let coeff = coefficients(&input);
        for m in [0, 64, 127, 128, 129, 256, 3968, LAST] {
            let row = measure(&input, m);
            println!("{m},{row:?}");
            assert!((ratio(&coeff, 256 * m) - row[5]).abs() < 1e-12);
            match m % 256 {
                0 => {
                    assert_eq!(row[8], 4.);
                    assert_eq!(row[12], 0.);
                }
                64 => assert!((row[5] - 2.).abs() < 1e-12),
                128 => {
                    assert_eq!(row[7], 0.);
                    assert_eq!(row[11], 0.);
                    assert!(row[4] > 0. && row[5] < 1.);
                }
                _ => assert!(row[7] > 0.),
            }
        }
    }
}
