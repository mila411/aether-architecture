#![forbid(unsafe_code)]
//! Ask both questions on one road. The bench can remove components or
//! move a slack stop. The lamp never sees any of these interventions.
use aether_harp::{
    lab::{Control, Lab},
    rig::{duet_signal, prepare},
    Intervention, Pair, Reading, Setup, Spring, Sum,
};
use std::{env, fmt::Write, fs, path::PathBuf};

#[derive(Default)]
struct Tables {
    strokes: String,
    controls: String,
    light: String,
    site: String,
}

#[derive(Clone, Default)]
struct View {
    first: usize,
    release: usize,
    again: usize,
    reaction: usize,
    power_change: usize,
    spin_change: usize,
    band: usize,
    trip: usize,
    dark: usize,
    highest: f64,
    maximum_pad: f64,
    beam: f64,
    early: f64,
    lamp: f64,
    differs: usize,
}

fn set(t: &mut usize, k: usize, yes: bool) {
    if yes && *t == 0 {
        *t = k
    }
}
impl View {
    fn observe(&mut self, l: &Lab, step: &Reading) {
        let k = l.tick;
        let w = l.world();
        let s = w.setup();
        let mut pad = Sum::default();
        for x in w.pairs() {
            pad.add(s.load.pad_density(x.q));
            if k <= 10 * s.n {
                self.highest = self.highest.max(x.q)
            }
        }
        let energy = pad.get() / s.n as f64;
        set(&mut self.first, k, energy > 0.);
        set(&mut self.release, k, self.first > 0 && energy == 0.);
        set(&mut self.again, k, self.release > 0 && energy > 0.);
        self.maximum_pad = self.maximum_pad.max(energy);
        self.beam = step.absorbed_power(s.n);
        self.lamp = w.lamp().spin;
        let in_band = (0.3964..0.39663).contains(&self.lamp);
        if self.beam > 0. {
            set(&mut self.band, k, in_band);
            set(&mut self.trip, k, duet_signal(self.lamp, self.beam));
        }
        if self.dark == 0 && k >= s.n && w.inventory().light() == 0. {
            self.dark = k
        }
        if k == 10 * s.n {
            self.early = l.world().receiver_energy()
        }
    }
    fn compare(&mut self, k: usize, r: &Reading, b: &Reading, bare: &View, live_spin: f64) {
        set(
            &mut self.reaction,
            k,
            r.cells.iter().zip(&b.cells).any(|(x, y)| x.j != y.j),
        );
        set(&mut self.power_change, k, self.beam != bare.beam);
        set(&mut self.spin_change, k, self.lamp != bare.lamp);
        set(&mut self.differs, k, self.lamp != live_spin);
    }
}

struct Run {
    l: Lab,
    v: View,
}
impl Run {
    fn new(l: Lab) -> Self {
        Self {
            l,
            v: View::default(),
        }
    }
    fn step(&mut self) -> Reading {
        let r = self.l.step();
        self.v.observe(&self.l, &r);
        if self.l.tick % self.l.world().setup().n == 0 {
            self.l.audit();
        }
        r
    }
    fn report(mut self, name: &str, branch: &str, t: &mut Tables) {
        let end = self.l.audit();
        let v = self.v;
        let s = self.l.world().setup();
        assert!(v.dark == 0 || end.light() == 0.);
        assert!(v.trip == 0 || (v.band != 0 && v.band <= v.trip));
        write!(t.controls, "{name},{},{branch},{}", s.n, self.l.tick).unwrap();
        for k in [
            v.first,
            v.release,
            v.again,
            v.reaction,
            v.power_change,
            v.spin_change,
            v.differs,
            v.band,
            v.trip,
            v.dark,
        ] {
            write!(t.controls, ",{k}").unwrap();
        }
        for x in [
            v.highest,
            v.maximum_pad,
            v.early,
            end.receiver,
            self.l.carried.get(),
            end.source.spin,
            end.light(),
            self.l.balance_error,
            self.l.momentum_error,
            self.l.work_error,
            self.l.unresolved.get(),
        ] {
            write!(t.controls, ",{x:.16e}").unwrap();
        }
        t.controls.push('\n');
    }
}

