use super::*;

fn trial(p: Plan, case: &str, track: bool, remove: i32) {
    let mut s = p.sheet();
    let mut record = Record::new(p.length());
    let mut account = Account::default();
    let end = p.range + p.lag + 12;
    let (mut total, mut duration, mut largest, mut spread) = (0., 0, 0f64, 0f64);
    for t in 0..=end {
        if remove != 0 && t == p.range / 2 + p.lag / 2 {
            let e = s.energy();
            for m in &mut s.field {
                if remove > 0 {
                    m.right = 0.;
                } else {
                    m.left = 0.;
                }
            }
            account.dump += e - s.energy();
        }
        let v = View::inspect(&s);
        record.observe(&s, v, t, p.lag);
        if record.birth.is_some() {
            total += v.total;
            largest = largest.max(v.total);
            duration += usize::from(v.open > 0);
        }
        if t > p.lag {
            spread = spread.max(v.support);
        }
        if track {
            let n = p.length();
            let target = if p.ring { 0 } else { n / 2 };
            let m = s.field[target];
            let actual = s.clone().tick(|_| Beam::new(H, false)).transmitted;
            println!(
                "{case},{t},{},{},{},{},{},{},{},{},{},{},{},{actual},{},{},{},{},{},{}",
                v.open,
                v.pieces,
                v.total,
                v.peak,
                v.energy,
                v.support,
                v.overlap,
                m.right,
                m.left,
                p.air.transmission(m),
                record.dark,
                account.bill.input,
                account.bill.returned,
                account.bill.transmitted,
                account.bill.heat,
                account.bill.escaped,
                account.peak
            );
        }
        if t < end {
            account.step(&mut s, |i| p.light(t, i));
        }
    }
    if !track {
        let b = record.birth.unwrap_or_default();
        let l = account.bill;
        println!("{case},{},{},{},{},{},{},{},{},{},{remove},{},{},{},{},{},{},{},{total},{duration},{largest},{spread},{},{},{},{},{},{},{},{}",
        p.range,p.width,p.lag,p.amp,p.left,p.right,p.air.spread,p.air.yield_speed,u8::from(p.air.drift),
        record.old.iter().filter(|x|**x).count(),b.contact,b.gap,b.distance,b.size,b.pieces,b.power,
        l.input,l.returned,l.transmitted,l.heat,l.escaped,account.dump,s.energy(),account.peak);
    }
}

pub fn pulse() {
    println!("case,t,sites,pieces,through,peak,stored,support,overlap,right,left,center,closed,probed,dose,reflected,passed,heat,escaped,error");
    for (name, p) in [
        ("ring", Plan::plain(true, true)),
        ("open", Plan::plain(false, true)),
        ("same", Plan::plain(false, false)),
        (
            "reverse",
            Plan {
                right: -1,
                ..Plan::plain(false, false)
            },
        ),
    ] {
        trial(p, name, true, 0);
    }
}

const HEAD:&str="case,range,width,lag,amplitude,first,second,spread,yield,drift,cut,old,birth,blackout,distance,sites,pieces,initial,sum,duration,peak,support,dose,reflected,passed,heat,escaped,dump,stored,error";
pub fn births() {
    println!("{HEAD}");
    for (name, p) in [
        ("ring", Plan::plain(true, true)),
        ("open", Plan::plain(false, true)),
        ("line", Plan::plain(false, false)),
    ] {
        for left in [1, -1] {
            for right in [1, -1] {
                if p.one && right < 0 {
                    continue;
                }
                let v = Plan { left, right, ..p };
                for remove in [0, -1, 1] {
                    trial(v, name, false, remove);
                }
                for drift in [false, true] {
                    let air = Medium {
                        drift,
                        spread: if drift { 0. } else { p.air.spread },
                        ..p.air
                    };
                    trial(Plan { air, ..v }, name, false, 0);
                }
            }
        }
    }
}
