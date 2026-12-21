//! Two Spindrift worlds under the same flash: every load connected (32 jobs)
//! and every load disconnected for that one contact (0 jobs).
//!
//! This crate contains no physics. Every state change is a call into the
//! unmodified `aether-spindrift` library: `Sheet::new`, `Sheet::illuminate`
//! and `Sheet::transport`. Those two calls are exactly what `Sheet::step`
//! runs in order, so stopping between them shows the solver's own state after
//! the contact and before the flight. The preparation is the `weak` case of
//! `witness()` in `research/aether-spindrift/examples/soundings/first.rs`:
//! 32 sites, one dose everywhere, speed 1/2, thermal capture, one amplitude-2
//! flash on every site at contact 0.
//!
//! What leaves this crate is a flat list of 64-bit words: integers as they
//! are and every `f64` as its raw bit pattern. Nothing is rounded.
use aether_spindrift::{Beam, Capture, Law, Sheet, DOSE, H, RESOLUTION};
use std::cell::RefCell;

pub const SITES: usize = 32;
pub const AMPLITUDE: f64 = 2.;
/// The archived record runs through contact 80.
pub const LAST_CONTACT: usize = 80;
/// Prepared state, then two frames (after contact, after transport) per step.
pub const FRAMES: usize = 1 + 2 * (LAST_CONTACT + 1);

pub const PREPARED: u64 = 0;
pub const AFTER_CONTACT: u64 = 1;
pub const AFTER_TRANSPORT: u64 = 2;

/// Words before the two world blocks.
pub const HEADER: usize = 6;
/// Words at the start of each world block, before the per-site records.
pub const WORLD_HEADER: usize = 11;
/// Words per site, and per quarter-site flight cell.
pub const SITE_WORDS: usize = 6;
pub const CELL_WORDS: usize = 2;
pub const WORLD_WORDS: usize =
    WORLD_HEADER + SITE_WORDS * SITES + CELL_WORDS * RESOLUTION * SITES;
pub const FRAME_WORDS: usize = HEADER + 2 * WORLD_WORDS;

fn law() -> Law {
    Law {
        hops: 2,
        capture: Capture::Mix(0.),
        ..Law::default()
    }
}

/// Same helper as `flash` in the archived trial.
fn flash(a: f64) -> Beam {
    Beam::new(H * a.abs(), a < 0.)
}

/// One world plus the laboratory's counters. The counters live outside the
/// sheet, as in the archived trial, and never enter the comparison.
pub struct World {
    pub sheet: Sheet,
    pub jobs: u64,
    paid_now: [bool; SITES],
    landed_now: [u64; SITES],
    input_now: f64,
}

impl World {
    fn new() -> Self {
        Self {
            sheet: Sheet::new(SITES, law(), DOSE),
            jobs: 0,
            paid_now: [false; SITES],
            landed_now: [0; SITES],
            input_now: 0.,
        }
    }

    /// Contact `t`. `connected` is the only thing that differs between worlds.
    fn contact(&mut self, t: usize, connected: bool) {
        let front = |_: usize| (if t == 0 { flash(AMPLITUDE) } else { Beam::OFF }, connected);
        self.paid_now = [false; SITES];
        self.landed_now = [0; SITES];
        self.input_now = 0.;
        let (paid, jobs, input) = (&mut self.paid_now, &mut self.jobs, &mut self.input_now);
        self.sheet.illuminate(front, |i, e| {
            *input += front(i).0.ray.energy();
            paid[i] = e.paid();
            *jobs += u64::from(e.paid());
        });
    }

    fn transport(&mut self) {
        let landed = &mut self.landed_now;
        self.sheet.transport(|i, k| landed[i] = k.amount);
    }

    /// FNV-1a over the derived `Debug` text of the whole `Sheet`: the law,
    /// every site and every flight cell. Rust prints each `f64` in shortest
    /// round-trip form, so two sheets hash alike only if every number agrees.
    pub fn hash(&self) -> u64 {
        fnv1a(format!("{:?}", self.sheet).as_bytes())
    }

