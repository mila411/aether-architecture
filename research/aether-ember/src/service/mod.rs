//! A control plane may offer an opaque ticket. The right to spend it
//! comes from two independent local readers, never from the supervisor.
mod worker;
use aether_ember::{
    bench::Shutter,
    device::{disturbed_ring, matched, SPLIT},
    junction::Plate,
    transport::{Guide, Network, UNIT},
};
use worker::Station;

type Result<T> = std::result::Result<T, String>;
const STOP: u64 = 4096 * UNIT;
const HEAL: u64 = 6144 * UNIT;
const TICKETS: [(u64, u64); 4] = [(2048, 71), (4160, 19), (5632, 37), (8192, 13)];
const CASES: &[&str] = &[
    "death",
    "healthy",
    "shutter",
    "repair",
    "pause",
    "exchange",
    "forward",
    "tap",
    "both_taps",
    "all",
    "app",
    "unborn",
    "spent_a",
    "spent_b",
];

pub fn worker(args: &[String]) -> Result<()> {
    if args.len() != 3 {
        return Err("invalid worker options".into());
    }
    worker::serve(
        args[0].parse().map_err(|_| "unknown site")?,
        args[1].parse().map_err(|_| "invalid work")?,
        args[2].parse().map_err(|_| "invalid initial state")?,
    )
}

#[derive(PartialEq, Debug)]
struct Evidence {
    at: u64,
    incident: u64,
    plate: u64,
    reply: [u64; 9],
}

#[derive(PartialEq, Debug)]
struct Offer {
    at: u64,
    key: u64,
    primary: [bool; 2],
    backup: [bool; 2],
    seen: usize,
}

#[derive(PartialEq, Debug, Default)]
struct Record {
    readings: Vec<Evidence>,
    offers: Vec<Offer>,
    first_turn: u64,
    first_lit: u64,
    last_input: u64,
    removed: f64,
    error: f64,
}

fn shutter(name: &str, at: u64) -> Shutter {
    if name == "shutter" && at >= STOP {
        return Shutter::Outgoing;
    }
    if !(STOP..HEAL).contains(&at) {
        return Shutter::None;
    }
    match name {
        "repair" => Shutter::Outgoing,
        "exchange" => Shutter::Exchange,
        "forward" => Shutter::Forward,
        "tap" | "prior" => Shutter::Tap,
        "both_taps" => Shutter::BothTaps,
        "all" => Shutter::All,
        _ => Shutter::None,
    }
}

