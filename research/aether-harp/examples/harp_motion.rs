#![forbid(unsafe_code)]
//! Cross sections for the offline instrument. No event or sample date
//! here is an input to the medium or to either lamp display.
use aether_harp::{
    lab::Lab,
    rig::{prepare, SPIN_MARK},
    Sum,
};
use std::{env, fmt::Write, fs, path::PathBuf};

fn strip(name: &str, track: &mut String, sites: &mut String) {
    let n = 64;
    let s = prepare(name, n).unwrap();
    let mut l = Lab::new(s);
    let mut event = 0;
    let mut active = false;
    let mut w1 = vec![Sum::default(); 2 * n];
    let mut w2 = w1.clone();
    for tick in 0..=48 * n {
        let mut delta = Sum::default();
        let mut count = 0;
        if tick != 0 {
            for (i, x) in l.step().cells.iter().enumerate() {
                if x.gain != 0. {
                    count += 1;
                }
                let d = x.work / n as f64;
                delta.add(d);
                if tick <= 16 * n {
                    w1[i].add(d)
                } else if tick <= 24 * n {
                    w2[i].add(d)
                }
            }
        }
        if !active && count > 0 {
            event += 1
        }
        active = count > 0;
        if active || tick % 4 == 0 {
            let v = l.audit();
            let q = l.world().pairs()[n - 1];
            let pot = l
                .world()
                .pairs()
                .iter()
                .map(|x| s.load.potential(x.q))
                .collect::<Sum>()
                .get()
                / n as f64;
            writeln!(track,"{name},{tick},{event},{count},{:.16e},{:.16e},{pot:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",delta.get(),v.receiver,v.receiver-pot,q.q,q.p,v.light(),v.skin(),v.guides(),v.outgoing.iter().sum::<f64>(),v.source.energy(),v.width).unwrap();
        }
        if [16 * n, 24 * n, 32 * n, 40 * n, 48 * n].contains(&tick) {
            for (i, &x) in l.world().pairs().iter().enumerate() {
                let energy = s.load.density(x) / n as f64;
                let pos = (i as f64 + 0.5) / n as f64 - 1.;
                writeln!(
                    sites,
                    "{name},{tick},{i},{pos},{:.16e},{:.16e},{energy:.16e},{:.16e},{:.16e}",
                    x.q,
                    x.p,
                    w1[i].get(),
                    w2[i].get()
                )
                .unwrap();
            }
        }
    }
    assert_eq!(l.unresolved.get(), 0.);
}

fn rotor(n: usize, t: &mut String, events: &mut String) {
    let live = prepare("live", n).unwrap();
    let mut pair = [live, prepare("slack", n).unwrap()].map(Lab::new);
    let mut prior = [0.; 2];
    let mut pressed = false;
    let mut start = 0;
    let mut hits = 0;
    let mut peak = 0_f64;
    for tick in 0..=n * 48 {
        let mut light = [0.; 2];
        if tick > 0 {
            for (i, l) in pair.iter_mut().enumerate() {
                light[i] = l.step().received.into_iter().collect::<Sum>().get();
            }
        }
        let [a, b] = &mut pair;
        let sa = a.world().lamp().spin;
        let sb = b.world().lamp().spin;
        let pad = a
            .world()
            .pairs()
            .iter()
            .map(|p| live.load.potential(p.q))
            .collect::<Sum>()
            .get()
            / n as f64;
        if pad > 0. && !pressed {
            hits += 1;
            start = tick;
            peak = 0.;
        }
        if pad == 0. && pressed {
            writeln!(events, "{n},{hits},{start},{tick},{peak:.16e}").unwrap();
        }
        peak = peak.max(pad);
        let transition = (pad > 0.) != pressed;
        pressed = pad > 0.;
        if tick % (n / 8) == 0 || transition || prior != [sa, sb] {
            let v = a.audit();
            let w = b.audit();
            writeln!(t,"{n},{tick},{hits},{pad:.12e},{sa:.16e},{sb:.16e},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",u8::from(sa>=SPIN_MARK),u8::from(sb>=SPIN_MARK),v.light(),w.light(),light[0],light[1],v.receiver,w.receiver).unwrap();
        }
        assert!(sa >= prior[0] && sb >= prior[1]);
        prior = [sa, sb];
    }
    if pressed {
        writeln!(events, "{n},{hits},{start},0,{peak:.16e}").unwrap();
    }
}
fn main() {
    let mut args = env::args_os().skip(1);
    let dir = PathBuf::from(args.next().expect("harp_motion NEW_DIRECTORY"));
    assert!(args.next().is_none());
    fs::create_dir(&dir).unwrap();
    let mut track=String::from("case,section,event,sites,transfer,held,potential,kinetic,q,p,light,skin,guides,escaped,source,width\n");
    let mut sites = String::from("case,section,site,x,q,p,held,w1,w2\n");
    let mut t=String::from("n,section,episode,pad,live,slack,touch_live,touch_slack,remaining_live,remaining_slack,light_live,light_slack,held_live,held_slack\n");
    let mut e = String::from("n,episode,start,release,peak\n");
    for name in ["eight", "sixteen", "free"] {
        strip(name, &mut track, &mut sites);
    }
    for n in [16, 24, 64, 128] {
        rotor(n, &mut t, &mut e);
    }
    for (name, data) in [
        ("motion", track),
        ("strip", sites),
        ("rotor", t),
        ("engagements", e),
    ] {
        let cols = data.lines().next().unwrap().split(',').count();
        assert!(data.len() < 1_450_000 && data.lines().all(|x| x.split(',').count() == cols));
        fs::write(dir.join(format!("{name}.csv")), data).unwrap();
    }
}
