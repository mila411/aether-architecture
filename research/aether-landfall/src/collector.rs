//! Fixed optics upstream of a gas with no selected receiver.
//! Every unused outlet has an energy cost and can be put back.
use crate::{
    energy,
    optics::{split, spread, START},
    NORMAL,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feed {
    Collect,
    Apart,
    Misroute,
    LoseBranch,
    LoseTurn,
    Side,
    All,
}

impl Feed {
    pub const CASES: [Self; 7] = [
        Self::Collect,
        Self::Apart,
        Self::Misroute,
        Self::LoseBranch,
        Self::LoseTurn,
        Self::Side,
        Self::All,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Collect => "collect",
            Self::Apart => "apart",
            Self::Misroute => "misroute",
            Self::LoseBranch => "branch",
            Self::LoseTurn => "lost",
            Self::Side => "side",
            Self::All => "all",
        }
    }
}

pub struct Collection {
    pub input: f64,
    pub first: f64,
    pub report: f64,
    pub captured: f64,
    pub admitted: Vec<f64>,
    pub outside: Vec<f64>,
}

/// For a complete old turn the collector uses one fan, three independent
/// two-level dispersions and four final overlaps. No sign is tested.
pub fn collect(sign: f64, price: f64, feed: Feed) -> Collection {
    assert!(sign.abs() == 1.);
    let law = NORMAL.with_report(price);
    let mut held = 0.;
    let (mut fan, side, input, first, report) = if feed == Feed::Apart {
        let a = sign * (4. - price).sqrt() / 2.;
        let beams = [-a, a, a, a];
        let weak = [-sign * 0.25; 3];
        (beams, weak, energy(&beams) + energy(&weak), 0., 0.)
    } else {
        let original = law.meet(START.map(|x| x * sign));
        let [u, a, b, c] = original.light();
        let through = if feed == Feed::LoseTurn {
            held += u * u;
            0.
        } else {
            u
        };
        let fan = law.meet(split(through));
        assert_eq!(fan.work(), 0.);
        (
            fan.light(),
            [a, b, c],
            energy(&START),
            original.0[0].work,
            original.0[0].report,
        )
    };
    if feed == Feed::LoseBranch {
        held += fan[1] * fan[1];
        fan[1] = 0.;
    }
    let [back, a, b, c] = fan;
    let mut outside = vec![back];
    let mut groups = [[0.; 4]; 4];
    for (branch, v) in [a, b, c].into_iter().enumerate() {
        let mut rows = spread(law, v);
        if feed == Feed::Misroute && branch == 0 {
            rows[0].swap(0, 1);
        }
        for (i, row) in rows.into_iter().enumerate() {
            for (j, x) in row.into_iter().enumerate() {
                if i == j {
                    groups[i][branch] = x;
                } else {
                    outside.push(x);
                }
            }
        }
    }
    let mut admitted = Vec::new();
    for x in groups {
        let e = law.meet(x);
        assert_eq!(e.work(), 0.);
        let [a, b, c, port] = e.light();
        outside.extend([a, b, c]);
        admitted.push(port);
    }
    if matches!(feed, Feed::Side | Feed::All) {
        admitted.extend(side);
    } else {
        outside.extend(side);
    }
    if feed == Feed::All {
        admitted.append(&mut outside);
    }
    Collection {
        input,
        first,
        report,
        captured: held,
        admitted,
        outside,
    }
}