fn simulate(name: &str, native: bool, closed: bool) -> Result<Record> {
    let d = matched(64.);
    let mut a = Station::launch(0, if name == "spent_a" { 2.5 } else { 64. }, native, closed)?;
    let mut b = Station::launch(1, if name == "spent_b" { 1.5 } else { 64. }, native, closed)?;
    let mut feedback = if closed {
        Some((disturbed_ring(0.25)?, Guide::default()))
    } else {
        None
    };
    let field_stock =
        |pair: &(aether_undertone::apparatus::Ring, Guide)| pair.0.stored() + pair.1.stored();
    let initial = a.stock + b.stock + feedback.as_ref().map_or(0., field_stock);
    let mut net = Network::new(d.paces, d.flight, false)?;
    let mut plate = Plate::new([UNIT; 2])?;
    let mut record = Record::default();
    let mut dead = false;
    let mut app = true;
    let mut exports = 0.;
    let late = matches!(name, "prior" | "fresh");
    let longer = [
        (2048, 71),
        (5632, 37),
        (8192, 13),
        (69984, 97),
        (70064, 29),
        (71024, 41),
        (73728, 7),
    ];
    let tickets: &[(u64, u64)] = if late { &longer } else { &TICKETS };
    for &(time, key) in tickets {
        while net.next_end() <= time * UNIT {
            let at = net.next_end();
            if !dead
                && (name == "unborn" || name == "death" && at >= STOP || late && at >= 70000 * UNIT)
            {
                record.removed = a.stock;
                a.finish(true)?;
                dead = true;
            }
            let impaired = (STOP..HEAL).contains(&at);
            if name == "app" && app == impaired {
                app = !impaired;
                a.available(app)?;
            }
            net.contact::<String>(|c| {
                let x = c.receipt.light;
                exports += c.receipt.escaped;
                let y = if c.site == 0 {
                    let x = if let Some((_, path)) = &mut feedback {
                        let z = path.take(c.start, c.end)?;
                        let h = 1. / 32_f64;
                        let r = (1. - h * h).sqrt();
                        exports += z.escaped + (h * x - r * z.light).powi(2);
                        r * x + h * z.light
                    } else {
                        x
                    };
                    if dead || name == "pause" && impaired {
                        exports += x * x;
                        return Ok(0.);
                    }
                    a.step(x, 0.)?
                } else {
                    let j = plate.take(c.start, c.end)?;
                    if let Some((ring, path)) = &mut feedback {
                        let mut p = [0.; 3];
                        let y = j.bright * SPLIT / 3_f64.sqrt();
                        let bath = ring.step(&[y; 3], &mut p)?;
                        exports += j.escaped
                            + bath
                            + (1. - SPLIT * SPLIT) * j.bright.powi(2)
                            + p[1].powi(2)
                            + p[2].powi(2);
                        path.launch(c.end + 12 * UNIT, c.next + 12 * UNIT, p[0])?;
                    } else {
                        exports += j.bright * j.bright + j.escaped;
                    }
                    let r = b.step(x, j.dark)?;
                    record.readings.push(Evidence {
                        at: c.end,
                        incident: x.to_bits(),
                        plate: j.dark.to_bits(),
                        reply: r.bits(),
                    });
                    if r.flags & 1 != 0 && record.first_turn == 0 {
                        record.first_turn = at;
                    }
                    if r.flags & 2 != 0 && record.first_lit == 0 {
                        record.first_lit = at;
                    }
                    if x * x > 1e-7 {
                        record.last_input = at;
                    }
                    r
                };
                let [comm, tap] = shutter(name, c.end).fields(c.site);
                let t = d.transmission * comm;
                exports += y.exported
                    + (1. - t * t) * y.exchange.powi(2)
                    + (1. - tap * tap) * y.free.powi(2);
                plate.send(c, y.free * tap)?;
                Ok(t * y.exchange)
            })?;
        }
        let unavailable = dead || name == "pause" && (STOP..HEAL).contains(&(time * UNIT));
        let primary = if unavailable {
            [false; 2]
        } else {
            a.claim(key)?
        };
        let backup = b.claim(key)?;
        record.offers.push(Offer {
            at: time,
            key,
            primary,
            backup,
            seen: record.readings.len(),
        });
    }
    let rest = a.stock
        + b.stock
        + net.stored()
        + plate.stored()
        + record.removed
        + feedback.as_ref().map_or(0., field_stock);
    record.error = (initial - exports - rest).abs();
    if record.error > 1e-8 {
        return Err("unbalanced service trial".into());
    }
    if !dead {
        a.finish(false)?;
    }
    b.finish(false)?;
    Ok(record)
}

fn prefix(a: &Record, b: &Record) -> usize {
    a.readings
        .iter()
        .zip(&b.readings)
        .take_while(|(x, y)| x == y)
        .count()
}

fn report(name: &str, r: &Record, death: &Record, healthy: &Record) {
    let same = prefix(r, death);
    let normal = prefix(r, healthy);
    for o in &r.offers {
        let [a, p] = o.primary;
        let [b, q] = o.backup;
        let turns = u8::from(a) + u8::from(b);
        let glow = u8::from(p) + u8::from(q);
        assert_eq!(a, p);
        let d = same.min(o.seen);
        let h = normal.min(o.seen);
        let end = &r.readings[o.seen - 1];
        println!("{name},{},{},{a},{b},{q},{turns},{glow},{},{d},{h},{},{},{:.12e},{},{},{},{:.12e},{:.5e}",
            o.at,o.key,o.seen,end.at,end.reply[7],f64::from_bits(end.reply[2]),r.first_turn,r.first_lit,r.last_input,r.removed,r.error);
    }
}

