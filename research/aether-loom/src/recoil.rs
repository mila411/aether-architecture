//! Compare the same occupied place with and without the axial force
//! attributable to its curvature. All state forks occur on the bench.
use crate::{
    lab::{advance, Balance, First, Ring, Screen, END, READ},
    Line, Motion, Relief,
};

#[derive(Clone, Copy, Debug)]
pub struct Source<const L: usize> {
    pub first: First,
    pub state: Line<L>,
    pub initial: usize,
    pub others: usize,
}
/// The first new record, including the multiplicity of any tie.
/// A survey that ends without a record returns None.
pub fn source<const L: usize>(
    mut w: Line<L>,
    speed: f64,
    rate: usize,
    span: usize,
    end: usize,
) -> Option<Source<L>> {
    let m = Motion::new(speed, rate).unwrap();
    let mut board = Screen::default();
    let initial = w.places();
    assert!(rate.is_multiple_of(READ));
    for t in 0..=end {
        if t > 0 {
            advance(&m, &mut w, rate / READ)
        }
        board.read(t, &w);
        if let Some(first) = board.arrival(t, span) {
            return Some(Source {
                first,
                state: w,
                initial,
                others: board.count - first.ties,
            });
        }
    }
    None
}
pub fn first(seed: u64, speed: f64, rate: usize) -> Option<Source<16>> {
    source(Ring::thermal(seed, 1.), speed, rate, READ, END)
}
#[derive(Default, Debug, Clone, Copy)]
pub struct Life {
    pub loose: Option<usize>,
    pub collapse: Option<usize>,
    pub flat: Option<usize>,
    pub bill: f64,
    pub cost: f64,
    pub at_loss: f64,
    pub err: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Frame<const L: usize> {
    pub at: usize,
    pub w: Line<L>,
    pub life: Life,
    pub reserve: f64,
    pub side: i8,
}
/// Observe every integration tick for up to 'units'. A laboratory can
/// remove part or all of the excess pressure, for a finite time.
pub fn follow<const L: usize>(
    s: Source<L>,
    speed: f64,
    rate: usize,
    relief: f64,
    limit: usize,
    units: usize,
    mut emit: impl FnMut(Frame<L>),
) -> Life {
    let m = Motion::new(speed, rate).unwrap();
    let i = s.first.i;
    let start = s.first.side;
    assert_eq!(s.first.ties, 1);
    let mut w = s.state;
    let mut b = Balance::new(&w);
    let mut f = Life::default();
    for k in 0..=rate * units {
        if k > 0 {
            if k <= limit && relief > 0. {
                let r = m.measure(
                    &mut w,
                    Some(Relief {
                        at: i,
                        fraction: relief,
                    }),
                );
                f.bill += r.labour;
                f.cost += r.labour.max(0.);
            } else {
                m.step(&mut w)
            }
        }
        b.check(&w, f.bill);
        let u = w.bend(i);
        let shape = u.shape();
        let side = shape.map_or(0, |v| v.side);
        if side != start {
            f.loose.get_or_insert(k);
        }
        if shape.is_none() && f.collapse.is_none() {
            f.collapse = Some(k);
            f.at_loss = f.bill;
        }
        if u.a >= 0. {
            f.flat.get_or_insert(k);
        }
        f.err = b.worst;
        emit(Frame {
            at: k,
            w,
            life: f,
            reserve: shape.map_or(0., |v| v.reserve),
            side,
        });
    }
    f
}
