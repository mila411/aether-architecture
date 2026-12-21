//! A two-commit control. No decoding of a packet and no later access
//! to detector samples. Only the returned ring can affect the next stage.
use super::{bench::*, *};
use crate::guide::FLIGHT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Early,
    Late,
    Even,
    Uneven,
}

impl Order {
    pub fn name(self) -> &'static str {
        match self {
            Self::Early => "early",
            Self::Late => "late",
            Self::Even => "both_even",
            Self::Uneven => "both_uneven",
        }
    }
    fn launch(self, source: &mut Worker, seq: usize) -> Front {
        let key = if self == Self::Early {
            1 - seq as u8
        } else {
            seq as u8
        };
        // The modulator advances the medium exactly once on each launch.
        let r = source.offer(Entry { key, value: 4 }, JOB_PRICE);
        if r.action != Effect::New {
            return NOTHING;
        }
        let active = match self {
            Self::Even => false,
            Self::Uneven => true,
            _ => source.book.entries()[r.position - 1].key == 1,
        };
        source.emit(1, if active { LAST } else { 0 })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub law: Law,
    pub age: usize,
    pub orientation: f64,
    pub cold: bool,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            law: Law::default(),
            age: AGE,
            orientation: 0.,
            cold: false,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Earlier {
    pub incident: f64,
    pub emitted: f64,
    pub reflected: f64,
    pub detector: f64,
    pub first: usize,
    pub start: f64,
    pub error: f64,
}

/// The first and second light have a separation of gap contacts. The
/// laboratory still supplies the shape modulator and guide duration.
pub fn transmit(order: Order, gap: usize, config: Setup) -> (Line, Earlier) {
    assert!((1..=48).contains(&gap));
    let mut source = Worker::new();
    let mut receiver = Worker::new();
    let price = receiver.motion.energy() * 0.001;
    let mut medium = if config.cold {
        Line::still()
    } else {
        crate::lab::stripe::<N>(1e-4)
    };
    for _ in 0..config.age {
        medium.step(Law::default());
    }
    for z in &mut medium.0 {
        *z = z.turn(config.orientation);
    }
    let start = medium.energy();
    receiver.motion = medium;
    receiver.observed = Observed::default();
    let mut first = 0;
    let first_ray = order.launch(&mut source, 0);
    let mut second = NOTHING;
    for t in 0..=FLIGHT + gap {
        if t == gap {
            second = order.launch(&mut source, 1);
        } else if t > 0 {
            source.advance(Law::default());
        }
        let input = if t == FLIGHT {
            first_ray
        } else if t == FLIGHT + gap {
            second
        } else {
            NOTHING
        };
        let q = receiver.receive(
            input,
            false,
            Eye {
                law: config.law,
                enabled: false,
                ..Eye::default()
            },
        );
        if first == 0 && q.light >= price {
            first = t + 1;
        }
    }
    let o = receiver.observed;
    assert_eq!(source.book.entries().len(), 2);
    assert_eq!(source.observed.sent, 2. * BEAM);
    assert_eq!(source.observed.sent, o.incident);
    assert!(receiver.book.entries().is_empty() && o.eye == 0.);
    let error = (start + o.incident - o.removed() - receiver.motion.energy())
        .abs()
        .max(source.check());
    assert!(error < 1e-9);
    (
        receiver.motion,
        Earlier {
            incident: o.incident,
            emitted: o.bonds,
            reflected: o.reflected,
            detector: o.detector,
            first,
            start,
            error,
        },
    )
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Witness {
    pub first: usize,
    pub peak16: f64,
    pub grants: usize,
    pub through128: usize,
    pub bonds: f64,
    pub attempts: f64,
    pub left: f64,
    pub error: f64,
}

/// Sell common motion on the same trajectory that the observer watches.
/// No saved flash time or permission is fed back into the material.
pub fn joint(mut line: Line, delay: usize, gate: f64) -> Witness {
    assert!(delay <= 16 && gate > 0.);
    let initial = line.energy();
    let mut w = Witness::default();
    for t in 1..=FUTURE + delay {
        let out = line.step(Law::default()).energy();
        w.bonds += out;
        if t <= 16 {
            w.peak16 = w.peak16.max(out);
        }
        if w.first == 0 && out >= gate {
            w.first = t;
        }
        if t > delay {
            let (signal, spent) = plate(&mut line, JOB_TAP);
            w.attempts += spent;
            if signal >= JOB_PRICE {
                w.grants += 1;
                w.through128 += usize::from(t <= FUTURE);
            }
        }
        w.left = line.energy();
        w.error = w.error.max((initial - w.left - w.bonds - w.attempts).abs());
    }
    assert!(w.error < 1e-9);
    w
}

pub fn service(mut motion: Line, law: Law) -> usize {
    let mut accepted = 0;
    for _ in 0..FUTURE {
        motion.step(law);
        if plate(&mut motion, JOB_TAP).0 >= JOB_PRICE {
            accepted += 1;
        }
    }
    accepted
}
