#![forbid(unsafe_code)]
//! Open after A or after B. Inspect position, shape, return and recoil.
//! The grid study fits a quadratic in inverse mass using three simulations.
//! The finite-mass test at 16 is withheld from that fit.
use aether_coil::{
    lab::{source_price, Bench},
    *,
};
use std::{fmt::Write, fs, path::Path};

const HEADER:&str="n,path,arm_a,arm_b,offset_cells,mass_a,mass_b,energy,price,first_out,across,at_b,last_out,first_loss,returned,skin,back,guide,p_z,work,guide_law_error,p_law_error,lower,span,lead_b,mean_b,sd_b,k_e4,energy_error,p_error,x_error\n";

#[derive(Clone, Copy)]
struct Fit {
    k: f64,
    centre: f64,
}

fn one(rows: &mut String, s: Setup, open: bool) -> Fit {
    let mut b = Bench::new(s).unwrap();
    let n = s.n;
    let v = b.through(11 * n).unwrap();
    assert_eq!(b.visits(), if open { 1 } else { 2 });
    assert_eq!(v.light(), 0.);
    let e = s.dose;
    let a = b.balance.emitted[0].get();
    let t = b.balance.crossing();
    let exit = b.balance.escape();
    let d = v.guides();
    let p = v.axial;
    let w = b.balance.work.get();
    let k = v.skin();
    let mut at = 0.;
    let mut refund = 0.;
    let (mut lead, mut mean, mut sd) = (-1., -1., -1.);
    let mut price = 0.;
    let nf = n as f64;
    if !open {
        let hit = &b.visits[1][0];
        at = hit.energy();
        lead = hit.start as f64 / nf;
        mean = lead + hit.mean() / nf;
        sd = hit.variance().sqrt() / nf;
        refund = (exit - at) / (e - a);
        if s.geometry != Geometry::Fixed {
            price =
                ((a * a + t * t) / s.masses[0] + (t * t + at * at) / s.masses[1]) / (2. * C * C);
        }
        assert!((a - at - d).abs() < 1e-12 * e);
    }
    let law = (d - price).abs();
    let p_expected = if open { e + a } else { k + w + 2. * d };
    let residual = (C * p - p_expected).abs();
    let floor = p * p / 64.;
    assert!(law < 1e-12 * e && residual < 1e-11 * e);
    assert!(k >= floor && exit > 0. && k > 0. && e > a);
    let label = if open {
        "open"
    } else {
        match s.geometry {
            Geometry::Fixed => "fixed",
            Geometry::Material => "material",
            Geometry::Free => "free",
        }
    };
    let off = ((s.rest_flight() - 8.) * nf).round() as i32;
    let mut row = format!("{n},{label},{},{},{off}", s.arms[0], s.arms[1]);
    for x in [
        s.masses[0],
        s.masses[1],
        e,
        source_price(e),
        a,
        t,
        at,
        exit,
        e - a,
        refund,
        k,
        v.back,
        d,
        p,
        w,
        law,
        residual,
        floor,
        v.width,
        lead,
        mean,
        sd,
        k / e.powi(4),
        b.balance.de,
        b.balance.dp,
        b.balance.dx,
    ] {
        assert!(x.is_finite());
        write!(row, ",{x:.16e}").unwrap();
    }
    writeln!(rows, "{row}").unwrap();
    Fit {
        k: k / e.powi(4),
        centre: mean,
    }
}

