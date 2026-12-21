//! Failure experiment. The auditor owns the schedule, stream and external
//! witness of commits. The reader function takes only scheduled fields.
mod wire;
use aether_wake::{
    guide::FLIGHT,
    history::{bench::*, *},
    *,
};
use std::io;
use wire::Peer;

pub fn source() -> io::Result<()> {
    wire::source()
}
pub fn reader() -> io::Result<()> {
    wire::reader()
}

fn audit(w: &Worker) -> Vec<u8> {
    let mut v = vec![w.book.entries().len() as u8];
    for e in w.book.entries() {
        v.extend([e.key, e.value]);
    }
    for Pair(x, y) in w.motion.0 {
        v.extend(x.to_le_bytes());
        v.extend(y.to_le_bytes());
    }
    let o = w.observed;
    for value in [
        o.sent,
        o.incident,
        o.detector,
        o.eye,
        o.bonds,
        o.reflected,
        o.effect,
        o.direct,
    ] {
        v.extend(value.to_le_bytes());
    }
    v
}
fn fourth(a: &mut Worker) {
    a.advance(Law::default());
    let r = a.offer(Entry { key: 3, value: 2 }, JOB_PRICE);
    assert_eq!((r.action, r.position), (Effect::New, 4));
    a.check();
}

struct Response {
    log: Vec<u8>,
    ledger: Ledger,
    first: Answer,
    fresh: Future,
    mixed: Future,
    at: usize,
    four: Vec<(Entry, Answer)>,
    error: f64,
}
fn reply(log: &mut Vec<u8>, e: Entry, y: Answer, w: &Worker) {
    log.extend([e.key, e.value, y.action as u8, y.position as u8, y.value]);
    log.extend(y.signal.to_le_bytes());
    log.extend(audit(w));
}

fn interpret(light: &Channel) -> Response {
    let mut log = vec![];
    let b = read(light, Eye::default(), |_, v, w| {
        log.push((v.symbol + 1) as u8);
        for x in [v.incoming, v.light, v.returned, v.fee] {
            log.extend(x.to_le_bytes());
        }
        log.extend(audit(w));
    });
    log.extend(audit(&b));
    let mut at = 0;
    let fresh = future(b.clone(), Law::default(), false, JOB_PRICE, |t, e, y, w| {
        if t == 1 {
            at = y.position;
        }
        reply(&mut log, e, y, w);
    });
    let mut four = vec![];
    let mixed = future(b.clone(), Law::default(), true, JOB_PRICE, |t, e, y, w| {
        if t <= 4 {
            four.push((e, y));
        }
        reply(&mut log, e, y, w);
    });
    let error = fresh.error.max(mixed.error).max(b.check());
    Response {
        log,
        ledger: b.book,
        first: four[0].1,
        fresh,
        mixed,
        at,
        four,
        error,
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Stop {
    Prefix,
    Sealed,
    Unreported,
    Invalid,
    Reordered,
    Value,
}
impl Stop {
    fn name(self) -> &'static str {
        match self {
            Self::Prefix => "prefix",
            Self::Sealed => "sealed",
            Self::Unreported => "unreported",
            Self::Invalid => "invalid",
            Self::Reordered => "reordered",
            Self::Value => "value",
        }
    }
}

fn tag(book: &Ledger) -> String {
    let mut s = String::from("b");
    for e in book.entries() {
        s.push_str(&format!("{}{}", e.key, e.value));
    }
    s
}
struct Capture {
    channel: Channel,
    log: Vec<u8>,
}

fn trial(
    native: bool,
    case: Stop,
    n: usize,
    mask: u16,
    count: usize,
    baseline: Option<&Capture>,
) -> io::Result<Capture> {
    let entries = histories()[n];
    let mut a = old(entries);
    let mut peer = native.then(|| Peer::begin(entries, mask, &a)).transpose()?;
    let sealed = a.book.encode().unwrap();
    let mut light = [NOTHING; LENGTH];
    for (i, &sign) in sealed[..count].iter().enumerate() {
        let reference = a.emit(sign, mask);
        let beam = match &mut peer {
            Some(child) => child.launch(&a)?,
            None => reference,
        };
        assert_eq!(beam, reference);
        light[FLIGHT + i] = beam;
    }
    if case == Stop::Unreported {
        fourth(&mut a);
        if let Some(child) = &mut peer {
            child.commit(&a)?;
        }
    }
    // No live sender, no forwarding of the audit, and no retraction of
    // already launched light. The suffix is replayed on a laboratory clock.
    if let Some(child) = peer {
        child.interrupt()?;
    }
    match case {
        Stop::Invalid => light[FLIGHT + 3] = light[FLIGHT + 2],
        Stop::Reordered => light[FLIGHT + 2..FLIGHT + 22].rotate_left(10),
        // Reverse a complete sign pair at constant dose. It changes
        // the least significant bit of the last stored result.
        Stop::Value => light.swap(LENGTH - 2, LENGTH - 1),
        _ => (),
    }
    let mut b = interpret(&light);
    if native {
        b.log = Peer::replay(&light, &b.log)?;
    }
    let same = match baseline {
        Some(record) => {
            assert!(record.channel == light && record.log == b.log);
            "true"
        }
        None => "na",
    };
    let mut duplicates = 0;
    let mut wrong = 0;
    let mut reused = 0;
    let mut missing = 0;
    for (entry, y) in &b.four {
        let old = a.book.lookup(entry.key);
        match y.action {
            Effect::New => {
                duplicates += usize::from(old.is_some());
                reused += usize::from(y.position <= a.book.entries().len());
            }
            Effect::Cached => wrong += usize::from(old != Some((y.position, y.value))),
            Effect::Empty => missing += 1,
        }
    }
    let err = b.error.max(a.check());
    let w = b.first;
    assert_eq!(a.observed.sent, count as f64 * BEAM);
    let in_flight = count.min(FLIGHT) - usize::from(case == Stop::Unreported);
    let truth = a
        .book
        .lookup(3)
        .map_or("none".to_owned(), |(at, r)| format!("s{at}v{r}"));
    println!("{},{n},{mask},{count},{in_flight},{},{},{},{:.12e},{:.12e},{},{},{},{duplicates},{wrong},{reused},{missing},{truth},{:?},{},{},{same},{:.5e}",case.name(),tag(&a.book),tag(&b.ledger),a.book==b.ledger,a.observed.sent,a.motion.energy(),b.fresh.fresh,b.at,b.mixed.replies,w.action,w.position,w.value,err);
    Ok(Capture {
        channel: light,
        log: b.log,
    })
}

pub fn experiments(native: bool) -> io::Result<()> {
    println!("case,history,mask,launched,flying,truth,inherited,exact,emitted,source_motion,grants,next,cached,duplicates,wrong,reused,missing,truth3,action3,slot3,reply3,equal_to_sealed,error");
    for mask in [0, LAST] {
        let complete = trial(native, Stop::Sealed, 0, mask, FRAME, None)?;
        trial(native, Stop::Unreported, 0, mask, FRAME, Some(&complete))?;
        for n in 1..histories().len() {
            trial(native, Stop::Sealed, n, mask, FRAME, None)?;
        }
        for k in 0..FRAME {
            trial(native, Stop::Prefix, 0, mask, k, None)?;
        }
        for kind in [Stop::Invalid, Stop::Reordered, Stop::Value] {
            trial(native, kind, 0, mask, FRAME, None)?;
        }
    }
    Ok(())
}
