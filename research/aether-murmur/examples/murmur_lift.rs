#![forbid(unsafe_code)]
//! Kiln never recorded a phase for its heat. Do not smuggle one in
//! under the name of a recovered history.
mod common;
use aether_kiln::{
    lab::{directions, pads},
    reader::{DOSE, READER},
    Kiln, Transport,
};
use aether_murmur::{lab::Draw, Chamber, Material, State, A, B, C, N};
use common::Run;
use std::fmt::Write;

type Profiles = [[f64; 2]; N];
fn bin(k: &Kiln) -> Profiles {
    let mut parts = [[0.; 2]; N];
    for (i, head) in [A, B, C].into_iter().zip(pads(k.chamber())) {
        parts[i] = head;
    }
    for (line, indices) in directions(k).into_iter().zip([[1, 2, 3], [7, 6, 5]]) {
        assert_eq!(line.len() % 3, 0);
        for (chunk, i) in line.chunks_exact(line.len() / 3).zip(indices) {
            for p in chunk {
                for (out, v) in parts[i].iter_mut().zip(p) {
                    *out += k.h() * v;
                }
            }
        }
    }
    parts
}
fn lift(w: &Chamber, amounts: Profiles, choice: &str) -> (State, f64) {
    let mut v = w.blank().values().to_vec();
    let mut draw = Draw::new(0);
    let mut delta = 0_f64;
    for (i, [a, b]) in amounts.into_iter().enumerate() {
        let strip = &mut v[w.bank(i)];
        if [A, B, C].contains(&i) {
            for (j, p) in strip.chunks_exact_mut(2).enumerate() {
                let e = if j < 8 { a / 8. } else { b / 64. };
                let phase = match choice {
                    "alternate" if j % 2 == 1 => -1.,
                    "opposed" if i == C => -1.,
                    _ => 1.,
                };
                if choice == "scattered" {
                    draw.shell(p, e);
                } else {
                    p[0] = phase * (2. * e).sqrt();
                }
            }
            for (range, original) in [(0..16, a), (16..144, b)] {
                delta = delta.max((aether_murmur::energy(&strip[range]) - original).abs());
            }
        } else {
            // A choice of basis, converting directional energies on
            // a longitudinal road into two amplitudes on a side branch.
            let positive = if choice == "opposed" && i > B {
                -1.
            } else {
                1.
            };
            let negative = if choice == "swap" {
                -positive
            } else {
                positive
            };
            strip[0] = positive * a.sqrt() + negative * b.sqrt();
            strip[1] = negative * b.sqrt() - positive * a.sqrt();
            delta = delta
                .max((0.25 * (strip[0] - strip[1]).powi(2) - a).abs())
                .max((0.25 * (strip[0] + strip[1]).powi(2) - b).abs());
        }
    }
    (w.state(v).unwrap(), delta)
}
fn main() -> aether_kiln::Result<()> {
    let run = Run::start();
    let w = Chamber::new(Material::default(), 32, false)?;
    let mut lift_table=String::from("origin,control,phase,heat,removed,added,j,old_hand,old_dry,old_repeat,hand,h_tick,tip,l_tick,energy_error,bin_error\n");
    let mut fields = String::from("origin,control,site,first,second\n");
    for (src, ends) in [("like", [-1, -1]), ("unlike", [-1, 1]), ("blank", [0, 0])] {
        if run.small && src == "unlike" {
            continue;
        }
        let mut old = Kiln::new(2, ends, READER, Transport::default())?;
        old.wait(64)?;
        let removed = old.rest()?.exported;
        for control in ["rest", "flat", "moving"] {
            if src == "blank" && control != "flat" {
                continue;
            }
            let mut k = old.clone();
            let added = if control == "rest" {
                0.
            } else {
                k.level(20., if control == "flat" { 0. } else { 1. })?;
                20. - old.snapshot().heat()
            };
            let heat = k.snapshot().heat();
            let amounts = bin(&k);
            for (i, [a, b]) in amounts.into_iter().enumerate() {
                writeln!(fields, "{src},{control},{i},{a:.16e},{b:.16e}").unwrap();
            }
            let free = k.clone().wait(128)?;
            assert_eq!(free.end.motion, 0.);
            k.push(DOSE, 1)?;
            let one = k.wait(64)?;
            k.push(DOSE, 1)?;
            let two = k.wait(32)?;
            for mode in ["coherent", "alternate", "opposed", "swap", "scattered"] {
                let (mut z, bin_error) = lift(&w, amounts, mode);
                let j: f64 = (0..N).map(|i| w.current(&z, i)).sum();
                let [a, b] = w.watch(&mut z, 128 * w.rate());
                let error = (z.energy() - heat).abs();
                assert!(error < 1e-9 && bin_error < 1e-11);
                writeln!(lift_table,"{src},{control},{mode},{heat:.12},{removed:.15e},{added:.15e},{j:.12},{:.12},{:.12},{:.12},{:.12},{},{:.12},{},{error:.6e},{bin_error:.6e}",
                    free.hand,one.dry(),two.dry(),a.peak,a.when,b.peak,b.when).unwrap();
            }
        }
    }
    run.write("lift", lift_table);
    run.write("bins", fields);
    Ok(())
}
