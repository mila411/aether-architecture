//! A shutter at each phase. No global intensity, remote trigger, inferred
//! answer, centroid or list of maxima can open a shutter. Grouping the
//! deposits into laboratory ports is a subsequent diagnostic.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Protocol {
    Once,
    Blind,
    Train,
    Bright,
    Ask,
    Reply,
}
impl Protocol {
    pub fn name(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Blind => "blind",
            Self::Train => "train",
            Self::Bright => "bright",
            Self::Ask => "ask",
            Self::Reply => "reply",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Action {
    pub side: &'static str,
    pub fraction: f64,
    pub protocol: Protocol,
}

impl Action {
    pub const fn both(fraction: f64) -> Self {
        Self {
            side: "both",
            fraction,
            protocol: Protocol::Once,
        }
    }
    pub const fn repeat(fraction: f64, protocol: Protocol) -> Self {
        Self {
            protocol,
            ..Self::both(fraction)
        }
    }
}

pub(super) type Bands = [f64; 3];
pub(super) type Pair = [Bands; 2];

pub(super) fn gate(x: f64) -> f64 {
    (2. * (x - GATE)).clamp(0., 1.)
}

pub(super) fn receipts(taken: &[f64]) -> Pair {
    let mut pair = Pair::default();
    let n = taken.len();
    for (i, &amount) in taken.iter().enumerate() {
        let z = angle(i, n).abs() / PI;
        let weights = [(1. - z).powi(2), 2. * z * (1. - z), z * z];
        let axis = i == 0 || i * 2 == n;
        for (j, bands) in pair.iter_mut().enumerate() {
            let part = if axis {
                0.5
            } else if usize::from(2 * i < n) == j {
                1.
            } else {
                0.
            };
            for (x, w) in bands.iter_mut().zip(weights) {
                *x += w * part * amount / n as f64;
            }
        }
    }
    pair
}

pub(super) fn mask(cells: &[Cell], action: Action, previous: Option<&[f64]>) -> Vec<f64> {
    let n = cells.len();
    cells
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let enabled = match action.side {
                "both" => true,
                "a" => 2 * i > n,
                "b" => i > 0 && 2 * i < n,
                _ => false,
            };
            if !enabled
                || (action.protocol == Protocol::Ask && previous.is_some_and(|p| p[i] < 0.125))
            {
                return 0.;
            }
            let basis = if action.protocol == Protocol::Bright {
                c.intensity()
            } else {
                c.density()
            };
            gate(basis) * action.fraction
        })
        .collect()
}

#[derive(Clone, Default)]
pub(super) struct Detector {
    pub reads: usize,
    pub sites: usize,
    pub gross: f64,
    pub emitted: f64,
    pub first: Pair,
    pub last: Vec<f64>,
}

impl Detector {
    /// Call once per frame, after evolution. Arrival at the copy is the
    /// first exposure. Later openings never use a future observation.
    pub fn act(&mut self, run: &mut Run, action: Action) -> Result {
        let age = run.frame.checked_sub(READ).ok_or("early intervention")?;
        let n = run.sea.law().cells;
        if age == 5 && action.protocol == Protocol::Reply {
            let fractions: Vec<_> = self
                .last
                .iter()
                .map(|&x| if x >= 0.125 { 0.5 } else { 0. })
                .collect();
            let initial = run.sea.budget().stored;
            run.sea.release(&fractions)?;
            self.emitted = initial - run.sea.budget().stored;
            return run.audit.check(run.sea.budget());
        }
        let train = matches!(
            action.protocol,
            Protocol::Train | Protocol::Bright | Protocol::Ask
        );
        if age != 0 && (!train || age > 35 || !age.is_multiple_of(5)) {
            return Ok(());
        }
        let old = if age == 0 {
            None
        } else {
            Some(self.last.as_slice())
        };
        let fractions = mask(run.sea.cells(), action, old);
        let taken = run.sea.absorb(&fractions)?;
        let paid = taken.iter().sum::<f64>() / n as f64;
        self.gross += paid;
        self.reads += usize::from(paid > 0.);
        self.sites += taken.iter().filter(|&&v| v > 0.).count();
        if action.protocol != Protocol::Blind {
            if age == 0 {
                self.first = receipts(&taken);
            }
            self.last = taken;
        }
        run.audit.check(run.sea.budget())
    }
}

/// A destructive diagnostic on a disposable continuation. Applying it to
/// the longitudinal trajectory would silently charge every plotted frame.
pub(super) fn probe(run: &Run) -> Result<Pair> {
    let mut copy = run.sea.clone();
    let fractions = mask(copy.cells(), Action::both(PROBE), None);
    let taken = copy.absorb(&fractions)?;
    Ok(receipts(&taken))
}
