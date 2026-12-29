#![forbid(unsafe_code)]
//! Reverse each coordinate while the extra spring is slack. Every phase
//! gets its own unguarded control. The dates belong only to the bench.
use aether_harp::{
    lab::Lab,
    rig::{duet_signal, early_signal, prepare},
    Intervention::{self, *},
    Pair, Sum,
};
use std::{env, fmt::Write, fs, path::PathBuf};

fn alone(base: &Lab, mode: Intervention) -> Lab {
    let copy = base.branch(mode);
    let a = base.world();
    let b = copy.world();
    assert_eq!(copy.carried.get(), 0.);
    assert_eq!(a.inventory(), b.inventory());
    for (p, q) in a.skins().iter().zip(b.skins()) {
        assert_eq!(p.waves(), q.waves());
    }
    let g = a.setup().load;
    for (&p, &q) in a.pairs().iter().zip(b.pairs()) {
        let expected = Pair {
            q: if matches!(mode, ReverseQ | ReverseBoth) {
                -p.q
            } else {
                p.q
            },
            p: if matches!(mode, ReverseP | ReverseBoth) {
                -p.p
            } else {
                p.p
            },
        };
        assert_eq!(q, expected);
        assert_eq!(g.density(p).to_bits(), g.density(q).to_bits());
        assert_eq!(g.pad_density(q.q), 0.);
    }
    copy
}

fn flag(slot: &mut usize, k: usize, condition: bool) {
    if *slot == 0 && condition {
        *slot = k;
    }
}

fn trial(base: &Lab, reference: &Lab, mode: Intervention, table: &mut String) {
    let mut l = alone(base, mode);
    let mut b = alone(reference, mode);
    let s = l.world().setup();
    let n = s.n;
    let cut = l.tick;
    let mut peak = 0_f64;
    let mut stop = 0.;
    let mut first = 0;
    let mut site = None;
    let mut filters = [[0_usize; 2]; 2];
    let mut times = [0_usize; 3];
    let mut work = Sum::default();
    let mut held = 0.;
    let mut peak_q = 0_f64;
    let initial = l.world().receiver_energy();
    let extension = l
        .world()
        .pairs()
        .iter()
        .map(|v| s.load.potential(v.q))
        .collect::<Sum>()
        .get()
        / n as f64;
    let (mut local_before, mut local_gain, mut local_touch) = (0., 0., 0.);
    let mut impulse = vec![Sum::default(); 2 * n];
    let mut first_cut = 0;
    let mut drive_end = 0;
    for k in cut + 1..=48 * n {
        let x = l.step();
        let y = b.step();
        let a = l.world();
        let c = b.world();
        if k <= 10 * n {
            let mut pad = Sum::default();
            for (i, (&v, e)) in a.pairs().iter().zip(&x.cells).enumerate() {
                let u = s.load.pad_density(v.q);
                peak_q = peak_q.max(v.q);
                pad.add(u);
                work.add(e.work / n as f64);
                impulse[i].add(e.work);
                if u > 0. && site.is_none() {
                    site = Some(i);
                    local_before = s.load.density(base.world().pairs()[i]);
                    local_gain = impulse[i].get();
                    local_touch = s.load.density(v);
                    assert!((local_before + local_gain - local_touch).abs() < 1e-13);
                }
            }
            stop = pad.get() / n as f64;
            peak = peak.max(stop);
            flag(&mut first, k, stop > 0.);
            if k == 10 * n {
                held = a.receiver_energy();
                assert_eq!(l.contacts.len(), 2);
                first_cut = l.contacts[1].start;
                drive_end = l.contacts[1].end;
                assert!(l.contacts[0].end < cut && cut < first_cut && drive_end < k);
                assert!((held - initial - work.get()).abs() < 1e-13);
                assert!((l.contacts[1].net() - work.get()).abs() < 1e-13);
            }
        } else if first == 0 {
            flag(
                &mut first,
                k,
                a.pairs().iter().any(|v| s.load.pad_density(v.q) > 0.),
            );
        }
        let live = x.absorbed_power(n);
        let bare = y.absorbed_power(n);
        flag(
            &mut times[0],
            k,
            x.cells.iter().zip(&y.cells).any(|(x, y)| x.j != y.j),
        );
        flag(&mut times[1], k, live != bare);
        flag(&mut times[2], k, a.lamp().spin != c.lamp().spin);
        for (f, (spin, power)) in filters
            .iter_mut()
            .zip([(a.lamp().spin, live), (c.lamp().spin, bare)])
        {
            flag(&mut f[0], k, early_signal(spin, power));
            flag(&mut f[1], k, duet_signal(spin, power));
        }
        if k % n == 0 {
            l.audit();
            b.audit();
        }
    }
    let [reaction, beam, spin] = times;
    assert!(reaction == 0 || (first > 0 && reaction >= first));
    assert!(beam == 0 || (reaction > 0 && beam > reaction));
    assert!(spin == 0 || (beam > 0 && spin >= beam));
    let index = site.map_or(-1, |i| i as i32);
    let full = l.audit();
    let empty = b.audit();
    write!(
        table,
        "{n},{cut},{mode:?},{first_cut},{drive_end},{first},{index}"
    )
    .unwrap();
    for v in [
        initial,
        extension,
        work.get(),
        held,
        peak,
        stop,
        peak_q,
        local_before,
        local_gain,
        local_touch,
    ] {
        write!(table, ",{v:.16e}").unwrap();
    }
    for k in times.into_iter().chain(filters.into_iter().flatten()) {
        write!(table, ",{k}").unwrap();
    }
    for v in [
        full.source.spin,
        empty.source.spin,
        full.light(),
        empty.light(),
        l.balance_error.max(b.balance_error),
        l.momentum_error.max(b.momentum_error),
        l.work_error.max(b.work_error),
        l.unresolved.get().max(b.unresolved.get()),
    ] {
        write!(table, ",{v:.16e}").unwrap();
    }
    table.push('\n');
}
fn main() {
    let mut args = env::args_os().skip(1);
    let out = PathBuf::from(args.next().expect("harp_turn NEW_DIRECTORY [--sample]"));
    let opt = args.next();
    assert!(args.next().is_none() && opt.as_ref().is_none_or(|s| s == "--sample"));
    fs::create_dir(&out).unwrap();
    let mut table=String::from("n,cut,mode,start,end,first,site,initial,elastic,work,held,peak_pad,end_pad,highest,local_first,local_gain,local_at_hit,reaction,beam,spin,early,listen,early_bare,listen_bare,end_live,end_bare,light,bare_light,balance,momentum,work_error,unresolved\n");
    for n in [16, 24, 32, 48, 56, 64, 72, 96, 128, 192, 256] {
        if opt.is_some() && n != 64 {
            continue;
        }
        let mut base = Lab::new(prepare("duet", n).unwrap());
        let mut bare = Lab::new(prepare("unguarded", n).unwrap());
        for t in 23..=28 {
            if opt.is_some() && t != 24 {
                continue;
            }
            while base.tick < t * n / 4 {
                base.step();
                bare.step();
                assert_eq!(base.world().pairs(), bare.world().pairs());
                let a = base.world().setup().load;
                assert!(!base.world().pairs().iter().any(|v| a.pad_density(v.q) > 0.));
            }
            assert_eq!(base.audit(), bare.audit());
            for kind in [Untouched, ReverseQ, ReverseP, ReverseBoth] {
                trial(&base, &bare, kind, &mut table)
            }
        }
    }
    fs::write(out.join("turn.csv"), table).unwrap();
}
