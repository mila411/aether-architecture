use super::*;

/// Lab record for a simultaneous exchange of bodies and mouths.
pub fn reflected(a: &Triangle, b: &Triangle) -> bool {
    mirror(a.bodies).map(|body| mirror(body.mouths)) == b.bodies.map(|body| body.mouths)
}

pub fn triangles() {
    println!("gain,ab,ac,bc,amplitude,peak_gap,first90,rest_gap,other_gap,last_b,last_c,eye,residue,mirror_errors,eye_errors,matched_input_errors,dose,escaped,heat,error");
    for g in [1., 0., -1., 0.125, 0.5] {
        for lengths in [
            [1, 1, 1],
            [2, 2, 2],
            [3, 3, 3],
            [4, 4, 4],
            [8, 8, 8],
            [2, 2, 1],
            [2, 2, 7],
            [2, 3, 2],
            [3, 2, 2],
        ] {
            let [ab, ac, bc] = lengths;
            for amp in [0., 0.0001, 0.25, 1.] {
                let mut a = Triangle::new(g, lengths);
                let mut b = Triangle::new(g, [ac, ab, bc]);
                let mut book = Book::default();
                let (mut first, mut errors, mut eye, mut incident) = (0, 0, 0, 0);
                let mut peak = 0f64;
                let mut last = [0.; 2];
                for n in 0..=5121 {
                    let x = match n {
                        0 => [DARK, H * amp, DARK],
                        1 => [DARK, DARK, H * amp],
                        2..=4097 => [H, DARK, DARK],
                        _ => QUIET,
                    };
                    let i = a.links.arrivals(x);
                    let j = b.links.arrivals(mirror(x));
                    incident += usize::from(mirror(i).map(mirror) != j);
                    let y = book.frame(&mut a, x);
                    let z = b.contact(mirror(x));
                    errors += usize::from(mirror(y) != z.light || !reflected(&a, &b));
                    eye += usize::from(y[0] != z.light[0] || a.eye() != b.eye());
                    let diff = gap(&a.bodies[0]);
                    peak = peak.max(diff.abs());
                    if first == 0 && (2. * g * diff).abs() >= 9f64.ln() {
                        first = n;
                    }
                    if (4034..=4097).contains(&n) {
                        last[0] += y[1].energy();
                        last[1] += y[2].energy();
                    }
                }
                println!("{g},{ab},{ac},{bc},{amp},{peak},{first},{},{},{},{},{},{},{errors},{eye},{incident},{},{},{},{}",
                    gap(&a.bodies[0]),a.bodies[1].mouths[0].q-a.bodies[2].mouths[0].q,last[0],last[1],a.eye().q,a.energy(),book.dose,book.out,book.heat,book.peak);
            }
        }
    }
}