    fn write(&self, out: &mut Vec<u64>) {
        let s = self.sheet.state();
        out.extend([
            self.jobs,
            self.paid_now.iter().filter(|&&p| p).count() as u64,
            self.landed_now.iter().sum(),
            self.input_now.to_bits(),
            self.hash(),
            s.loose,
            s.flying,
            s.motion.to_bits(),
            s.kinetic.to_bits(),
            s.heat.to_bits(),
            s.momentum.to_bits(),
        ]);
        for (i, site) in self.sheet.sites.iter().enumerate() {
            out.extend([
                site.motion.right.to_bits(),
                site.motion.left.to_bits(),
                site.loose,
                site.heat.to_bits(),
                u64::from(self.paid_now[i]),
                self.landed_now[i],
            ]);
        }
        for cell in &self.sheet.stream {
            out.extend([cell.right, cell.left]);
        }
    }
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

pub struct Pair {
    /// Loads connected at contact 0.
    pub paid: World,
    /// Loads disconnected at contact 0 only.
    pub idle: World,
    pub frame: usize,
}

impl Default for Pair {
    fn default() -> Self {
        Self::new()
    }
}

impl Pair {
    pub fn new() -> Self {
        Self {
            paid: World::new(),
            idle: World::new(),
            frame: 0,
        }
    }

    pub fn contact(&self) -> usize {
        self.frame.saturating_sub(1) / 2
    }

    pub fn phase(&self) -> u64 {
        match self.frame {
            0 => PREPARED,
            f if f % 2 == 1 => AFTER_CONTACT,
            _ => AFTER_TRANSPORT,
        }
    }

    /// Move one half-step. Returns false once the record is exhausted.
    pub fn advance(&mut self) -> bool {
        if self.frame + 1 >= FRAMES {
            return false;
        }
        self.frame += 1;
        if self.phase() == AFTER_CONTACT {
            let t = self.contact();
            self.paid.contact(t, true);
            self.idle.contact(t, t > 0);
        } else {
            self.paid.transport();
            self.idle.transport();
        }
        true
    }

    /// `Sheet`'s derived `PartialEq`, the comparison behind `state_equal`
    /// in the archived record.
    pub fn state_equal(&self) -> bool {
        self.paid.sheet == self.idle.sheet
    }

    pub fn words(&self) -> Vec<u64> {
        let mut out = Vec::with_capacity(FRAME_WORDS);
        out.extend([
            self.frame as u64,
            self.contact() as u64,
            self.phase(),
            u64::from(self.state_equal()),
            u64::from(self.paid.hash() == self.idle.hash()),
            SITES as u64,
        ]);
        self.paid.write(&mut out);
        self.idle.write(&mut out);
        assert_eq!(out.len(), FRAME_WORDS);
        out
    }
}

thread_local! {
    static PAIR: RefCell<Pair> = RefCell::new(Pair::new());
    static FRAME: RefCell<Vec<u64>> = RefCell::new(Pair::new().words());
}

fn publish() {
    let words = PAIR.with(|p| p.borrow().words());
    FRAME.with(|f| *f.borrow_mut() = words);
}

/// Exports for the page. `#[no_mangle]` is the only linker-level attribute
/// here; there are no `unsafe` blocks.
#[no_mangle]
pub extern "C" fn viz_reset() {
    PAIR.with(|p| *p.borrow_mut() = Pair::new());
    publish();
}

/// Returns 1 if a half-step was taken and 0 at the end of the record.
#[no_mangle]
pub extern "C" fn viz_advance() -> u32 {
    let moved = PAIR.with(|p| p.borrow_mut().advance());
    publish();
    u32::from(moved)
}

#[no_mangle]
pub extern "C" fn viz_frame_ptr() -> *const u64 {
    FRAME.with(|f| f.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn viz_frame_words() -> u32 {
    FRAME_WORDS as u32
}

#[no_mangle]
pub extern "C" fn viz_frames() -> u32 {
    FRAMES as u32
}