fn amplitude(l: &Lab) -> f64 {
    let s = l.world().setup();
    l.world()
        .pairs()
        .iter()
        .map(|p| p.q.hypot(p.p / (s.load.mu * s.load.omega())))
        .fold(0., f64::max)
}

fn compare(name: &str, s: Setup, t: &mut Tables) {
    let n = s.n;
    let Spring::Guarded { omega, gap, pad } = s.load.spring else {
        unreachable!()
    };
    let mut harmonic = s;
    harmonic.load.spring = Spring::Harmonic { omega };
    let mut live = Run::new(Lab::new(s));
    let mut bare = Run::new(Lab::new(harmonic));
    let mut controls = None;
    let mut late = None;
    let mut once = None;
    let (mut lift, mut install) = (0, 0);
    let (mut onset, mut site) = (0, 0);
    let mut gain_first = 0.;
    let mut gain_second = 0.;
    let mut p1 = vec![Pair::default(); 2 * n];
    let mut local = vec![Sum::default(); 2 * n];
    let mut last = vec![0; 2 * n];
    let mut last_here = 0;
    let mut q = 0.;
    let mut p = 0.;
    let mut from_first = 0.;
    let mut from_second = 0.;
    let mut hold = 0.;
    let mut deficit = 0.;
    let mut isolated = [0.; 4];
    let mut amps = [0.; 4];
    let mut strokes = 0;
    let mut first = [0; 4];
    let show = name == "base" && matches!(n, 32 | 64 | 128);
    let mut motion = Vec::new();
    for k in 1..=48 * n {
        let r = live.step();
        let b = bare.step();
        let speed = live.v.lamp;
        live.v.compare(k, &r, &b, &bare.v, speed);
        set(&mut bare.v.differs, k, bare.v.lamp != speed);
        if k == 6 * n {
            assert_eq!(live.v.first, 0);
            assert_eq!(live.l.world().pairs(), bare.l.world().pairs());
            assert_eq!(live.l.world().lamp().spin, bare.l.world().lamp().spin);
            assert_eq!(live.l.contacts.len(), 1);
            gain_first = live.l.world().receiver_energy();
            p1.copy_from_slice(live.l.world().pairs());
            controls = Some([
                Run::new(live.l.branch(Intervention::Disconnect)),
                Run::new(live.l.branch(Intervention::Replace)),
                Run::new(live.l.control(Control::RemoveQ).unwrap()),
                Run::new(live.l.control(Control::RemoveP).unwrap()),
            ]);
        }
        if k > 6 * n && k <= 10 * n {
            let controls = controls.as_mut().unwrap();
            for other in controls.iter_mut() {
                other.step();
            }
            for (i, e) in r.cells.iter().enumerate() {
                local[i].add(e.work);
                if e.drive != 0. {
                    last[i] = k;
                }
            }
            if n == 64 && name == "base" {
                let fields = [
                    &live,
                    &controls[0],
                    &controls[1],
                    &controls[2],
                    &controls[3],
                    &bare,
                ]
                .map(|m| m.l.world().pairs().to_vec());
                motion.push((k, fields));
            }
            if live.v.first == k {
                onset = k;
                site = live
                    .l
                    .world()
                    .pairs()
                    .iter()
                    .position(|p| p.q > gap)
                    .unwrap();
                let x = live.l.world().pairs()[site];
                q = p1[site].q;
                p = p1[site].p;
                from_first = s.load.density(p1[site]);
                from_second = local[site].get();
                hold = s.load.density(x);
                deficit = s.load.pad_density(x.q);
                last_here = last[site];
                assert!((from_first + from_second - hold).abs() < 1e-13);
            }
            if k == 10 * n {
                strokes = live.l.contacts.len();
                for (j, event) in live.l.contacts.iter().take(2).enumerate() {
                    first[2 * j] = event.start;
                    first[2 * j + 1] = event.end;
                }
                gain_second = live.l.world().receiver_energy() - gain_first;
                for (i, c) in controls.iter().enumerate() {
                    isolated[i] = c.v.highest;
                    // This is the free amplitude only when the pad is slack.
                    amps[i] = amplitude(&c.l);
                }
            }
        }

        for it in [&mut once, &mut late] {
            if let Some(m) = it.as_mut() {
                let m: &mut Run = m;
                let step = m.step();
                m.v.compare(k, &step, &b, &bare.v, speed);
            }
        }
        if live.v.release == k {
            lift = k;
            let x = live.l.control(Control::Lift).unwrap();
            assert_eq!(x.world().pairs(), live.l.world().pairs());
            once = Some(Run {
                l: x,
                v: live.v.clone(),
            });
        }
        if install == 0
            && lift > 0
            && live.v.again == 0
            && bare.l.world().pairs().iter().all(|p| p.q <= gap)
        {
            install = k;
            let x = bare.l.fit_slack_stop(gap, pad).unwrap();
            assert_eq!(x.world().pairs(), bare.l.world().pairs());
            late = Some(Run {
                l: x,
                v: bare.v.clone(),
            });
        }
        if show {
            let v = [
                &live.v,
                &bare.v,
                once.as_ref().map_or(&live.v, |x| &x.v),
                late.as_ref().map_or(&bare.v, |x| &x.v),
            ];
            if v.iter().any(|x| x.beam > 0.) {
                write!(t.light, "{n},{k}").unwrap();
                for x in v {
                    write!(
                        t.light,
                        ",{:.16e},{:.16e},{}",
                        x.lamp,
                        x.beam,
                        u8::from(duet_signal(x.lamp, x.beam))
                    )
                    .unwrap();
                }
                t.light.push('\n');
            }
        }
    }
    let [a, b, c, d] = first;
    let both = strokes == 2
        && b < 6 * n
        && 6 * n < c
        && d < 10 * n
        && onset > c
        && onset <= d
        && gain_first > 0.
        && gain_second > 0.
        && from_first > 0.
        && from_second > 0.
        && (0..2).all(|i| isolated[i] < gap && amps[i] < gap);
    let linked = live.v.first > 0
        && live.v.reaction >= live.v.first
        && live.v.power_change > live.v.reaction
        && live.v.spin_change >= live.v.power_change;
    let reads = linked
        && live.v.trip >= live.v.spin_change
        && bare.v.trip == 0
        && live.v.dark > 0
        && bare.v.dark > 0;
    if show {
        assert!(lift > 0 && install > 0 && install < live.v.again && onset > 0);
        for (k, fields) in motion {
            write!(t.site, "{n},{site},{k}").unwrap();
            for field in &fields {
                let x = field[site];
                write!(t.site, ",{:.16e},{:.16e}", x.q, x.p).unwrap();
            }
            t.site.push('\n');
        }
    }
    let opening = s.gap.map_or(-1., |g| g.0);
    writeln!(t.strokes,"{name},{n},{omega},{gap},{pad},{},{},{opening},{},{},{strokes},{a},{b},{c},{d},{gain_first:.16e},{gain_second:.16e},{onset},{site},{q:.16e},{p:.16e},{from_first:.16e},{from_second:.16e},{hold:.16e},{deficit:.16e},{last_here},{lift},{install},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{}",
        s.load.gear,s.load.yield_speed,s.dose,s.tap,amps[0],amps[1],amps[2],amps[3],u8::from(both),u8::from(linked),u8::from(reads)).unwrap();
    live.report(name, "live", t);
    bare.report(name, "bare", t);
    if let Some(x) = once {
        x.report(name, "once", t);
    }
    if let Some(x) = late {
        x.report(name, "late", t);
    }
    for (x, branch) in controls
        .unwrap()
        .into_iter()
        .zip(["disconnect", "replace", "no_q", "no_p"])
    {
        x.report(name, branch, t);
    }
}

