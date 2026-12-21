//! History bench. The source and recipient are separate calls with an
//! optical array between them. The harness supplies a calendar and proposals.
use super::*;
use crate::guide::FLIGHT;
pub const LENGTH: usize = FRAME + FLIGHT;
pub const LAST: u16 = 1 << (N - 1);
pub type Channel = [Front; LENGTH];

pub fn histories() -> Vec<[Entry; 3]> {
    let mut rows = Vec::new();
    for i in 0..4u8 {
        for j in 0..4u8 {
            for k in 0..4u8 {
                if i == j || i == k || j == k {
                    continue;
                }
                for offset in [0, 3] {
                    rows.push([i, j, k].map(|key| Entry {
                        key,
                        value: (5 * key + offset + 1) & 7,
                    }));
                }
            }
        }
    }
    rows
}

pub fn old(values: [Entry; 3]) -> Worker {
    let mut a = Worker::new();
    for input in values {
        a.advance(Law::default());
        assert!(a.offer(input, JOB_PRICE).action == Effect::New);
    }
    a.check();
    a
}

pub fn broadcast(sender: &mut Worker, mask: u16, count: usize) -> Channel {
    assert!(count <= FRAME);
    let sealed = sender.book.encode().unwrap();
    let mut light = [NOTHING; LENGTH];
    for (j, &symbol) in sealed[..count].iter().enumerate() {
        light[j + FLIGHT] = sender.emit(symbol, mask);
    }
    sender.check();
    light
}

pub fn read(light: &Channel, eye: Eye, trace: impl FnMut(usize, Reading, &Worker)) -> Worker {
    read_into(Worker::new(), light, eye, trace)
}

pub fn read_into(
    mut b: Worker,
    light: &Channel,
    eye: Eye,
    mut trace: impl FnMut(usize, Reading, &Worker),
) -> Worker {
    assert!(b.book.entries().is_empty());
    let mut buffer = [0; FRAME];
    for (i, x) in light.iter().enumerate() {
        let y = b.receive(*x, i >= FLIGHT, eye);
        if i >= FLIGHT {
            buffer[i - FLIGHT] = y.symbol;
        }
        trace(i + 1, y, &b);
    }
    if let Some(inherited) = Ledger::read(buffer) {
        b.book = inherited;
    }
    b.check();
    b
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Future {
    pub fresh: usize,
    pub replies: usize,
    pub first: usize,
    pub last: usize,
    pub idle: usize,
    pub returns: usize,
    pub light: f64,
    pub end: f64,
    pub error: f64,
}

/// Each suffix gets a fresh copy. Offers continue even after silence.
pub fn future(
    mut worker: Worker,
    law: Law,
    mixed: bool,
    price: f64,
    mut trace: impl FnMut(usize, Entry, Answer, &Worker),
) -> Future {
    let mut ret = Future::default();
    for j in 0..FUTURE {
        ret.light += worker.advance(law);
        let key = if mixed && j < 4 {
            [3, 0, 1, 2][j]
        } else {
            (4 + j) as u8
        };
        let entry = Entry { key, value: 6 };
        let reply = worker.offer(entry, price);
        match reply.action {
            Effect::Empty => ret.idle += 1,
            Effect::New => ret.fresh += 1,
            Effect::Cached => ret.replies += 1,
        }
        if reply.action != Effect::Empty {
            if ret.first == 0 {
                ret.first = j + 1;
            } else if ret.last < j {
                ret.returns += 1;
            }
            ret.last = j + 1;
        }
        trace(j + 1, entry, reply, &worker);
    }
    ret.end = worker.motion.energy();
    ret.error = worker.check();
    ret
}
