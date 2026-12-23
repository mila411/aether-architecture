//! Bench test of the aperture. The host connects a different reader as
//! soon as the last offer is committed. Neither role can ask for a site.
use crate::aperture::{ports, read, Action, Reception, Sign, Writer};
use crate::bench::Watch;
use crate::medium::{Light, Line};
use crate::record::Sample;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Blind,
    Together,
    Late,
}

#[derive(Debug)]
pub struct Delivery {
    pub tape: Vec<Sample>,
    pub last: Option<usize>,
    pub decision: Option<usize>,
    pub reception: Reception,
    pub origin: Option<usize>,
    pub watch: Watch,
    pub quiet: Option<usize>,
    pub flying_at_payment: f64,
    pub early: f64,
    pub cost: f64,
    pub light_out: f64,
    pub bound: f64,
    pub flying: f64,
    pub error: f64,
    pub sources: usize,
}
impl Delivery {
    /// Score the demanding version of the operation. Code and truth are
    /// separate: a pulse that simply goes around the loop can give a code.
    pub fn delivered(&self, word: Sign) -> bool {
        let [Some(end), Some(pay), Some(clear), Some(emit), Some(turn), Some(arrive)] = [
            self.last,
            self.watch.paid,
            self.quiet,
            self.watch.radiated,
            self.watch.turned,
            self.decision,
        ] else {
            return false;
        };
        self.early == 0.
            && self.sources == 1
            && self.reception == Reception::Read(word)
            && self.watch.unlit_turn
            && self.watch.first_out == 0.
            && end <= pay
            && pay == clear
            && clear < emit
            && emit <= arrive
            && turn <= arrive
    }
}
pub fn send(mut line: Line, sign: Sign, plan: Plan, gain_b: f64, slots: usize) -> Delivery {
    let law = line.law();
    let mut d = Delivery {
        tape: Vec::with_capacity(slots),
        last: None,
        decision: None,
        reception: Reception::Wait,
        origin: None,
        watch: Watch::default(),
        quiet: None,
        flying_at_payment: -1.,
        early: line.energy(),
        cost: 0.,
        light_out: 0.,
        bound: line.bound(),
        flying: line.flying(),
        error: 0.,
        sources: 0,
    };
    let mut writer = Writer::new(sign);
    let mut previous = [0, 0];
    let mut finished = false;
    let mut seen = vec![false; line.bonds()];
    for t in 0..slots {
        let x = sign.amplitude();
        let offer = if finished {
            Action::Stop
        } else {
            match plan {
                Plan::Blind => writer.act(previous),
                Plan::Together => Action::Last(Light::new(x, x)),
                Plan::Late if t == 0 => Action::Send(Light::new(x, 0.)),
                Plan::Late => Action::Last(Light::new(0., x)),
            }
        };
        let mut sent = match offer {
            Action::Last(v) => {
                d.last = Some(t);
                finished = true;
                v
            }
            Action::Stop => {
                finished = true;
                Light::DARK
            }
            Action::Send(v) => v,
        };
        // Gain error affects only the strong second arm in this intervention.
        if sent.b.abs() == 2. {
            sent.b *= gain_b;
        }
        d.cost += sent.energy();
        let got = line.observe(sent, false, |i, c| {
            if !seen[i] && c.deposit() > 0. {
                seen[i] = true;
                d.sources += 1;
                d.origin.get_or_insert(i);
            }
            if d.origin == Some(i) {
                d.watch.watch(law, t, c)
            }
        });
        previous = ports(got);
        if d.last.is_some() && d.decision.is_none() {
            d.reception = read(previous);
            if d.reception != Reception::Wait {
                d.decision = Some(t);
            }
        }
        d.light_out += got.energy();
        d.tape.push(Sample { sent, got });
        d.bound = line.bound();
        d.flying = line.flying();
        if d.watch.paid == Some(t) {
            d.flying_at_payment = d.flying;
            if d.flying == 0. {
                d.quiet = Some(t);
            }
        }
        d.error = d
            .error
            .max((d.early + d.cost - d.light_out - d.bound - d.flying).abs());
    }
    d
}
