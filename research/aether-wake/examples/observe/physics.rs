use aether_wake::{lab::*, *};

fn contrast() -> Line {
    stripe(1e-4)
}
fn controls() -> [(&'static str, Law); 7] {
    let l = Law::default();
    [
        ("live", l),
        ("linear", Law::linear()),
        (
            "fixed",
            Law {
                constant: 1.,
                ..Law::linear()
            },
        ),
        ("opposite", Law { twist: -1., ..l }),
        ("uncoupled", Law { link: 0., ..l }),
        ("reverse", Law { reverse: true, ..l }),
        ("leaky", Law { leak: 0.001, ..l }),
    ]
}

pub fn paths(field: bool) {
    if field {
        println!("case,t,i,x,y,bond_x,bond_y,escape_x,escape_y");
    } else {
        println!("case,t,motion,common,contrast,adjacent,peak,bonds,leak,exported,error");
    }
    let mut cases: Vec<_> = controls()
        .into_iter()
        .map(|(name, l)| (name, l, contrast()))
        .collect();
    let l = Law::default();
    cases.extend([
        ("uniform", l, stripe(0.)),
        ("spot", l, single()),
        ("halves", l, signs(63)),
        ("alternating", l, signs(1365)),
        ("gather", l, signs(483)),
        ("rise", l, signs(231)),
        ("minute", l, stripe(1e-10)),
    ]);
    for (name, law, mut w) in cases {
        if field
            && !matches!(
                name,
                "live" | "gather" | "rise" | "spot" | "linear" | "minute"
            )
        {
            continue;
        }
        let start = w.energy();
        let mut out = 0.;
        for t in 0..=512 {
            let f = if t == 0 {
                Emission {
                    bonds: [ZERO; N],
                    leak: [ZERO; N],
                }
            } else {
                w.step(law)
            };
            out += f.energy();
            let err = (w.energy() + out - start).abs();
            assert!(err < 1e-9);
            if t > 128 && t % 32 != 0 {
                continue;
            }
            if field {
                for i in 0..N {
                    let (Pair(x, y), Pair(ax, ay), Pair(bx, by)) = (w.0[i], f.bonds[i], f.leak[i]);
                    println!(
                        "{name},{t},{i},{x:.12e},{y:.12e},{ax:.12e},{ay:.12e},{bx:.12e},{by:.12e}"
                    );
                }
            } else {
                println!("{name},{t},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{out:.12e},{err:.4e}",w.energy(),w.common(),w.contrast(),w.adjacent(),w.peak(),power(&f.bonds),power(&f.leak));
            }
        }
    }
}

pub fn onset() {
    println!("material,twist,link,constant,out,leak,offset,initial_contrast,first,peak_at,peak,total,remaining,error");
    for (name, l) in controls() {
        for eps in [
            0f64, 1e-16, 1e-14, 1e-12, 1e-10, 1e-8, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, 0.5, 1.,
        ] {
            let mut w: Line = stripe(eps);
            let init = w.energy();
            let contrast = w.contrast();
            let (mut at, mut peak, mut first, mut total) = (0, 0., 0, 0.);
            for j in 1..=512 {
                let p = w.step(l).energy();
                total += p;
                if p >= 0.01 * init && first == 0 {
                    first = j;
                }
                if p > peak {
                    peak = p;
                    at = j;
                }
            }
            let error = (w.energy() + total - init).abs();
            assert!(error < 1e-9);
            println!("{name},{},{},{},{},{},{eps},{contrast:.12e},{first},{at},{peak:.12e},{total:.12e},{:.12e},{error:.5e}",l.twist,l.link,l.constant,l.out,l.leak,w.energy());
        }
    }
}

/// Disprove fixed linear scattering at the level of the signed outputs.
pub fn addition() {
    println!("law,parts,t,actual,predicted,difference,max_component,parallelogram,error");
    for (name, law) in controls() {
        for pattern in ["common", "spot", "mask"] {
            let (mut a, mut b) = match pattern {
                "common" => (stripe(0.), Ring(signs(1365).0.map(|v| v * 0.0001))),
                "spot" => {
                    let mut second = single();
                    second.0.rotate_right(2);
                    (single(), second)
                }
                _ => (signs(231), signs(483)),
            };
            let mut sum = Ring::<N>(std::array::from_fn(|i| a.0[i] + b.0[i]));
            let mut diff = Ring::<N>(std::array::from_fn(|i| a.0[i] - b.0[i]));
            let start = sum.energy() + diff.energy() + a.energy() + b.energy();
            let mut emitted = 0.;
            for t in 1..=64 {
                let [x, y, z, d] = [&mut a, &mut b, &mut sum, &mut diff].map(|w| w.step(law));
                emitted += x.energy() + y.energy() + z.energy() + d.energy();
                let err =
                    (start - emitted - sum.energy() - diff.energy() - a.energy() - b.energy())
                        .abs();
                let (mut expected, mut residual, mut max) = (0., 0., 0f64);
                for (u, v, w) in [(x.bonds, y.bonds, z.bonds), (x.leak, y.leak, z.leak)] {
                    for i in 0..N {
                        let q = u[i] + v[i];
                        expected += q.power();
                        let f = q - w[i];
                        residual += f.power();
                        max = max.max(f.0.abs()).max(f.1.abs());
                    }
                }
                let p = z.energy() + d.energy() - 2. * x.energy() - 2. * y.energy();
                assert!(err < 1e-9);
                println!("{name},{pattern},{t},{:.12e},{expected:.12e},{residual:.12e},{max:.12e},{p:.12e},{err:.4e}",z.energy());
            }
        }
    }
}

pub fn balanced_masks() {
    println!("mask,edges,order,first,peak_common_at,peak_common,motion,contrast,adjacent,peak_site,after,linear,permuted,flipped,remaining,peak_later,peak_later_at,error");
    for mask in balanced() {
        for reverse in [false, true] {
            let l = Law {
                reverse,
                ..Law::default()
            };
            let mut w = signs(mask);
            let init = w.energy();
            let (mut first, mut at, mut saved, mut peak, mut prior, mut out) =
                (0., 0, w, 0., 0., 0.);
            for i in 1..=64 {
                let p = w.step(l).energy();
                if i == 1 {
                    first = p;
                }
                out += p;
                let c = w.common();
                // Keep the state at zero for an invariant zero-mean pattern
                // if no common component clears the numerical floor.
                if c > peak && c > 1e-20 * init {
                    peak = c;
                    at = i;
                    saved = w;
                    prior = out;
                }
            }
            let mut linear = saved;
            let mut permuted = saved;
            permuted.0.rotate_right(1);
            let mut flipped = saved;
            for v in flipped.0.iter_mut().step_by(2) {
                *v = *v * (-1.);
            }
            let mut original = saved;
            let mut lights = [0.; 4];
            let (mut top, mut where_at) = (0., 0);
            for i in 1..=512 {
                let p = original.step(l).energy();
                if p > top {
                    top = p;
                    where_at = i;
                }
                lights[0] += p;
                lights[1] += linear.step(Law { twist: 0., ..l }).energy();
                lights[2] += permuted.step(l).energy();
                lights[3] += flipped.step(l).energy();
            }
            let mut err = (prior + saved.energy() - init).abs();
            for (m, y) in [original, linear, permuted, flipped].iter().zip(lights) {
                err = err.max((y + m.energy() - saved.energy()).abs());
            }
            assert!(err < 1e-9 && lights[1] <= saved.contrast() + 1e-9);
            print!(
                "{mask:012b},{},{},{first:.12e},{at},{peak:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                boundaries(mask),
                usize::from(reverse),
                saved.energy(),
                saved.contrast(),
                saved.adjacent(),
                saved.peak()
            );
            for y in lights {
                print!(",{y:.12e}");
            }
            println!(
                ",{:.12e},{top:.12e},{where_at},{err:.4e}",
                original.energy()
            );
        }
    }
}
