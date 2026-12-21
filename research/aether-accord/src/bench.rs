//! Only this bench sees the flight lengths, peer lifetime and schedule.
use crate::{service::*, *};
use aether_vigil::{
    circulation::ROUTE,
    lab::packet,
    optics::{Cavity, TOLL},
    returning::{bytes, shine, Link, CROSS, DELAY},
};

pub const COUNT: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Peer {
    Dead,
    Live,
    Exit,
    Pause,
    Resume,
}
impl Peer {
    pub const ALL: [Self; 5] = [
        Self::Dead,
        Self::Live,
        Self::Exit,
        Self::Pause,
        Self::Resume,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Dead => "dead",
            Self::Live => "live",
            Self::Exit => "exit",
            Self::Pause => "pause",
            Self::Resume => "resume",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub mode: Mode,
    pub peer: Peer,
    pub gap: usize,
    pub scale: f64,
    pub flight: usize,
    pub history: f64,
}
impl Trial {
    pub fn new(mode: Mode, peer: Peer, scale: f64) -> Self {
        Self {
            mode,
            peer,
            gap: 4,
            scale,
            flight: ROUTE,
            history: 0.,
        }
    }
}

#[derive(Debug)]
pub struct Event {
    pub j: usize,
    pub k: usize,
    pub alive: bool,
    pub prompt: Ray,
    pub foreign: Ray,
    pub mouth: Ray,
    pub returned: Ray,
    pub reference: Ray,
    pub load: Ray,
    pub sent: Ray,
    pub outside: f64,
    pub inside: f64,
}
impl Event {
    pub fn effect(&self) -> bool {
        self.load.energy() >= TOLL
    }
    pub fn direct(&self) -> bool {
        (self.prompt + self.foreign).energy() / 16. >= TOLL
    }
}

#[derive(Default)]
pub struct Record {
    pub events: Vec<Event>,
    pub audit: Vec<u8>,
    pub input: f64,
    pub exit: f64,
    pub remaining: f64,
    pub error: f64,
}
impl Record {
    pub fn actions(&self) -> Vec<u8> {
        self.events.iter().map(|e| e.effect() as u8).collect()
    }
    pub fn mismatch(&self, other: &Self) -> Option<usize> {
        let width = 32 * (1 + WIDTH);
        assert_eq!(self.audit.len(), other.audit.len());
        self.audit
            .chunks_exact(width)
            .zip(other.audit.chunks_exact(width))
            .position(|(a, b)| a != b)
            .map(|i| i + 1)
    }
    fn book(&mut self, drive: f64, spent: f64, remaining: f64) {
        let total = self.remaining + drive;
        let error = (total - spent - remaining).abs() / total.max(1.);
        assert!(error < 2e-13, "unpaid step {error:e}");
        self.input += drive;
        self.exit += spent;
        self.remaining = remaining;
        self.error = self.error.max(error);
    }
}

pub fn run(t: Trial, link: &mut impl Link) -> Record {
    repeat(t, link, COUNT, COUNT)
}

/// A longer sequence of A's original prompt. B keeps its original history.
pub fn repeat(t: Trial, link: &mut impl Link, period: usize, length: usize) -> Record {
    assert!(period > t.gap && length >= COUNT);
    let mut a = Receiver::new(t.mode);
    let mut b = Witness::default();
    let mut outer = Section::default();
    let mut home = Guide::new(t.flight);
    let mut across = Guide::new(CROSS);
    let mut waiting = Cavity::default();
    let mut rec = Record::default();
    let (mut alive, mut k) = (true, 0);
    for j in 1..=length {
        let mut drive = 0.;
        let mut spent = 0.;
        let parked =
            k == DELAY + 8 && (t.peer == Peer::Pause || (t.peer == Peer::Resume && j <= k + 37));
        if alive && !parked {
            k += 1;
            let mut lamp = packet(k, DELAY + 1, t.gap, H, V) * (4. * t.scale);
            drive += lamp.energy();
            for _ in 0..4 {
                let (to_b, lost) = DARK.mix(lamp, 0.5);
                lamp = to_b;
                spent += lost.energy();
            }
            let frame = link.b(lamp, shine(&mut b, lamp));
            spent += frame[1].energy() + frame[3].energy() + waiting.enter(frame[0]).energy();
            if (t.peer == Peer::Dead && k == 2) || (t.peer == Peer::Exit && k == DELAY + 8) {
                link.stop_b();
                alive = false;
                spent += b.motion.energy();
                b = Witness::default();
            }
        }
        let active = length == COUNT || j <= length - COUNT;
        let prompt = if active {
            packet(1 + (j - 1) % period, 1, t.gap, H, V) * (4. * t.scale)
        } else {
            DARK
        };
        drive += prompt.energy();
        let foreign = across.advance(waiting.drain());
        let (fresh, loss) = prompt.mix(foreign, 0.5);
        spent += loss.energy();
        let echo = home.exit();
        let (returned, cost) = if j == 1 && t.history > 0. {
            // Additional side illumination in a bench control.
            assert!(t.mode != Mode::Straight);
            let front = V * t.history;
            drive += front.energy();
            let p = outer.pass(echo, front);
            (p.through, p.loss())
        } else {
            t.mode.transmit(&mut outer, echo)
        };
        let (mouth, waste) = returned.mix(fresh, 0.5);
        spent += waste.energy() + cost;
        let frame = link.a(mouth, a.contact(mouth).to_vec());
        assert_eq!(frame.len(), WIDTH);
        rec.audit.extend_from_slice(&bytes(&[mouth]));
        rec.audit.extend_from_slice(&bytes(&frame));
        // The launched report was divided. Energy in the two motions and
        // in-flight fields is still available. q has no potential.
        for i in [1, 2, 4, 6, 9, 10, 11] {
            spent += frame[i].energy();
        }
        spent += frame[15].1 .0;
        home.advance(frame[0]);
        let still = a.energy()
            + b.motion.energy()
            + outer.energy()
            + home.energy()
            + across.energy()
            + waiting.0.energy();
        rec.book(drive, spent, still);
        rec.events.push(Event {
            j,
            k,
            alive,
            prompt,
            foreign,
            mouth,
            returned,
            reference: frame[3],
            load: frame[2],
            sent: frame[0],
            outside: outer.q,
            inside: frame[15].0 .0,
        });
    }
    rec
}

pub const HEADER:&str="mode,peer,scale,gap,flight,history,contacts,b_contacts,exited,actions,unsupported,missed,after_exit,with_peer,delivered,acted,peak_gap,final_gap,bytes,first_vs_dead,first_vs_exit,flags_vs_dead,flags_vs_exit,input,exit,remaining,error";
pub fn print(t: Trial, r: &Record, dead: &Record, cut: &Record) {
    let mut unsupported = 0;
    let mut missed = 0;
    let mut after = 0;
    let mut with_peer = 0;
    let (mut sent, mut acted, mut maxgap) = (0., 0., 0f64);
    for e in &r.events {
        unsupported += (e.effect() && e.prompt == DARK && e.foreign == DARK) as usize;
        missed += (!e.effect() && e.direct() && e.prompt == DARK) as usize;
        after += (!e.alive && e.effect() && e.prompt == DARK) as usize;
        with_peer += (e.effect() && e.foreign != DARK) as usize;
        sent += e.foreign.energy();
        if e.effect() {
            acted += e.load.energy();
        }
        maxgap = maxgap.max((e.inside - e.outside).abs());
    }
    let last = r.events.last().unwrap();
    let actions = r.actions();
    let changes = |other: &Record| {
        actions
            .iter()
            .zip(other.actions())
            .filter(|(a, b)| **a != *b)
            .count()
    };
    let first = |other: &Record| r.mismatch(other).map(|n| n.to_string()).unwrap_or_default();
    println!("{},{},{},{},{},{},{},{},{},{},{unsupported},{missed},{after},{with_peer},{sent},{acted},{maxgap},{},{},{},{},{},{},{},{},{},{}",
        t.mode.name(),t.peer.name(),t.scale,t.gap,t.flight,t.history,r.events.len(),last.k,(!last.alive)as u8,actions.iter().map(|&x|x as usize).sum::<usize>(),last.outside-last.inside,
        r.audit.len(),first(dead),first(cut),changes(dead),changes(cut),r.input,r.exit,r.remaining,r.error);
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_vigil::returning::Local;
    #[test]
    fn charged_guide_moves_before_the_dim_copy() {
        let run_mode = |m| run(Trial::new(m, Peer::Dead, 8.), &mut Local);
        let early = run_mode(Mode::Early);
        let late = run_mode(Mode::Late);
        assert!(early.events.iter().any(|e| e.inside != e.outside));
        assert!(late.events.iter().all(|e| e.inside == e.outside));
        assert!(late
            .events
            .iter()
            .all(|e| e.prompt != DARK || e.load == DARK));
    }
    #[test]
    fn a_dead_process_and_a_stalled_one_leave_the_same_prefix() {
        for mode in Mode::ALL {
            let f = |p| run(Trial::new(mode, p, 4.), &mut Local);
            let dead = f(Peer::Exit);
            assert_eq!(dead.mismatch(&f(Peer::Pause)), None);
            assert_eq!(dead.mismatch(&f(Peer::Resume)), Some(59));
        }
    }
}
