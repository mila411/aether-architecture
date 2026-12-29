//! Ordinary histories and copies taken at common rest. A tick labels
//! the end of a mechanical interval. An optical section contains q ticks.
use super::{
    at, edge,
    input::{Road, HIST},
    lamp, MARK,
};
use aether_harp::Sum;
use aether_tether::{setups::setup, Step, Tether};
use aether_witness::Motion;
use std::fmt::Write;

#[derive(Default)]
struct Events {
    strike: usize,
    when: f64,
    speed: f64,
    halt: usize,
    join: usize,
    far: usize,
    moved: usize,
    seat: usize,
    quiet: usize,
    both: usize,
    stored: f64,
    wake: usize,
    near: usize,
    pull: usize,
    clear: usize,
    x: f64,
    energy: f64,
    positive: usize,
    negative: usize,
    low: f64,
    high: f64,
    at_rest: Option<Tether>,
}

fn stamp(k: &mut usize, t: usize, test: bool) -> bool {
    if *k == 0 && test {
        *k = t;
        true
    } else {
        false
    }
}
impl Events {
    fn update(&mut self, a: &Tether, s: &Step, j: usize, rate: usize, copy: bool) {
        if let Some((v, dt)) = s.strike {
            assert_eq!(self.strike, 0);
            self.strike = j;
            self.when = (j - 1) as f64 / rate as f64 + dt;
            self.speed = v
        }
        if self.strike == 0 {
            return;
        }
        stamp(&mut self.halt, j, a.striker() == 0.);
        stamp(&mut self.join, j, s.line.toward_join[0] != 0.);
        stamp(&mut self.far, j, s.far != 0.);
        let active = a.recipient() != Motion::default();
        stamp(&mut self.moved, j, active);
        stamp(&mut self.seat, j, s.remote.seat > 0.);
        stamp(&mut self.near, j, s.near != 0.);
        stamp(&mut self.pull, j, s.pointer_work > 0.);
        stamp(&mut self.quiet, j, a.quiet() && self.near == 0);
        if stamp(
            &mut self.both,
            j,
            self.quiet > 0 && a.quiet() && self.seat > 0 && !active && self.near == 0,
        ) {
            self.stored = a.line_totals()[0];
            assert!(self.moved > 0 && self.stored > 0.);
            if copy {
                self.at_rest = Some(a.clone())
            }
        }
        stamp(&mut self.wake, j, self.both > 0 && active);
        if a.reading() {
            let p = a.pointer();
            self.low = self.low.min(p.x);
            self.high = self.high.max(p.x);
            stamp(&mut self.positive, j, p.x >= MARK);
            stamp(&mut self.negative, j, p.x <= -MARK);
            if stamp(&mut self.clear, j, p.x.abs() >= MARK) {
                self.x = p.x;
                self.energy = p.energy(1., 0.4);
                assert!(self.pull > 0 && self.energy >= 0.2 * MARK * MARK)
            }
        }
    }
    fn stayed(&self) -> bool {
        self.both > 0
            && self.pull > self.both
            && self.clear >= self.pull
            && (self.wake == 0 || self.wake > self.clear)
    }
    fn write(&self, out: &mut String, id: &str) {
        let Self {
            strike,
            when,
            speed,
            halt,
            join,
            far,
            moved,
            seat,
            quiet,
            both,
            stored,
            wake,
            near,
            pull,
            clear,
            x,
            energy,
            positive,
            negative,
            low,
            high,
            ..
        } = self;
        writeln!(out,"{id},{strike},{when:.16e},{speed:.16e},{halt},{join},{far},{moved},{seat},{quiet},{both},{stored:.16e},{wake},{near},{pull},{clear},{x:.16e},{energy:.16e},{positive},{negative},{low:.16e},{high:.16e},{}",self.stayed() as u8).unwrap()
    }
}

#[derive(Default)]
struct Balance {
    heat: [Sum; 7],
    energy: Sum,
    impulse: Sum,
    back: Sum,
    residual: f64,
    force: f64,
}
impl Balance {
    fn update(&mut self, s: Step) {
        for (sum, q) in self.heat.iter_mut().zip([
            s.seat,
            s.rub,
            s.brake,
            s.remote.slip,
            s.remote.seat,
            s.remote.averaging,
            s.remote.heat_sink,
        ]) {
            assert!(q >= 0.);
            sum.add(q);
        }
        self.energy.add(s.line.delta);
        self.impulse.add(s.line.impulse);
        self.back.add(s.pointer_work);
        self.residual = self
            .residual
            .max(s.local_error.abs())
            .max(s.remote.residual.abs())
            .max(s.line.seam_error.abs());
        self.force = self
            .force
            .max(s.near_impulse_error.abs())
            .max(s.remote.impulse_error.abs())
            .max(s.line.momentum_error.abs());
    }
    fn finish(&self, a: &Tether, out: &mut String, id: &str, start: f64, input: f64) {
        let [line, p] = a.line_totals();
        let q = self.heat.map(Sum::get);
        let total = a.energy();
        let error = total + q.into_iter().collect::<Sum>().get() - start - input;
        let de = line - self.energy.get();
        let dp = p - self.impulse.get();
        let work = self.back.get();
        if a.reading() {
            assert!((work - a.pointer().energy(1., 0.4)).abs() < 1e-13)
        }
        assert!(error.abs() < 1e-11 && de.abs() < 1e-12 && dp.abs() < 1e-12);
        let [seat, rub, brake, slip, stop, projection, sink] = q;
        writeln!(out,"{id},{start:.16e},{input:.16e},{total:.16e},{seat:.16e},{rub:.16e},{brake:.16e},{slip:.16e},{stop:.16e},{projection:.16e},{sink:.16e},{line:.16e},{p:.16e},{work:.16e},{error:e},{de:e},{dp:e},{:e},{:e}",self.residual,self.force).unwrap();
    }
}

