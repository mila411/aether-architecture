#![forbid(unsafe_code)]
//! Test fixtures and retrospective measurements. No trace enters the field.
use aether_foam::*;

const N: usize = 321;
const C: usize = N / 2;

fn flash(a: f64) -> Beam {
    Beam::new(H * a.abs(), a < 0.)
}
fn inverse(speed: f64) -> f64 {
    let p = Material::default().pressure;
    (speed / (2. * p - speed * p * p)).sqrt()
}
fn bit(b: bool) -> u8 {
    u8::from(b)
}

struct Record {
    ledger: Ledger,
    error: f64,
    quiet: usize,
    ever: Vec<bool>,
    actions: usize,
    removed: f64,
}
#[derive(Clone, Copy, Default)]
struct Frame {
    active: usize,
    fresh: usize,
    paid: usize,
    gap: usize,
    first: usize,
    last: usize,
    possible: f64,
    peak: usize,
    l: Ledger,
}
impl Record {
    fn new(n: usize) -> Self {
        Self {
            ledger: Ledger::default(),
            error: 0.,
            quiet: 0,
            ever: vec![false; n],
            actions: 0,
            removed: 0.,
        }
    }
    fn step(
        &mut self,
        s: &mut Water,
        source: impl FnMut(usize) -> (Beam, bool),
        mut tap: impl FnMut(usize, Event),
    ) -> Frame {
        let initial = s.energy();
        let mut frame = Frame {
            gap: self.quiet,
            ..Frame::default()
        };
        frame.l = s.step(source, |i, y| {
            tap(i, y);
            if y.active {
                if frame.active == 0 {
                    frame.first = i;
                }
                frame.last = i;
                frame.active += 1;
                frame.fresh += usize::from(!self.ever[i]);
                self.ever[i] = true;
            }
            if y.offer > frame.possible {
                frame.possible = y.offer;
                frame.peak = i;
            }
            frame.paid += usize::from(y.paid());
        });
        if frame.active == 0 {
            self.quiet += 1;
        } else {
            self.quiet = 0;
        }
        let l = frame.l;
        self.actions += frame.paid;
        self.ledger.add(l);
        let energy = s.energy();
        assert!(energy.is_finite() && l.spent().is_finite());
        self.error = self
            .error
            .max((initial + l.input - l.spent() - energy).abs());
        frame
    }
}

#[path = "breakers/arrival.rs"]
mod arrival;
#[path = "breakers/initial.rs"]
mod initial;
#[path = "breakers/meeting.rs"]
mod meeting;
#[path = "breakers/recoil.rs"]
mod recoil;
#[path = "breakers/shore.rs"]
mod shore;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("pulses") => initial::pulses(),
        Some("ring") => initial::ring(),
        Some("histories") => arrival::histories(),
        Some("timing") => arrival::timing(),
        Some("meeting") => meeting::meeting(),
        Some("margins") => meeting::margins(),
        Some("engines") => recoil::engines(),
        Some("gain") => recoil::gain(),
        Some("inquiry") => recoil::inquiry(),
        Some("shoal") => shore::shoal(),
        Some("atlas") => shore::atlas(),
        Some("lattice") => meeting::lattice(),
        Some("fragments") => arrival::fragments(),
        Some("background") => arrival::background(),
        _ => {
            eprintln!("give a table stem from docs/foam");
            std::process::exit(2)
        }
    }
}
