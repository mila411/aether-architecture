//! Can two equally bright histories write different responses?
use super::transfer::audit;
use super::{source, Example, Light, Medium, Setup};
use source::HANDOFF;
use source::{FROZEN_ENERGY as ENERGY, FROZEN_SHARE as SHARE};

struct Path {
    arrivals: [Light; HANDOFF],
    delivered_y: f64,
    error: f64,
}

// An independent reconstruction of the two paths. The laboratory may
// illuminate the parent a second time without changing the reference.
fn path(setup: Setup, example: Example, background: f64) -> Path {
    let mut parent = source::prepare(setup, example);
    let flash = (ENERGY * (1. - SHARE)).sqrt();
    let extra = background * flash;
    let initial = parent.stock().total() + ENERGY + extra * extra;
    let mut flight = Light::DARK;
    let mut paid = 0.;
    let arrivals = std::array::from_fn(|k| {
        let x = match k {
            0 => flash,
            1 => extra,
            _ => 0.,
        };
        let exit = parent.step(Light { x, y: 0. }).unwrap();
        let reference = if k == 0 { (SHARE * ENERGY).sqrt() } else { 0. };
        let arrival = std::mem::replace(
            &mut flight,
            Light {
                x: reference,
                y: exit.light.y,
            },
        );
        paid += exit.light.x.powi(2) + exit.cooled + arrival.energy();
        arrival
    });
    let delivered_y = arrivals.iter().map(|u| u.y * u.y).sum();
    let error = (initial - paid - parent.stock().total() - flight.energy()).abs();
    Path {
        arrivals,
        delivered_y,
        error,
    }
}

pub(super) fn run(raw: bool) {
    if raw {
        println!("detune,background,contact,x,opposed,aligned");
    } else {
        println!("detune,background,example,operation,incident,delivered_y,max_power_difference,max_signed_defect,single,opposed,aligned,faint,parent_error,student_error,seen");
    }
    for (detune, background) in [(0., 0.), (1., 0.), (0., 0.01), (1., 0.01)] {
        let mut setup = Setup::selected();
        setup.material.detune = detune;
        let opposed = path(setup, Example::Opposed, background);
        let aligned = path(setup, Example::Aligned, background);
        // The reference arrives at contact one, so reverse Y at even contacts.
        let alternate = |k, y: f64| if k % 2 == 0 { -y } else { y };
        let (mut power, mut signed) = (0_f64, 0_f64);
        for (k, (o, a)) in opposed.arrivals.iter().zip(&aligned.arrivals).enumerate() {
            power = power.max((o.y.powi(2) - a.y.powi(2)).abs());
            signed = signed.max((o.y - alternate(k, a.y)).abs());
            if raw {
                println!(
                    "{detune},{background},{k},{:.14e},{:.14e},{:.14e}",
                    o.x, o.y, a.y
                );
            }
        }
        if raw {
            continue;
        }
        let incident = ENERGY * (1. + (1. - SHARE) * background * background);
        for (e, p) in [(Example::Opposed, opposed), (Example::Aligned, aligned)] {
            for operation in ["direct", "alternate", "absolute"] {
                let mut child = Medium::new(setup.material).unwrap();
                let mut escaped = 0.;
                for (k, mut u) in p.arrivals.into_iter().enumerate() {
                    u.y = match operation {
                        "alternate" => alternate(k, u.y),
                        "absolute" => u.y.abs(),
                        _ => u.y,
                    };
                    let exit = child.step(u).unwrap();
                    escaped += exit.cooled + exit.light.energy();
                }
                let error =
                    (SHARE * ENERGY + p.delivered_y - escaped - child.stock().total()).abs();
                let [single, opposed, aligned, faint] = audit(&child, e).exact;
                let eye = super::Eye::new(source::STUDENT_EYE).unwrap();
                let word = "00111010";
                let trial =
                    super::Trial::score(super::probe(&mut child, word, source::LEVEL), eye, |k| {
                        super::target(e, word, k)
                    });
                let seen = trial.seen;
                println!("{detune},{background},{},{operation},{incident},{:.14e},{power:.14e},{signed:.14e},{single},{opposed},{aligned},{faint},{:.5e},{error:.5e},{seen:016x}",e.name(),p.delivered_y,p.error);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_audit_reconstructs_every_arrival_without_omniscient_state() {
        for example in [Example::Aligned, Example::Opposed] {
            let law = Setup::selected();
            let parent = source::prepare(law, example);
            let mut relay = aether_refrain::Relay::new(parent, ENERGY, SHARE).unwrap();
            for u in path(law, example, 0.).arrivals {
                assert_eq!(relay.step().arrival, u);
            }
        }
    }
}