// Consecutive whole dark sections, before the first return or on
// the first uninterrupted clear excursion. Keep the first interval.
#[derive(Clone, Copy, Default)]
struct Window {
    lo: usize,
    hi: usize,
}
impl Window {
    fn push(&mut self, k: usize) {
        if self.lo == 0 {
            self.lo = k;
            self.hi = k
        } else if self.hi + 1 == k {
            self.hi = k
        }
    }
    fn common(v: &[Score], f: impl Fn(&Score) -> Window) -> Self {
        let lo = v.iter().map(|s| f(s).lo).max().unwrap();
        let hi = v.iter().map(|s| f(s).hi).min().unwrap();
        if lo <= hi {
            Self { lo, hi }
        } else {
            Self::default()
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Score {
    paid: bool,
    oriented: bool,
    correct: bool,
    still: bool,
    isolated: bool,
    quiet: Window,
    both: Window,
    read: Window,
}
fn label(i: usize) -> f64 {
    if i < 2 {
        1.
    } else {
        -1.
    }
}
pub struct Book {
    pub runs: String,
    pub ledger: String,
    pub windows: String,
    pub waves: String,
    pub trace: String,
    pub rest: String,
}
impl Book {
    pub fn new() -> Self {
        Self{
            runs:"case,n,device,q,edge,past,strike,time,speed,halt,join,far,moved,seat,quiet,both,stored,wake,near,pull,clear,x,work,positive,negative,low,high,stayed\n".into(),
            ledger:"case,n,device,q,edge,past,initial,light,final,guide,rub,brake,slip,stop,projection,sink,line,momentum,back,error,drift,dp,residual,impulse\n".into(),
            windows:"case,n,device,q,edge,end_burst,next,paid,oriented,correct,stayed,isolated,quiet,until,both,end,read,last,four,pair\n".into(),
            waves:"device,past,tick,launch,left,right,return\n".into(),
            trace:"device,past,k,guide,R,T,x,v,x_R,v_R,x_T,v_T,drum,y,u,far,line,axial\n".into(),
            rest:"device,past,cut,copy,removed,impulse,clear,x,work,wake,max_delta,first_change,heat,error\n".into(),
        }
    }
    pub fn group(&mut self, t: &Road, name: &str, q: usize, end: bool) {
        let id = format!("{},{name},{q},{}", t.key(), edge(end));
        let v = std::array::from_fn::<_, 4, _>(|i| {
            self.run(t, name, q, end, i, &format!("{id},{}", HIST[i]))
        });
        let count = |f: fn(&Score) -> bool| v.iter().filter(|s| f(s)).count();
        let quiet = Window::common(&v, |s| s.quiet);
        let both = Window::common(&v, |s| s.both);
        let read = Window::common(&v, |s| s.read);
        let valid = |v: &[Score]| {
            let q = Window::common(v, |s| s.quiet);
            let x = Window::common(v, |s| s.read);
            (v.iter().all(|s| s.oriented && s.correct) && q.lo > 0 && x.lo > q.hi) as u8
        };
        writeln!(
            self.windows,
            "{id},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            t.last,
            t.next,
            count(|s| s.paid),
            count(|s| s.oriented),
            count(|s| s.correct),
            count(|s| s.still),
            count(|s| s.isolated),
            quiet.lo,
            quiet.hi,
            both.lo,
            both.hi,
            read.lo,
            read.hi,
            valid(&v),
            valid(&v[1..3])
        )
        .unwrap()
    }

    fn run(&mut self, t: &Road, name: &str, q: usize, end: bool, i: usize, id: &str) -> Score {
        let rate = t.n * q;
        let d = setup(name).unwrap();
        let [l, r] = d.spans.map(|span| span.cells(rate).unwrap());
        let mut a = Tether::new(t.start, d, rate, end).unwrap();
        let mut light = lamp();
        let mut input = Sum::default();
        let mut ledger = Balance::default();
        let initial = a.energy();
        let mut events = Events::default();
        let mut score = Score::default();
        let base = t.base() && q == 4 && !end;
        let film = base
            && matches!(
                (name, i),
                ("echo" | "short" | "pure", 1 | 2) | ("duet" | "phantom", 3)
            );
        let mut pointer = Vec::new();
        let mut closed = false;
        for j in 1..=48 * rate {
            let s = at(&mut a, t, i, j, q, &mut light);
            ledger.update(s);
            events.update(&a, &s, j, rate, base);
            let k = j.div_ceil(q);
            let x = a.pointer().x;
            if events.clear > 0 && x * events.x.signum() < MARK {
                closed = true
            }
            if base {
                pointer.push(a.pointer())
            }
            if film
                && j <= 2310 * q
                && j >= events.strike
                && events.strike != 0
                && (s.emitted != 0. || s.line.away != [0.; 2] || s.remote.outgoing != 0.)
            {
                writeln!(
                    self.waves,
                    "{name},{},{j},{:e},{:e},{:e},{:e}",
                    HIST[i], s.emitted, s.line.away[0], s.line.away[1], s.remote.outgoing
                )
                .unwrap();
            }
            if j % q != 0 {
                continue;
            }
            input.add(t.planes[k][i]);
            if events.strike > 0 && k > t.last && k < t.next {
                assert_eq!(t.planes[k][i], 0.);
                if events.near == 0 && a.quiet() {
                    score.quiet.push(k);
                    if events.both > 0 && events.wake == 0 {
                        score.both.push(k)
                    }
                }
                if events.clear > 0 && !closed && a.reading() && label(i) * x >= MARK {
                    score.read.push(k)
                }
            }
            if film && (1630..=2310).contains(&k) {
                let [u, v, b, c, e, f, g, z] = a.local();
                let y = a.recipient();
                writeln!(self.trace,"{name},{},{k},{},{u:e},{v:e},{b:e},{c:e},{e:e},{f:e},{g:e},{z:e},{:e},{:e},{:e},{:e},{:e},{:e}",HIST[i],a.guide(),a.striker(),y.x,y.v,a.recipient_energy(),a.line_totals()[0],a.axial()).unwrap()
            }
        }
        let e = &events;
        // Witness uses one mechanical step. Test contact orientation on
        // the refined clock directly, rather than importing the answer.
        if t.base() {
            assert_eq!(e.strike.div_ceil(q), t.hit[i], "{id}");
            assert_eq!(e.speed.signum() as i8, t.side[i], "{id}");
        }
        if e.strike > 0 {
            assert_eq!(e.join, e.strike + 1 + l, "{id}");
            assert_eq!(e.far, e.strike + 1 + l + r, "{id}");
            if e.near > 0 {
                assert_eq!(
                    e.near,
                    e.strike
                        + 1
                        + 2 * if d.spans[0].impedance() == d.spans[1].impedance() {
                            l + r
                        } else {
                            l
                        },
                    "{id}"
                )
            }
        }
        score.paid = e.speed != 0.;
        score.oriented = e.speed * label(i) < 0.;
        score.correct = e.x * label(i) >= MARK;
        score.still = e.stayed();
        score.isolated = e.stayed()
            && score.correct
            && score.oriented
            && e.clear <= (t.next.saturating_sub(1)) * q
            && e.both > t.last * q;
        ledger.finish(&a, &mut self.ledger, id, initial, input.get());
        events.write(&mut self.runs, id);
        if let Some(still) = &events.at_rest {
            self.compare(name, HIST[i], still, e.both, &pointer)
        }
        score
    }

    fn compare(&mut self, name: &str, past: &str, still: &Tether, cut: usize, pointer: &[Motion]) {
        assert_eq!(still.local(), [0.; 8]);
        assert!(still.quiet() && still.striker() == 0. && still.recipient() == Motion::default());
        let [available, p] = still.line_totals();
        for (mode, mut y) in [
            ("dark", still.clone()),
            ("removed", still.separate(0., 1.).unwrap()),
            ("terminated", still.terminate().unwrap()),
            ("inverted", still.separate(-1., 1.).unwrap()),
        ] {
            let [left, momentum] = y.line_totals();
            let mut loss = Sum::default();
            let mut early = 0;
            let mut delta = 0f64;
            let (mut x, mut work) = (0., 0.);
            let (mut wake, mut read) = (0, 0);
            for (i, &v) in pointer.iter().enumerate().skip(cut) {
                let s = y.step().unwrap();
                loss.add(s.heat());
                let b = y.pointer();
                if stamp(&mut read, i + 1, y.reading() && b.x.abs() >= MARK) {
                    x = b.x;
                    work = b.energy(1., 0.4);
                }
                stamp(&mut wake, i + 1, y.recipient() != Motion::default());
                stamp(&mut early, i + 1, v != b);
                delta = delta.max((v.x - b.x).abs());
            }
            let removed = available - left;
            let impulse = p - momentum;
            let error = y.energy() + loss.get() + removed - still.energy();
            assert!(error.abs() < 1e-12);
            if mode == "removed" {
                assert_eq!(read, 0)
            }
            writeln!(self.rest,"{name},{past},{cut},{mode},{removed:.16e},{impulse:.16e},{read},{x:.16e},{work:.16e},{wake},{delta:e},{early},{:.16e},{error:e}",loss.get()).unwrap()
        }
    }
}
