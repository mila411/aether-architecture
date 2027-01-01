//! Observe a hiatus and a new carrier on disjoint supports. The signs
//! do not enter the rule for choosing a destination.
use crate::{
    lab::{advance, distance, Balance, First, Screen, READ},
    recoil::Source,
    Line, Motion,
};
pub const GAP: usize = READ / 2;
pub const FAR: usize = 3;
pub const AFTER: usize = 48 * READ;

#[derive(Clone, Copy, Default, Debug)]
pub struct Later {
    pub loose: Option<usize>,
    pub collapse: Option<usize>,
    pub quiet: Option<usize>,
    pub first: Option<First>,
    pub far: Option<First>,
}
#[derive(Default, Clone, Copy, Debug)]
struct Gap(usize);
impl Gap {
    fn next(&mut self, quiet: bool) -> bool {
        if quiet {
            self.0 += 1
        } else {
            self.0 = 0
        }
        self.0 == GAP + 1
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Next {
    pub t: usize,
    pub i: usize,
    pub a: i8,
    pub b: i8,
    pub near: f64,
    pub ties: usize,
}
/// Earliest common site satisfying the requested hold, independent
/// of the signs that a later reader might like.
pub fn common<const L: usize>(
    a: &Screen<L>,
    b: &Screen<L>,
    from: usize,
    t: usize,
    span: usize,
) -> Option<Next> {
    let mut result = None;
    let mut ties = 0;
    for (j, (p, q)) in a.spot.iter().zip(&b.spot).enumerate() {
        if distance::<L>(from, j) >= FAR && p.keeps(span) && q.keeps(span) {
            ties += 1;
            result = Some(Next {
                t,
                i: j,
                a: p.side,
                b: q.side,
                near: p.reserve.min(q.reserve),
                ties,
            });
        }
    }
    if ties >= 2 {
        Some(Next {
            t,
            i: 0,
            a: 0,
            b: 0,
            near: 0.,
            ties,
        })
    } else {
        result
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Pair {
    pub quiet: Option<usize>,
    pub gap_bound: f64,
    pub other_collapse: Option<usize>,
    pub own: Option<First>,
    pub other: Option<First>,
    pub meet: [Option<Next>; 3],
    pub past: usize,
    pub inception: bool,
    pub error: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Result {
    pub later: Later,
    pub pair: Option<Pair>,
    pub energy_error: f64,
}
fn arrival<const L: usize>(board: &Screen<L>, t: usize, from: usize, span: usize) -> Option<First> {
    let mut c = *board;
    for i in 0..L {
        if distance::<L>(from, i) < FAR {
            c.spot[i].fresh = false;
        }
    }
    c.arrival(t, span)
}
/// Trace the alternative backwards without any control. How long
/// had it already occupied that side, and had a place been absent?
fn past<const L: usize>(m: &Motion, mut w: Line<L>, f: First, sub: usize) -> (usize, bool) {
    w.reverse();
    let mut held = 0;
    let mut fresh = false;
    for k in 1..=f.t {
        advance(m, &mut w, sub);
        let Some(d) = w.bend(f.i).shape() else {
            fresh = true;
            break;
        };
        if d.side == -f.side && held + 1 == k {
            held = k;
        }
    }
    (held, fresh)
}
pub fn trace<const L: usize>(s: Source<L>, speed: f64, rate: usize, end: usize) -> Result {
    let f = s.first;
    assert!(f.ties == 1 && rate.is_multiple_of(READ));
    let (m, sub) = (Motion::new(speed, rate).unwrap(), rate / READ);
    let mut a = s.state;
    let mut b = a.partner(f.i);
    let mut ba = Balance::new(&a);
    let mut bb = b.map(|z| Balance::new(&z));
    let mut r = Result::default();
    if let Some(z) = b {
        let (numer, seen) = past(&m, z, f, sub);
        let diff = (a.energy() - z.energy()).abs();
        assert!(diff < 1e-10);
        r.pair = Some(Pair {
            past: numer,
            inception: seen,
            error: diff,
            ..Pair::default()
        });
    }
    let mut sa = Screen::default();
    let mut sb = Screen::default();
    let (mut solo, mut both) = (Gap::default(), Gap::default());
    let mut alpha = f64::INFINITY;
    for t in 0..=end {
        if t > 0 {
            advance(&m, &mut a, sub);
            if let Some(x) = &mut b {
                advance(&m, x, sub);
            }
        }
        ba.check(&a, 0.);
        sa.read(t, &a);
        let spot = sa.spot[f.i];
        if spot.side != f.side {
            r.later.loose.get_or_insert(t);
        }
        if !spot.two {
            r.later.collapse.get_or_insert(t);
        }
        if r.later.quiet.is_none() && solo.next(sa.count == 0) {
            r.later.quiet = Some(t);
        }
        if r.later.quiet.is_some() {
            if r.later.first.is_none() {
                r.later.first = sa.arrival(t, READ);
            }
            if r.later.far.is_none() {
                r.later.far = arrival(&sa, t, f.i, READ);
            }
        }
        if let (Some(y), Some(p), Some(bal)) = (&b, &mut r.pair, &mut bb) {
            bal.check(y, 0.);
            sb.read(t, y);
            if !sb.spot[f.i].two {
                p.other_collapse.get_or_insert(t);
            }
            if p.quiet.is_none() {
                if sa.count + sb.count == 0 {
                    alpha = alpha.min(sa.lower).min(sb.lower);
                } else {
                    alpha = f64::INFINITY;
                }
                if both.next(sa.count + sb.count == 0) {
                    p.quiet = Some(t);
                    p.gap_bound = alpha;
                }
            }
            if p.quiet.is_some() {
                if p.own.is_none() {
                    p.own = sa.arrival(t, READ);
                }
                if p.other.is_none() {
                    p.other = sb.arrival(t, READ);
                }
                for (v, span) in p.meet.iter_mut().zip([READ / 4, READ, READ * 2]) {
                    if v.is_none() {
                        *v = common(&sa, &sb, f.i, t, span);
                    }
                }
            }
        }
    }
    r.energy_error = ba.worst.max(bb.map_or(0., |v| v.worst));
    r
}
