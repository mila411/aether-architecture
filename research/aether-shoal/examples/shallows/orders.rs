use super::*;

#[derive(Default)]
struct Activity {
    prev: bool,
    pulses: usize,
    contacts: usize,
    pieces: usize,
    sum: f64,
    peak: f64,
    first: usize,
    last: usize,
    strongest: f64,
}
impl Activity {
    fn add(&mut self, t: usize, v: View) {
        if v.open > 0 {
            if self.first == 0 {
                self.first = t;
            }
            self.pulses += usize::from(!self.prev);
            self.last = t;
            self.contacts += 1;
        }
        self.prev = v.open > 0;
        self.pieces = self.pieces.max(v.pieces);
        self.sum += v.total;
        self.peak = self.peak.max(v.total);
        self.strongest = self.strongest.max(v.peak);
    }
}

// Match dose, duration and endpoints while changing the middle.
// Two wider separations keep the early writing and the later crossing apart.
fn words(a: &str, b: &str, p: Plan) {
    let mut s = p.sheet();
    let end = p.range + 3 * p.lag + 18;
    let mut old = Record::new(p.length());
    let mut account = Account::default();
    let mut late = Activity::default();
    let mut written = 0.;
    let mut local = 0.;
    let last = 3 * p.lag;
    let mid = p.length() / 2;
    let mut cross = 0.;
    for t in 0..=end {
        let v = View::inspect(&s);
        old.observe(&s, v, t, last);
        if t == last + 1 {
            written = v.energy;
        }
        if old.birth.is_some() {
            late.add(t, v);
            cross += s.air.transmission(s.field[mid]);
            let test = s.clone().tick(|_| Beam::new(H, false));
            assert!((test.transmitted - v.total).abs() < 1e-12);
        }
        if t < end {
            account.step(&mut s, |i| {
                if t > last || t % p.lag != 0 {
                    return Beam::OFF;
                }
                for (center, word) in [(mid - p.range, a), (mid + p.range, b)] {
                    if word != "none" && i.abs_diff(center) <= p.width / 2 {
                        return Beam::new(H * p.amp, word.as_bytes()[t / p.lag] == b'B');
                    }
                }
                Beam::OFF
            });
            if t == last {
                for j in [mid - p.range, mid + p.range] {
                    for i in j - 3..=j + 3 {
                        local += s.field[i].energy();
                    }
                }
            }
        }
    }
    let b0 = old.birth.unwrap_or_default();
    let l = account.bill;
    println!("{a},{b},{},{},{},{written},{local},{},{},{},{},{},{},{},{},{},{},{cross},{},{},{},{},{},{},{}",
        p.range,p.lag,p.air.spread,b0.contact,b0.gap,b0.distance,b0.pieces,late.pulses,late.contacts,late.pieces,late.sum,late.peak,late.strongest,
        l.input,l.returned,l.transmitted,l.heat,l.escaped,s.energy(),account.peak);
}
pub fn interiors() {
    println!("left,right,range,lag,spread,written,local,birth,blackout,distance,first_pieces,pulses,contacts,pieces,sum,peak,speed,center,dose,reflected,passed,heat,escaped,stored,error");
    let options = ["FFBB", "FBFB", "FBBF", "BFFB", "BFBF", "BBFF"];
    for (range, lag, spread) in [(48, 8, 0.125), (48, 8, 0.), (48, 4, 0.125), (64, 12, 0.125)] {
        let p = Plan {
            range,
            lag,
            air: Medium {
                spread,
                ..Medium::default()
            },
            ..Plan::plain(false, false)
        };
        for a in options {
            for b in options.into_iter().chain(["none"]) {
                words(a, b, p);
            }
        }
    }
}

fn mean(s: &Sheet) -> Motion {
    let n = s.field.len() as f64;
    Motion {
        right: s.field.iter().map(|m| m.right).sum::<f64>() / n,
        left: s.field.iter().map(|m| m.left).sum::<f64>() / n,
    }
}

fn bound(s: &Sheet) -> f64 {
    let sup = |f: fn(Motion) -> f64| {
        s.field
            .iter()
            .copied()
            .map(f)
            .map(f64::abs)
            .fold(0., f64::max)
    };
    sup(|m| m.left) + sup(|m| m.right)
}

