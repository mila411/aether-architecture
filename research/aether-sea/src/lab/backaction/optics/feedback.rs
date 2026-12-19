//! A second shutter opening can be caused by the first receipt. Two
//! identical circuits integrate charge in disjoint open half circles.
//! A controller at each half's midpoint waits for a complete round trip.
//! No instantaneous side-to-side wire or laboratory truth enters a vote.
use super::*;

mod equal;
pub(in crate::lab::backaction) use equal::equal;

const TAPS: usize = 8;

struct Clock {
    protocol: Protocol,
    stride: usize,
}

impl Clock {
    fn new(law: Law, protocol: Protocol) -> Result<Self> {
        // Distance to the farthest pixel <= pi/2. Round the return trip
        // upwards to a multiple of 1/4 and wait at least that long.
        if law.lag == 0 || !law.cells.is_multiple_of(4) {
            return Err("expected a retarded quadrant mesh");
        }
        let ticks = law.cells / 2 * law.lag;
        let stride = 5 * (4 * ticks).div_ceil(law.rate);
        Ok(Self { protocol, stride })
    }

    fn sample(&self, run: &mut Run, enabled: [bool; 2]) -> Result<Pair> {
        self.expose(run, enabled, 0.5)
    }

    fn expose(&self, run: &mut Run, enabled: [bool; 2], fraction: f64) -> Result<Pair> {
        let mut fractions = mask(
            run.sea.cells(),
            Action::repeat(fraction, self.protocol),
            None,
        );
        let n = fractions.len();
        for (i, f) in fractions.iter_mut().enumerate() {
            if i == 0 || 2 * i == n || !enabled[usize::from(2 * i < n)] {
                *f = 0.;
            }
        }
        let taken = run.sea.absorb(&fractions)?;
        run.audit.check(run.sea.budget())?;
        Ok(receipts(&taken))
    }

    // Teach A under the fixed policy "always sample". Once one side
    // stops early, the other may see an out-of-library continuation.
    fn teach(&self, starts: &[Run]) -> Result<[Library; TAPS]> {
        let mut library = std::array::from_fn(|_| Library::default());
        for (code, start) in ALL.into_iter().zip(starts) {
            let mut r = start.clone();
            let mut counter = Bands::default();
            for (j, l) in library.iter_mut().enumerate() {
                r.to(READ + self.stride * j)?;
                let pair = self.sample(&mut r, [true; 2])?;
                accumulate(&mut counter, pair[0]);
                l.0.push((code, counter));
            }
        }
        Ok(library)
    }
}

fn accumulate(x: &mut Bands, addition: Bands) {
    for (a, b) in x.iter_mut().zip(addition) {
        *a += b;
    }
}

#[derive(Clone, Copy, Default)]
struct Listener {
    charge: Bands,
    answer: Option<u8>,
    attempts: usize,
    payments: usize,
}

impl Listener {
    // Only exact bin matches can answer. Ties about the listener's
    // own past do not prevent agreement about the opposite history.
    fn integrate(&mut self, deposit: Bands, library: &Library, digits: u32) -> Result<Answer> {
        self.attempts += 1;
        self.payments += usize::from(deposit.iter().sum::<f64>() > 0.);
        accumulate(&mut self.charge, deposit);
        let vote = library.infer(self.charge, digits)?;
        if vote.error == 0 && vote.other != b'?' {
            self.answer = Some(vote.other);
        }
        Ok(vote)
    }
    fn active(self) -> bool {
        self.answer.is_none()
    }
    fn result(self) -> char {
        self.answer.unwrap_or(b'?') as char
    }
}

struct Visit {
    port: usize,
    round: usize,
    frame: usize,
    pair: [bool; 2],
    paid: f64,
    charge: Bands,
    vote: Answer,
    accepted: char,
}

struct Outcome {
    listeners: [Listener; 2],
    activity: Events,
    light: Events,
    visits: Vec<Visit>,
    cost: f64,
}

enum Rule<'a> {
    Fixed([usize; 2]),
    Learn(&'a [Library; TAPS], u32),
}