fn sampled(name: &str, r: &Record) {
    for x in &r.readings {
        if x.at / UNIT % 32 != 0
            && !(4080..=4160).contains(&(x.at / UNIT))
            && !(6140..=6170).contains(&(x.at / UNIT))
        {
            continue;
        }
        let [_, y, load, glow, _, _, flags, quiet, _] = x.reply;
        println!(
            "{name},{},{:016x},{:016x},{y:016x},{glow:016x},{load:016x},{quiet},{},{}",
            x.at,
            x.incident,
            x.plate,
            flags & 1,
            flags >> 1
        );
    }
}

pub fn run(native: bool, trace: bool, closed: bool) -> Result<()> {
    let mut rows = vec![];
    for name in CASES {
        let observed = simulate(name, native, closed)?;
        if native && observed != simulate(name, false, closed)? {
            return Err(format!("process replay diverged in {name}"));
        }
        rows.push(observed);
    }
    if trace {
        println!("case,at,incident,dark,free,glow,load,quiet,turn,lit");
        for (name, r) in CASES.iter().zip(&rows) {
            sampled(name, r);
        }
    } else {
        println!("case,time,ticket,primary,backup_turn,backup_glow,turn_spends,glow_spends,contacts,death_prefix,healthy_prefix,at,quiet,load,first_turn,first_lit,last_peer,removed,error");
        for (name, r) in CASES.iter().zip(&rows) {
            report(name, r, &rows[0], &rows[1]);
        }
    }
    Ok(())
}

/// A matched input suffix after two different histories.
pub fn second(native: bool, closed: bool) -> Result<()> {
    let a = simulate("fresh", native, closed)?;
    let b = simulate("prior", native, closed)?;
    if native && (a != simulate("fresh", false, closed)? || b != simulate("prior", false, closed)?)
    {
        return Err("late death replay diverged".into());
    }
    if a.readings.len() != b.readings.len() {
        return Err("different exposure counts".into());
    }
    let mut last = 0;
    let mut same = 0;
    let mut differences = 0;
    let mut peak = 0_f64;
    let mut first = 0;

    println!("case,time,contacts,incident_differences,last_dark_difference,equal_suffix,reserve,load,primary,backup_turn,backup_glow,turn_spends,glow_spends,error,first_difference,max_difference,interval_max");
    let mut index = 0;
    for (x, y) in a.offers.iter().zip(&b.offers) {
        assert_eq!((x.seen, x.at), (y.seen, y.at));
        let mut interval_max = 0_f64;
        for i in index..x.seen {
            let l = &a.readings[i];
            let r = &b.readings[i];
            if l.at != r.at
                || (!closed && (l.incident != r.incident || l.reply[0..2] != r.reply[0..2]))
            {
                return Err("different primary or standby emitter".into());
            }
            if l.incident != r.incident {
                if first == 0 {
                    first = l.at;
                }
                differences += 1;
                let delta = (f64::from_bits(l.incident) - f64::from_bits(r.incident)).abs();
                peak = peak.max(delta);
                interval_max = interval_max.max(delta);
            }
            if l.plate != r.plate {
                last = l.at;
                same = 0;
            } else {
                same += 1;
            }
        }
        index = x.seen;
        for (n, r, q) in [("fresh", &a, x), ("prior", &b, y)] {
            let e = &r.readings[index - 1];
            let [u, v] = q.backup;
            let p = q.primary[0];
            let m = u8::from(p) + u8::from(u);
            let g = u8::from(p) + u8::from(v);
            println!(
                "{n},{},{index},{differences},{last},{same},{:.12e},{:.12e},{p},{u},{v},{m},{g},{:.5e},{first},{peak:.12e},{interval_max:.12e}",
                q.at,
                f64::from_bits(e.reply[8]),
                f64::from_bits(e.reply[2]),
                r.error
            );
        }
    }
    Ok(())
}
