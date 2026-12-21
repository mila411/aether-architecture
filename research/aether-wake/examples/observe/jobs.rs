use aether_wake::{
    history::{bench::*, *},
    *,
};

const CASES: [&str; 14] = [
    "flat",
    "notch",
    "striped",
    "dark",
    "empty",
    "blind",
    "blind_notch",
    "severed",
    "linear",
    "invalid",
    "reordered",
    "late",
    "no_write",
    "small",
];
fn print_book(book: &Ledger) -> String {
    let mut s = String::from("b");
    for e in book.entries() {
        s.push_str(&format!("{}{}", e.key, e.value));
    }
    s
}

/// Same-energy controls include an illegal pair and an entire alternative
/// ordered record. Neither the code nor the application certifies truth.
fn trial(name: &str, row: [Entry; 3]) -> (Worker, Worker, Channel, Eye) {
    let mut src = old(row);
    let mut eye = Eye::default();
    let mut shape = 0;
    match name {
        "notch" | "blind_notch" | "linear" | "severed" | "small" => shape = LAST,
        "striped" => shape = 0xaaa,
        _ => (),
    }
    match name {
        "linear" => eye.law = Law::linear(),
        "dark" | "blind" | "blind_notch" => eye.enabled = false,
        "severed" => eye.coupling = 0.,
        "small" => eye.coupling = 2f64.powi(-30),
        _ => (),
    }
    let mut origin = src.clone();
    let mut channel = broadcast(&mut src, shape, FRAME);
    match name {
        "dark" | "empty" => channel.fill(NOTHING),
        "invalid" => channel[guide::FLIGHT + 3] = channel[guide::FLIGHT + 2],
        "reordered" => {
            let start = guide::FLIGHT + 2;
            for k in 0..10 {
                channel.swap(start + k, start + k + 10);
            }
        }
        "late" => {
            channel.copy_within(..LENGTH - 1, 1);
            channel[0] = NOTHING;
        }
        "no_write" => {
            channel.fill(NOTHING);
            for _ in 0..FRAME {
                origin.advance(Law::default());
            }
            src = origin;
        }
        _ => (),
    }
    (old(row), src, channel, eye)
}

pub fn ledger(trace: bool) {
    if trace {
        println!("case,t,stage,x0,x11,read,price_port,bonds,reflected,motion,common,delivered,detector,eye,effects,ordinal,error");
    } else {
        println!("case,history,old,inherited,exact,written,delivered,readings,tx_cost,tx_motion,tx_future,rx_start,reflected,detector,eye,rx_bonds,rx_motion,rx_common,new,first,last,returns,future_bonds,future_paid,left,replies,duplicates,wrong,missing,slot4,error");
    }
    for (n, row) in histories().into_iter().enumerate() {
        if trace && n > 0 {
            break;
        }
        for name in CASES {
            let (start, sender, light, eye) = trial(name, row);
            let (mut read_count, mut worst) = (0, 0f64);
            let b = read(&light, eye, |t, y, w| {
                if y.symbol != 0 {
                    read_count += 1;
                }
                worst = worst.max(w.check());
                if trace {
                    let o = w.observed;
                    let front = light[t - 1];
                    println!("{name},{t},read,{},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},0,0,{:.5e}",front[0],front[N-1],y.symbol,y.fee,y.light,y.returned,w.motion.energy(),w.motion.common(),o.incident,o.detector,o.eye,w.check());
                }
            });
            let mut effects = 0.;
            let mut previous = b.observed.bonds;
            let mut slot = 0;
            let fresh = future(b.clone(), eye.law, false, JOB_PRICE, |t, _, ans, w| {
                if t == 1 {
                    slot = ans.position;
                }
                let o = w.observed;
                let delta = o.bonds - previous;
                previous = o.bonds;
                worst = worst.max(w.check());
                effects = o.effect;
                if trace {
                    println!("{name},{},job,0,0,0,{:.12e},{delta:.12e},0,{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{effects:.12e},{},{:.5e}",t+LENGTH,ans.signal,w.motion.energy(),w.motion.common(),o.incident,o.detector,o.eye,ans.position,w.check());
                }
            });
            if trace {
                continue;
            }
            let (mut duplicates, mut wrong, mut missing) = (0, 0, 0);
            let mixed = future(b.clone(), eye.law, true, JOB_PRICE, |t, x, y, _| {
                if t > 4 {
                    return;
                }
                let record = start.book.lookup(x.key);
                match y.action {
                    Effect::New => duplicates += usize::from(record.is_some()),
                    Effect::Cached => wrong += usize::from(record != Some((y.position, y.value))),
                    Effect::Empty => missing += 1,
                }
            });
            let o = b.observed;
            let tx_left = sender.motion.energy();
            let writ = sender.observed.sent;
            let spent = sender.observed.direct - start.observed.direct + writ;
            worst = worst.max(sender.check()).max(mixed.error).max(fresh.error);
            let tx = future(sender, Law::default(), false, JOB_PRICE, |_, _, _, _| {});
            let pre = Worker::new();
            let bond = o.bonds - pre.observed.bonds;
            print!("{name},{n},{},{},{},{writ:.12e},{:.12e},{read_count},{spent:.12e},{tx_left:.12e},{},{:.12e},{:.12e},{:.12e},{:.12e},{bond:.12e},{:.12e},{:.12e}",print_book(&start.book),print_book(&b.book),start.book==b.book,o.incident,tx.fresh,pre.motion.energy(),o.reflected,o.detector,o.eye,b.motion.energy(),b.motion.common());
            println!(",{},{},{},{},{:.12e},{effects:.12e},{:.12e},{},{duplicates},{wrong},{missing},{slot},{worst:.5e}",fresh.fresh,fresh.first,fresh.last,fresh.returns,fresh.light,fresh.end,mixed.replies);
        }
    }
}
pub fn inherit() {
    ledger(false)
}
pub fn exposure() {
    ledger(true)
}