fn save(output: &Path, name: &str, rows: String) {
    println!("{} {}", name, rows.lines().count() - 1);
    fs::write(output.join(format!("{name}.csv")), rows).unwrap();
}
fn back(n: usize, e: f64) -> Setup {
    Setup {
        n,
        dose: e,
        arms: [26.; 2],
        taps: [0., 1.],
        drag: 0.,
        ..Setup::default()
    }
}
// Follow-up after the n<=512 sign discrepancy. Hold the weak dose
// fixed on the longest series. Repeat a subset at one quarter of it.
fn refine(out: &Path) {
    fs::create_dir(out).unwrap();
    let mut rows = String::from(HEADER);
    let mut fits = String::from("n,energy,ideal,m1,m2,cross,square\n");
    for n in [256, 512, 768, 1024, 1536] {
        for e in [1. / 16384., 1. / 65536.] {
            if e < 1. / 16384. && (n == 768 || n == 1536) {
                continue;
            }
            let base = back(n, e);
            let ideal = one(
                &mut rows,
                Setup {
                    geometry: Geometry::Fixed,
                    ..base
                },
                false,
            )
            .k;
            let [a, b] = [1., 2.].map(|m| {
                one(
                    &mut rows,
                    Setup {
                        masses: [m; 2],
                        ..base
                    },
                    false,
                )
                .k
            });
            let cross = 4. * (b - ideal) - (a - ideal);
            let square = a - ideal - cross;
            writeln!(
                fits,
                "{n},{e:.16e},{ideal:.16e},{a:.16e},{b:.16e},{cross:.16e},{square:.16e}"
            )
            .unwrap();
        }
    }
    save(out, "frontier", fits);
    save(out, "refined", rows);
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (dir, fine) = match args.as_slice() {
        [d] => (d, false),
        [d, flag] if flag == "--fine" => (d, true),
        [d, flag] if flag == "--refine" => return refine(Path::new(d)),
        _ => panic!("usage: coil_echo NEW_DIRECTORY [--fine | --refine]"),
    };
    let out = Path::new(dir);
    fs::create_dir(out).unwrap();
    let mut rows = String::from(HEADER);
    let mut fits=String::from("n,energy,path,ideal,cross,square,m16_measured,m16_predicted,scaled_delay1,scaled_delay2,scaled_delay16\n");
    for n in [16, 32, 64, 128, 256, 512] {
        if !fine && n > 64 {
            break;
        }
        let first = back(n, 0.25);
        one(
            &mut rows,
            Setup {
                taps: [1., 0.],
                ..first
            },
            true,
        );
        for e in [0.25, 0.015625, 1. / 1024., 1. / 16384.] {
            if n == 512 && e != 1. / 16384. {
                continue;
            }
            let base = back(n, e);
            let ideal = one(
                &mut rows,
                Setup {
                    geometry: Geometry::Fixed,
                    ..base
                },
                false,
            )
            .k;
            let mut shift = [0.; 3];
            for geometry in [Geometry::Material, Geometry::Free] {
                let [a, b, c] = [1., 2., 16.].map(|m| {
                    one(
                        &mut rows,
                        Setup {
                            geometry,
                            masses: [m; 2],
                            ..base
                        },
                        false,
                    )
                });
                let cross = 4. * (b.k - ideal) - (a.k - ideal);
                let square = a.k - ideal - cross;
                let test = ideal + cross / 16. + square / 256.;
                let path = if geometry == Geometry::Material {
                    "material"
                } else {
                    "free"
                };
                for (i, (f, m)) in [(a, 1.), (b, 2.), (c, 16.)].iter().enumerate() {
                    shift[i] = if geometry == Geometry::Material {
                        f.centre
                    } else {
                        (f.centre - shift[i]) * m / e
                    };
                }
                write!(fits,"{n},{e:.16e},{path},{ideal:.16e},{cross:.16e},{square:.16e},{:.16e},{test:.16e}",c.k).unwrap();
                for dt in shift {
                    let v = if geometry == Geometry::Material {
                        0.
                    } else {
                        dt
                    };
                    write!(fits, ",{v:.16e}").unwrap();
                }
                fits.push('\n');
            }
        }
    }
    save(out, "recovery", rows);
    save(out, "fits", fits);
    let mut rows = String::from(HEADER);
    for n in [16, 32, 64, 128, 256] {
        if !fine && n > 32 {
            break;
        }
        for geometry in [Geometry::Fixed, Geometry::Material, Geometry::Free] {
            for j in [-1, 0, 1] {
                let base = back(n, 0.25);
                one(
                    &mut rows,
                    Setup {
                        geometry,
                        arms: [26., 26. + (j as f64) * C / (n as f64)],
                        ..base
                    },
                    false,
                );
            }
        }
    }
    for geometry in [Geometry::Fixed, Geometry::Material, Geometry::Free] {
        for i in -16..=16 {
            one(
                &mut rows,
                Setup {
                    geometry,
                    arms: [26., 26. + i as f64 / 4.],
                    ..back(32, 0.25)
                },
                false,
            );
        }
    }
    for i in [6., 14., 22., 30., 38., 46.] {
        one(
            &mut rows,
            Setup {
                arms: [i, 52. - i],
                ..back(32, 0.25)
            },
            false,
        );
    }
    save(out, "registration", rows);
    let mut rows = String::from(HEADER);
    let n = if fine { 64 } else { 16 };
    for e in [0.25, 0.015625, 1. / 1024.] {
        let base = back(n, e);
        one(
            &mut rows,
            Setup {
                geometry: Geometry::Fixed,
                ..base
            },
            false,
        );
        for geometry in [Geometry::Material, Geometry::Free] {
            for m in [
                0.25, 0.5, 1., 2., 4., 4.75, 5., 6., 7., 8., 9., 9.5, 10., 10.5, 11., 12., 14.,
                16., 20., 32., 64., 256., 1024.,
            ] {
                one(
                    &mut rows,
                    Setup {
                        geometry,
                        masses: [m; 2],
                        ..base
                    },
                    false,
                );
            }
            for masses in [[1., 16.], [16., 1.], [2., 8.], [8., 2.]] {
                one(
                    &mut rows,
                    Setup {
                        geometry,
                        masses,
                        ..base
                    },
                    false,
                );
            }
        }
    }
    save(out, "masses", rows);
    // Restore the yielding strip. At high dose the outgoing acoustic
    // motion can already have paid for work before the optical return.
    let mut rows = String::from(HEADER);
    let n = if fine { 64 } else { 32 };
    for e in [0.0625, 0.125, 0.25, 0.375, 0.5, 0.75, 1.] {
        for drag in [0., 4.] {
            let base = Setup { drag, ..back(n, e) };
            one(
                &mut rows,
                Setup {
                    taps: [1., 0.],
                    ..base
                },
                true,
            );
            one(&mut rows, base, false);
        }
    }
    save(out, "yielding", rows);
}