impl Clock {
    fn follow(&self, start: &Run, rule: Rule<'_>, end: usize) -> Result<Outcome> {
        let mut r = start.clone();
        let mut listeners = [Listener::default(); 2];
        let mut activity = Events::new(r.forms().0);
        let mut light = Events::new(r.forms().1);
        let mut visits = vec![];
        for frame in READ..=end {
            r.to(frame)?;
            let age = frame - READ;
            let round = age / self.stride;
            if round < TAPS && age.is_multiple_of(self.stride) {
                let open = match rule {
                    Rule::Fixed(limits) => limits.map(|n| round < n),
                    Rule::Learn(..) => listeners.map(Listener::active),
                };
                let pair = [
                    active_pair(&r, Cell::density),
                    active_pair(&r, Cell::intensity),
                ];
                let deposit = self.sample(&mut r, open)?;
                if let Rule::Learn(training, digits) = rule {
                    for (port, v) in listeners.iter_mut().enumerate() {
                        if open[port] {
                            let vote = v.integrate(deposit[port], &training[round], digits)?;
                            visits.push(Visit {
                                port,
                                round,
                                frame,
                                pair,
                                paid: deposit[port].iter().sum(),
                                charge: v.charge,
                                vote,
                                accepted: v.result(),
                            });
                        }
                    }
                }
            }
            let (density, visible) = r.forms();
            activity.add(frame, density);
            light.add(frame, visible);
        }
        Ok(Outcome {
            listeners,
            activity,
            light,
            visits,
            cost: r.sea.budget().stored,
        })
    }
}

fn starts(l: Law) -> Result<Vec<Run>> {
    ALL.map(|code| Prep::new(l).start(code))
        .into_iter()
        .collect()
}

