use super::n;
use aether_knock::{
    aperture::ports,
    closed::{Episode, Ring},
    medium::{Law, Rotor},
};
use std::f64::consts::FRAC_PI_2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shift {
    Keep,
    Erase,
    Invert,
}
impl Shift {
    fn apply(self, r: &mut Ring, site: usize) -> f64 {
        let m = if site == 0 {
            r.origin()
        } else {
            r.rest()[site - 1]
        };
        let change = match self {
            Shift::Keep => return 0.,
            Shift::Erase => Rotor::default(),
            Shift::Invert => Rotor { q: -m.q, p: -m.p },
        };
        -r.replace(site, change)
    }
}
const OPS: [Shift; 3] = [Shift::Keep, Shift::Erase, Shift::Invert];
#[derive(Clone, Copy, Debug)]
enum Beam {
    None,
    Early,
    Late,
    All,
    At(usize),
}
impl Beam {
    fn collect(self, t: usize) -> bool {
        match self {
            Self::None => false,
            Self::Early => t < 27,
            Self::Late => t >= 27,
            Self::All => true,
            Self::At(u) => t == u,
        }
    }
}
fn header() {
    println!("x,sub,source,other,cut,entry_a,turn_a,end_a,entry_b,turn_b,end_b,prior_a,prior_b,removed_a,removed_b,light,first_in,first_out,first_up,entry,turn,end,peak,slots,q23,remaining,drift");
}
fn test(x: f64, subdivisions: u32, source: Shift, other: Shift, beam: Beam, trace: bool) {
    let l = Law {
        exposure: 0.125,
        subdivisions,
        ..Law::default()
    };
    let mut r = Ring::new(
        24,
        l,
        Rotor {
            q: FRAC_PI_2,
            p: -x,
        },
    );
    let mut baseline = r.clone();
    let start = r.energy();
    let [mut a, mut b, mut next] = [Episode::default(); 3];
    let mut cost = [0.; 3];
    let mut v = [0.; 2];
    let mut error = 0_f64;
    let mut first = [None; 3];
    let mut alive = 0;
    let mut first_turn = 0.;
    for t in 0..128 {
        let (sig, _) = r.step(false, |i, c| {
            if i == 0 {
                if t < 24 {
                    a.see(l, t, c)
                } else {
                    next.see(l, t, c)
                }
            }
            if i == 12 {
                b.see(l, t, c)
            }
        });
        let (base, _) = baseline.step(false, |_, _| {});
        if t == 22 {
            v[1] = l.energy(r.rest()[11]);
            cost[1] = other.apply(&mut r, 12);
        }
        if t == 23 {
            v[0] = l.energy(r.origin());
            cost[0] = source.apply(&mut r, 0);
        }
        if beam.collect(t) {
            cost[2] += r.take_departure(12);
        }
        if ports(sig.got) != ports(base.got) {
            first[0].get_or_insert(t);
        }
        if ports(sig.sent) != ports(base.sent) {
            first[1].get_or_insert(t);
        }
        if t >= 24 && l.energy(r.origin()) > 1. {
            first[2].get_or_insert(t);
            alive += 1;
        }
        if t == 23 {
            first_turn = r.origin().q;
        }
        let residual = r.energy() - start + cost.iter().sum::<f64>();
        error = error.max(residual.abs());
        if trace {
            let m = r.origin();
            let u = r.rest()[11];
            println!(
                "{source:?},{other:?},{t},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{residual}",
                m.q,
                m.p,
                l.energy(m),
                u.q,
                u.p,
                l.energy(u),
                sig.got.a,
                sig.got.b,
                sig.sent.a,
                sig.sent.b,
                r.flying(),
                r.energy(),
                cost[0],
                cost[1]
            );
        }
    }
    if !trace {
        let beam = match beam {
            Beam::At(t) => t.to_string(),
            _ => format!("{beam:?}"),
        };
        println!("{x},{subdivisions},{source:?},{other:?},{beam},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{alive},{},{},{error}",n(a.entry),n(a.complete),n(a.finish),n(b.entry),n(b.complete),n(b.finish),v[0],v[1],cost[0],cost[1],cost[2],n(first[0]),n(first[1]),n(first[2]),n(next.entry),n(next.complete),n(next.finish),next.longest,first_turn,r.energy());
    }
}
pub fn again() {
    header();
    for x in [1.98, 2., 2.02] {
        for sub in [1, 2, 4, 8, 16, 32] {
            for a in OPS {
                for b in OPS {
                    test(x, sub, a, b, Beam::None, false);
                }
            }
        }
    }
}
pub fn rays() {
    header();
    for b in [Beam::None, Beam::Early, Beam::Late, Beam::All]
        .into_iter()
        .chain((12..=47).map(Beam::At))
    {
        test(2., 4, Shift::Keep, Shift::Keep, b, false);
    }
}
pub fn renewal() {
    println!("source,other,t,q,p,energy,other_q,other_p,other_energy,in_a,in_b,out_a,out_b,flying,total,source_cost,other_cost,error");
    for a in OPS {
        for b in OPS {
            test(2., 4, a, b, Beam::None, true);
        }
    }
}