fn main() {
    let mut a = env::args_os().skip(1);
    let out = a.next().expect("harp_duet [--sample] NEW_DIRECTORY");
    let short = out == "--sample";
    let dir = PathBuf::from(if short { a.next().unwrap() } else { out });
    assert!(a.next().is_none());
    fs::create_dir(&dir).unwrap();
    let mut t=Tables{
    strokes:"case,n,omega,gap,pad,gear,yield_speed,opening,dose,tap,strokes,start1,end1,start2,end2,w1,w2,onset,site,q6,p6,h1,h2,h_touch,local_pad,last_kick,lift,install,amp_disconnect,amp_replace,amp_no_q,amp_no_p,both,linked,reads\n".into(),
    controls:"case,n,branch,cut,first,release,again,reaction,power_change,spin_change,vs_live,band,trip,dark,peak_q,peak_pad,at10,held,carried,spin,light,balance,momentum,work,unresolved\n".into(),
    light:"n,k,live,live_power,live_hit,bare,bare_power,bare_hit,once,once_power,once_hit,late,late_power,late_hit\n".into(),
    site:"n,site,k,q,p,q_disconnect,p_disconnect,q_replace,p_replace,q_no_q,p_no_q,q_no_p,p_no_p,q_bare,p_bare\n".into()};
    for n in [16, 24, 32, 48, 56, 64, 72, 96, 128, 192, 256] {
        if short && n != 64 {
            continue;
        }
        let s = prepare("duet", n).unwrap();
        compare("base", s, &mut t);
        if short || !matches!(n, 32 | 64 | 128) {
            continue;
        }
        for (j, value) in [
            0.020, 0.021, 0.022, 0.023, 0.025, 0.026, 0.028, 0.033, 0.038,
        ]
        .into_iter()
        .enumerate()
        {
            let mut x = s;
            x.load.spring = Spring::Guarded {
                omega: s.load.omega(),
                gap: value,
                pad: 1.5,
            };
            compare(&format!("gap{j}"), x, &mut t)
        }
        for (j, value) in [0.5, 1., 2., 3., 4.].into_iter().enumerate() {
            let mut x = s;
            x.load.spring = Spring::Guarded {
                omega: s.load.omega(),
                gap: 0.024,
                pad: value,
            };
            compare(&format!("pad{j}"), x, &mut t)
        }
        for (j, value) in [0.022, 0.024, 0.026, 0.028].into_iter().enumerate() {
            let mut x = s;
            x.load.yield_speed = value;
            compare(&format!("yield{j}"), x, &mut t)
        }
        for (j, ratio) in [0.99, 0.999, 0.9999, 1.0001, 1.001, 1.01]
            .into_iter()
            .enumerate()
        {
            compare(
                &format!("dose{j}"),
                Setup {
                    dose: s.dose * ratio,
                    ..s
                },
                &mut t,
            );
            compare(
                &format!("tap{j}"),
                Setup {
                    tap: s.tap * ratio,
                    ..s
                },
                &mut t,
            );
        }
        for (j, gap) in [
            None,
            Some((0.012, 0.002)),
            Some((0.145, 0.002)),
            Some((0.33, 0.002)),
        ]
        .into_iter()
        .enumerate()
        {
            compare(&format!("road{j}"), Setup { gap, ..s }, &mut t);
        }
    }
    for (name, rows) in [
        ("duet", t.strokes),
        ("duet_controls", t.controls),
        ("duet_light", t.light),
        ("duet_site", t.site),
    ] {
        let cols = rows.lines().next().unwrap().split(',').count();
        assert!(rows.len() < 1_400_000 && rows.lines().all(|r| r.split(',').count() == cols));
        fs::write(dir.join(format!("{name}.csv")), rows).unwrap();
    }
}