pub(in crate::lab::backaction) fn feedback() -> Result {
    println!("law,gate,code,digits,port,round,t,decision_by,structural_pair,visible_pair,paid,inner,middle,outer,nearest,ties,squared_bins,accepted,truth,attempts,payments,final,final_a,final_b,cost,a_one,a_two,a_multi,e_one,e_two,end");
    for name in ["wave", "fast"] {
        let l = law(name)?;
        let runs = starts(l)?;
        for protocol in [Protocol::Train, Protocol::Bright] {
            let clock = Clock::new(l, protocol)?;
            let training = clock.teach(&runs)?;
            for (code, start) in ALL.into_iter().zip(&runs) {
                for digits in [0, 1, 2, 3, 5] {
                    let end = if code == "+-" { 1280 } else { END };
                    let Outcome {
                        listeners,
                        activity: a,
                        light: e,
                        cost,
                        visits,
                    } = clock.follow(start, Rule::Learn(&training, digits), end)?;
                    for x in visits {
                        let i = x.port;
                        let v = listeners[i];
                        let [u, m, w] = x.charge;
                        let by = time(x.frame) + 0.5 * time(clock.stride);
                        let [structure, visible] = x.pair.map(u8::from);
                        let row=format!("{name},{},{code},{digits},{},{},{},{by:.6},{structure},{visible},{:.14},{u:.14},{m:.14},{w:.14},{},{},{},{},{}",
                            protocol.name(),["a","b"][i],x.round+1,time(x.frame),x.paid,x.vote.guess(),x.vote.ties,error(x.vote),x.accepted,code.as_bytes()[1-i] as char);
                        println!(
                            "{row},{},{},{},{},{},{cost:.12},{},{},{},{},{},{}",
                            v.attempts,
                            v.payments,
                            v.result(),
                            listeners[0].result(),
                            listeners[1].result(),
                            instant(a.fused),
                            instant(a.divided),
                            instant(a.multi),
                            instant(e.fused),
                            instant(e.divided),
                            time(end)
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

// Prescribe the number of requests on either side. This can replay
// asymmetric observed stopping decisions without a decoder or a belief.
pub(in crate::lab::backaction) fn stops() -> Result {
    println!("law,code,taps_a,taps_b,cost,a_one,a_two,a_multi,a_last_pair,e_one,e_two,e_dim,end");
    let l = law("fast")?;
    let clock = Clock::new(l, Protocol::Train)?;
    let start = Prep::new(l).start("+-")?;
    for left in 0..=TAPS {
        for right in 0..=TAPS {
            let Outcome {
                activity: a,
                light: e,
                cost,
                ..
            } = clock.follow(&start, Rule::Fixed([left, right]), 1280)?;
            println!(
                "fast,+-,{left},{right},{cost:.12},{},{},{},{},{},{},{},64",
                instant(a.fused),
                instant(a.divided),
                instant(a.multi),
                instant(a.last_pair),
                instant(e.fused),
                instant(e.divided),
                e.dim
            );
        }
    }
    Ok(())
}

pub(in crate::lab::backaction) fn transfer() -> Result {
    println!("n,rate,lag,calibration,digits,attempts_a,attempts_b,answer_a,answer_b,cost,a_one,a_two,a_multi,e_one,e_two,end");
    let base = law("fast")?;
    let fixed = Clock::new(base, Protocol::Train)?.teach(&starts(base)?)?;
    for (n, k) in [(160, 1), (240, 1), (240, 2), (480, 1)] {
        let l = Law {
            cells: n,
            radius: n / 2,
            rate: n * 8 * k,
            lag: k,
            ..base
        };
        let clock = Clock::new(l, Protocol::Train)?;
        let runs = starts(l)?;
        let adapted = clock.teach(&runs)?;
        let start = &runs[ALL.iter().position(|&code| code == "+-").unwrap()];
        for (label, lib) in [("fixed", &fixed), ("local", &adapted)] {
            for digits in [2, 3, 5] {
                let Outcome {
                    listeners: [a, b],
                    activity,
                    light,
                    cost,
                    ..
                } = clock.follow(start, Rule::Learn(lib, digits), 1280)?;
                println!(
                    "{n},{},{k},{label},{digits},{},{},{},{},{cost:.12},{},{},{},{},{},64",
                    l.rate,
                    a.attempts,
                    b.attempts,
                    a.result(),
                    b.result(),
                    instant(activity.fused),
                    instant(activity.divided),
                    instant(activity.multi),
                    instant(light.fused),
                    instant(light.divided)
                );
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_ambiguity_about_the_partner_keeps_the_shutter_open() -> Result {
        let x = [0.02, 0.03, 0.01];
        let mut a = Listener::default();
        a.integrate(x, &Library(vec![("++", x), ("+-", x)]), 5)?;
        assert!(a.active());
        a.integrate(x, &Library(vec![("++", x)]), 5)?;
        assert!(
            a.active(),
            "an out-of-library signal must not force a decision"
        );
        a.integrate(
            x,
            &Library(vec![("++", x.map(|z| 3. * z)), ("-+", x.map(|z| 3. * z))]),
            5,
        )?;
        assert_eq!(a.result(), '+');
        assert_eq!(a.attempts, 3);
        Ok(())
    }
    #[test]
    fn no_action_precedes_its_receipt_or_spills_across_the_seam() -> Result {
        for name in ["wave", "fast"] {
            let l = law(name)?;
            let clock = Clock::new(l, Protocol::Train)?;
            assert!(clock.stride * l.rate / 20 >= l.cells / 2 * l.lag);
            let sea = Medium::new(l, |x| {
                let v = if x.cos() > 0.95 { 2. } else { 0.1 };
                Cell {
                    activity: [v; 2],
                    light: [v; 2],
                    ..Cell::default()
                }
            })?;
            // Normalize this synthetic fixture while keeping the seam bright.
            let mean = sea.budget().activity;
            let mut state = sea.state();
            for c in &mut state.cells {
                c.activity[0] /= mean;
                c.activity[1] /= mean;
                c.light = c.activity;
            }
            let mut r = Run::bare(Medium::restore(l, state)?, READ);
            let [a, b] = clock.sample(&mut r, [true, false])?;
            assert_eq!(b, [0.; 3]);
            assert_eq!(r.sea.cells()[0].stored, 0.);
            assert!(a[0] > 0.);
        }
        Ok(())
    }
}
