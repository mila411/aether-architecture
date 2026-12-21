use super::*;

fn share(b: &Vane) -> f64 {
    let [_, a, c] = b.weights();
    a * a / (a * a + c * c)
}

fn run(g: f64, amp: f64, mode: &str, trace: bool) {
    let mut b = Vane::new(g);
    let mut rev = b;
    let mut book = Book::default();
    let mut twin = book;
    let mut first = 0;
    let mut offset = 0.;
    let mut last = [0.; 2];
    let mut mismatch = 0;
    for n in 0..=4096 {
        let x = match (n, mode) {
            (0, "single") => [DARK, H * amp, DARK],
            (0, "together") => [H, H * amp, DARK],
            (0, "opposed") => [H, -H * amp, DARK],
            (0, "other_mode") => [H, V * amp, DARK],
            (0, "stagger") => [DARK, H * amp, DARK],
            (1, "stagger") => [DARK, DARK, H * amp],
            (0, "balanced") => [DARK, H * amp, H * amp],
            _ => [H, DARK, DARK],
        };
        let y = book.step(&mut b, x);
        let z = twin.step(&mut rev, mirror(x));
        mismatch += usize::from(y != mirror(z) || b.mouths != mirror(rev.mouths));
        let split = share(&b);
        if n == 4 {
            offset = gap(&b);
        }
        if first == 0 && n > 0 && (split - 0.5).abs() >= 0.4 {
            first = n;
        }
        if n > 4032 {
            last[0] += y[1].energy();
            last[1] += y[2].energy();
        }
        if trace && (n <= 8 || n % 8 == 0) {
            let [a, r, s] = b.mouths;
            println!(
                "{g},{amp},{mode},{n},{},{},{},{},{},{split},{},{},{},{},{}",
                a.q,
                r.q,
                s.q,
                r.p,
                s.p,
                y[0].energy(),
                y[1].energy(),
                y[2].energy(),
                b.energy(),
                book.peak
            );
        }
    }
    let pre = gap(&b);
    let end = share(&b);
    if trace {
        return;
    }
    for _ in 0..1024 {
        let y = book.step(&mut b, QUIET);
        let z = twin.step(&mut rev, QUIET);
        mismatch += usize::from(y != mirror(z) || b.mouths != mirror(rev.mouths));
    }
    let rest = gap(&b);
    let residue = b.energy();
    let next = book.step(&mut b, [H, DARK, DARK]);
    let opt = next[1].energy() / (next[1].energy() + next[2].energy());
    println!("{g},{amp},{mode},{offset},{first},{pre},{end},{},{},{rest},{residue},{opt},{mismatch},{},{},{},{},{}",last[0],last[1],book.dose,book.out,book.heat,b.energy(),book.peak);
}

pub fn choices() {
    println!("gain,amplitude,seed,gap4,first90,gap4096,share4096,out_b64,out_c64,rest_gap,residue,next_b,mirror_errors,dose,escaped,heat,stored,error");
    for g in [1., 0., -1., 0.125, 0.25, 0.5, 2.] {
        for amp in [0., 1e-10, 1e-8, 1e-6, 1e-4, 0.01, 0.25, 1.] {
            for mode in [
                "single",
                "together",
                "opposed",
                "other_mode",
                "stagger",
                "balanced",
            ] {
                run(g, amp, mode, false);
            }
        }
    }
}

pub fn lean() {
    println!("gain,amplitude,seed,contact,qa,qb,qc,pb,pc,share_b,out_a,out_b,out_c,stored,error");
    for g in [1., 0., -1.] {
        for mode in ["single", "together", "balanced"] {
            run(g, 0.0001, mode, true);
        }
    }
}