fn replay(p: Plan, pause: usize, b: i32, edit: &str, trace: bool) {
    let mut s = p.sheet();
    let mut account = Account::default();
    let mut closed = 0;
    let mut record = Record::new(p.length());
    for t in 0..pause {
        let view = View::inspect(&s);
        // Keep the union of ALL earlier open sites, including returns
        // before the next pair. No post-preparation gap starts here.
        record.observe(&s, view, t, pause);
        if t > p.lag && view.open == 0 {
            closed += 1;
        } else {
            closed = 0;
        }
        account.step(&mut s, |i| p.light(t, i));
    }
    let before = s.energy();
    let avg = mean(&s);
    let limit = bound(&s);
    let available = View::inspect(&s).total;
    let n = p.length();
    let seat = s.field[n / 2 - 3..=n / 2 + 3]
        .iter()
        .map(|m| m.energy())
        .sum::<f64>();
    for (i, m) in s.field.iter_mut().enumerate() {
        match edit {
            "remove_seat" if i.abs_diff(n / 2) <= 3 => *m = Motion::default(),
            "centered" => {
                m.left -= avg.left;
                m.right -= avg.right;
            }
            "mean" => *m = avg,
            "empty" => *m = Motion::default(),
            _ => (),
        }
    }
    let lost = before - s.energy();
    let current = Plan { left: b, ..p };
    let mut post = Activity::default();
    let mut all = Activity::default();
    let mut centre = 0.;
    let mut transfer = 0.;
    let mut before_second = s.clone();
    for t in 0..=52 {
        let v = View::inspect(&s);
        record.observe(&s, v, t, p.lag);
        if record.birth.is_some() {
            post.add(t, v);
        }
        if t >= 12 {
            all.add(t, v);
            centre += s.air.transmission(s.field[n / 2]);
            transfer += before_second
                .clone()
                .tick(|_| Beam::new(H, false))
                .transmitted;
        }
        if trace {
            println!(
                "{},{b},{pause},{t},{},{},{},{},{},{},{},{}",
                p.left,
                v.open,
                v.pieces,
                v.total,
                v.energy,
                v.peak,
                s.air.transmission(s.field[0]),
                s.air.transmission(s.field[n / 2]),
                View::inspect(&before_second).total
            );
        }
        if t < 52 {
            account.step(&mut s, |i| current.light(t, i));
            before_second.dark();
        }
    }
    if !trace {
        let l = account.bill;
        let birth = record.birth.unwrap_or_default();
        let name = if p.ring { "ring" } else { "open" };
        println!("{name},{},{b},{pause},{edit},{closed},{available},{before},{seat},{},{limit},{lost},{},{},{},{},{},{},{},{},{},{centre},{transfer},{},{},{},{},{},{},{}",
            p.left,avg.speed(),birth.contact,birth.gap,birth.distance,post.pulses,post.pieces,post.sum,all.pulses,all.sum,all.peak,l.input,l.returned,l.transmitted,l.heat,l.escaped,s.energy(),account.peak);
    }
}
pub fn serial() {
    println!("edge,first,second,pause,edit,closed,available,before,seat,mean,limit,lost,birth,blackout,distance,pulses,pieces,sum,full_pulses,full,peak,seat_total,alone,dose,reflected,passed,heat,escaped,stored,error");
    for ring in [true, false] {
        for left in [1, -1] {
            for b in [1, -1] {
                let p = Plan {
                    left,
                    ..Plan::plain(ring, true)
                };
                for t in [
                    12, 14, 16, 20, 24, 28, 29, 32, 36, 40, 44, 48, 56, 60, 64, 68, 69, 72, 80, 96,
                    128, 160, 256, 320, 512, 1033, 4096, 8192,
                ] {
                    replay(p, t, b, "none", false);
                    if [20, 69, 160, 1033, 8192].contains(&t) {
                        for edit in ["remove_seat", "empty", "centered", "mean"] {
                            replay(p, t, b, edit, false);
                        }
                    }
                }
            }
        }
    }
}
pub fn second() {
    println!("first,second,pause,t,sites,pieces,through,stored,peak,opposite,seat,alone");
    for b in [1, -1] {
        for pause in [20, 69, 1033, 8192] {
            replay(Plan::plain(true, true), pause, b, "none", true);
        }
    }
}

// After a long rest only the constant mode survives on the standard
// ring. Test its predicted amplitude and its ability to alter a fresh pair.
fn response(mut s: Sheet, b: i32) -> f64 {
    let p = Plan {
        left: b,
        ..Plan::plain(s.edge == Boundary::Ring, true)
    };
    let mut total = 0.;
    for t in 0..=52 {
        if t >= 12 {
            total += s.clone().tick(|_| Beam::new(H, false)).transmitted;
        }
        if t < 52 {
            s.tick(|i| p.light(t, i));
        }
    }
    total
}
fn contrast(s: &Sheet) -> f64 {
    response(s.clone(), 1) - response(s.clone(), -1)
}
pub fn residue() {
    println!("edge,first,t,mean,predicted,leftover,uniform_energy,stored,peak,limit,through,contrast,uniform,centered,erased,heat,escaped,error");
    for ring in [true, false] {
        for left in [1, -1] {
            let p = Plan {
                left,
                ..Plan::plain(ring, true)
            };
            let mut s = p.sheet();
            let mut a = Account::default();
            let name = if ring { "ring" } else { "open" };
            let horizon = if ring { 32768 } else { 512 };
            let mut predicted = 0.;
            let mut baseline = 0.;
            for t in 0..=horizon {
                if t == 8 {
                    let n = p.length();
                    let sum = s.field[n / 2 - 3..=n / 2 + 3]
                        .iter()
                        .map(|m| m.speed())
                        .sum::<f64>();
                    assert_eq!(View::inspect(&s).open, 0);
                    predicted = -(16. / 17.) * p.air.pressure * sum / n as f64;
                }
                if t == 9 {
                    baseline = s.energy();
                    a = Account::default();
                }
                if matches!(
                    t,
                    9 | 12
                        | 20
                        | 29
                        | 36
                        | 63
                        | 69
                        | 128
                        | 160
                        | 256
                        | 512
                        | 1033
                        | 2048
                        | 4096
                        | 8192
                        | 16384
                        | 32768
                ) {
                    let avg = mean(&s);
                    let mut flat = s.clone();
                    let mut centered = s.clone();
                    let mut erased = s.clone();
                    for m in &mut centered.field {
                        m.right -= avg.right;
                        m.left -= avg.left;
                    }
                    flat.field.fill(avg);
                    erased.field.fill(Motion::default());
                    let view = View::inspect(&s);
                    let error = (baseline - view.energy - a.bill.spent()).abs();
                    if ring {
                        assert!((avg.speed() - predicted).abs() < 1e-14);
                    }
                    println!("{name},{left},{t},{},{predicted},{},{},{},{},{},{},{},{},{},{},{},{},{error}",
                        avg.speed(),centered.energy(),flat.energy(),s.energy(),view.peak,bound(&s),view.total,
                        contrast(&s),contrast(&flat),contrast(&centered),contrast(&erased),a.bill.heat,a.bill.escaped);
                }
                if t < horizon {
                    a.step(&mut s, |i| p.light(t, i));
                }
            }
        }
    }
}
