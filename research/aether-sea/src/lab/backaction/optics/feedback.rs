//! A second shutter opening can be caused by the first receipt. Two
//! identical circuits integrate charge in disjoint open half circles.
//! A controller at each half's midpoint waits for a complete round trip.
//! No instantaneous side-to-side wire or laboratory truth enters a vote.
use super::*;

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
        let mut fractions = mask(run.sea.cells(), Action::repeat(0.5, self.protocol), None);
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

pub(in crate::lab::backaction) fn feedback() -> Result {
    println!("law,gate,code,digits,port,round,t,decision_by,structural_pair,visible_pair,paid,inner,middle,outer,nearest,ties,squared_bins,accepted,truth,attempts,payments,final,final_a,final_b,cost,a_one,a_two,a_multi,e_one,e_two,end");
    for name in ["wave", "fast"] {
        let l = law(name)?;
        let starts = ALL
            .map(|code| Prep::new(l).start(code))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        for protocol in [Protocol::Train, Protocol::Bright] {
            let clock = Clock::new(l, protocol)?;
            let training = clock.teach(&starts)?;
            for (code, start) in ALL.into_iter().zip(&starts) {
                for digits in [0, 1, 2, 3, 5] {
                    let mut r = start.clone();
                    let mut listeners = [Listener::default(); 2];
                    let mut a = Events::new(r.forms().0);
                    let mut e = Events::new(r.forms().1);
                    let mut rows = vec![];
                    let end = if code == "+-" { 1280 } else { END };
                    for frame in READ..=end {
                        r.to(frame)?;
                        let age = frame - READ;
                        let j = age / clock.stride;
                        if j < TAPS && age.is_multiple_of(clock.stride) {
                            let enabled = listeners.map(Listener::active);
                            let structure = u8::from(active_pair(&r, Cell::density));
                            let visible = u8::from(active_pair(&r, Cell::intensity));
                            let pair = clock.sample(&mut r, enabled)?;
                            for i in 0..2 {
                                if !enabled[i] {
                                    continue;
                                }
                                let vote = listeners[i].integrate(pair[i], &training[j], digits)?;
                                let [x, y, z] = listeners[i].charge;
                                let by = time(frame) + 0.5 * time(clock.stride);
                                let row=format!("{name},{},{code},{digits},{},{},{},{by:.6},{structure},{visible},{:.14},{x:.14},{y:.14},{z:.14},{},{},{},{},{}",
                                    protocol.name(),["a","b"][i],j+1,time(frame),pair[i].iter().sum::<f64>(),
                                    vote.guess(),vote.ties,error(vote),listeners[i].result(),code.as_bytes()[1-i] as char);
                                rows.push((i, row));
                            }
                        }
                        let (density, light) = r.forms();
                        a.add(frame, density);
                        e.add(frame, light);
                    }
                    for (i, row) in rows {
                        let v = listeners[i];
                        println!(
                            "{row},{},{},{},{},{},{:.12},{},{},{},{},{},{}",
                            v.attempts,
                            v.payments,
                            v.result(),
                            listeners[0].result(),
                            listeners[1].result(),
                            r.sea.budget().stored,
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
