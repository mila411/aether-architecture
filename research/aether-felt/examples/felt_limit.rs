#![forbid(unsafe_code)]
//! Can the third hand attest that the other one has gone blank?
//! This follow-up uses the single regenerated bare road.
use aether_felt::{
    bench::{standard, Cut, Record, Trial, Window, MARK},
    setups::setup,
    source::fresh,
    State,
};
use aether_witness::bench::History;
use std::{env, fmt::Write, fs, path::Path};

fn save(dir: &Path, name: &str, data: String) {
    println!("{name} {} rows", data.lines().count() - 1);
    fs::write(dir.join(format!("{name}.csv")), data).unwrap();
}

fn sign(y: State) -> i8 {
    if y.x[0] >= MARK {
        1
    } else if y.x[0] <= -MARK {
        -1
    } else {
        0
    }
}
#[derive(Default)]
struct Date(usize);
impl Date {
    fn see(&mut self, j: usize, changed: bool) {
        if changed && self.0 == 0 {
            self.0 = j
        }
    }
}
/// Compare *every* sample, including the quiet interval up to the later
/// certificate. The two copies start with equal local states everywhere.
fn compare(q: usize, v: f64, summary: &mut String, trace: &mut String) {
    let a = standard("fork", "main", q, v).unwrap();
    let b = standard("fork", "both", q, v).unwrap();
    let r = a.run().unwrap();
    let s = b.run().unwrap();
    let flight = a.layout.branch_ticks(a.rate());
    assert!(s.fixed > 0 && r.fixed > 0);
    let mut left = a.make().unwrap();
    let mut right = b.make().unwrap();
    let mut differ: [Date; 4] = std::array::from_fn(|_| Date::default());
    let mut mismatch = 0;
    let mut gap = 0f64;
    for j in 1..=r.fixed.max(s.fixed) {
        let u = left.step().unwrap();
        let z = right.step().unwrap();
        let [_, x, c] = left.sites();
        let [_, y, d] = right.sites();
        differ[0].see(j, x != y);
        differ[1].see(j, u.sent != z.sent);
        differ[2].see(j, u.incoming[3] != z.incoming[3]);
        differ[3].see(j, c != d);
        mismatch += usize::from(sign(c) != sign(d));
        gap = gap.max((c.x[0] - d.x[0]).abs());
        if q == 4 && (j % 16 == 0 || (670..=1250).contains(&j) || (2700..=3210).contains(&j)) {
            writeln!(
                trace,
                "{j},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{},{}",
                x.x[0],
                y.x[0],
                x.x[1],
                y.x[1],
                u.sent,
                z.sent,
                z.incoming[2],
                u.incoming[3],
                z.incoming[3],
                c.x[0],
                d.x[0],
                sign(c),
                sign(d)
            )
            .unwrap();
        }
    }
    let [first, send, arrival, body] = differ.map(|d| d.0);
    assert_eq!(arrival, send + flight);
    assert!(left.fixed() && right.fixed());
    let c = r.marks[2];
    assert_eq!(c.start, s.marks[2].start);
    assert!(
        gap > 0.
            && mismatch == 0
            && s.marks[1].leave < c.start
            && c.start < arrival
            && arrival <= body
    );
    assert!(s.end[1].x[0].abs() < MARK && r.marks[1].leave == 0 && r.end[1].x[0] >= MARK);
    assert!(c.leave == 0 && c.first >= MARK);
    writeln!(summary,"{q},{flight},{first},{send},{arrival},{body},{},{},{},{},{},{mismatch},{gap:e},{:e},{:e},{:e},{:e},{},{},{:e},{:e},{:e}",r.marks[1].start,r.marks[1].leave,s.marks[1].leave,c.start,s.marks[2].start,r.end[1].x[0],s.end[1].x[0],r.end[2].x[0],s.end[2].x[0],r.fixed,s.fixed,s.initial-r.initial,r.residual,s.residual).unwrap();
}

fn controls(q: usize, v: f64, out: &mut String) {
    let mut put = |label: &str, r: Record| {
        let [_, b, c] = r.marks;
        writeln!(out,"{q},{label},{},{},{},{},{},{},{:e},{:e},{:e},{:e},{},{:e},{:e},{:e},{:e},{:e},{:e},{:e}",b.start,b.peak,b.leave,b.active,c.start,c.leave,c.high,c.low,r.end[1].x[0],r.end[2].x[0],r.fixed,r.initial,r.stored,r.dry,r.slip,r.numerical,r.removed,r.residual).unwrap();
    };
    for label in [
        "main", "both", "opposite", "later", "tail", "empty", "mirror",
    ] {
        put(label, standard("fork", label, q, v).unwrap().run().unwrap())
    }
    let t = standard("fork", "both", q, v).unwrap();
    let w = Window::new(t, &t.run().unwrap()).unwrap();
    for c in [Cut::Omit, Cut::Strict, Cut::Keep, Cut::Flip] {
        put(
            c.name(),
            t.observe(|j| w.factor(c, j), |_, _, _| {}).unwrap(),
        )
    }
}

/// Matched absorption outside the one passing interval, permanently.
/// Report local holding only after its last possible incident sample.
fn prefixes(q: usize, v: f64, out: &mut String, sample: bool) {
    let t = standard("shed", "main", q, v).unwrap();
    let mut x = Vec::new();
    let r = t
        .observe(
            |_| 1.,
            |j, f, _| {
                if j <= t.layout.branch_ticks(t.rate()) {
                    x.push(f.sites()[1].x[0])
                }
            },
        )
        .unwrap();
    let w = Window::new(t, &r).unwrap();
    let only = t
        .observe(|j| w.factor(Cut::Strict, j), |_, _, _| {})
        .unwrap();
    let a = r.marks[2].start - w.flight;
    let b = only.marks[2].start - w.flight;
    for k in w.peak..=w.blank {
        if (q != 4 || sample) && ![w.peak, a - 1, a, b - 1, b, w.blank - 1, w.blank].contains(&k) {
            continue;
        }
        for (label, from, to) in [("all", 0, k), ("front", w.peak, k), ("back", k, w.blank)] {
            let u = t
                .observe(|j| f64::from(j > from && j <= to), |_, _, _| {})
                .unwrap();
            let m = u.marks[2];
            let local = t.layout.sites[2].holds(u.end[2])
                && (u.fixed == 0 || u.fixed > to + w.flight || u.sent == 0.);
            writeln!(
                out,
                "{q},{k},{label},{from},{to},{:e},{},{},{:e},{:e},{:e},{},{},{},{:e},{:e},{:e}",
                x[k - 1],
                m.start,
                m.leave,
                m.high,
                m.low,
                u.end[2].x[0],
                m.active,
                usize::from(local),
                u.fixed,
                u.sent,
                u.removed,
                u.residual
            )
            .unwrap();
        }
    }
}

fn grid(dir: &Path, v: f64) {
    let mut rows = String::from(
        "fc,fx,fy,gap,ratio,short_B,short_C,peak,first_C,blank_B,blank_C,end_B,end_C,fixed,error\n",
    );
    let mut d = setup("fork").unwrap();
    for fc in [1., 2., 3.] {
        d.sites[2].drag[0] = fc * 1e-5;
        for fx in [1., 2., 3., 4., 5., 6., 6.25, 7., 8., 9., 10., 12., 14.] {
            for fy in [3., 4., 5., 6., 7., 8., 9., 10., 12.] {
                d.sites[1].drag = [fx * 1e-5, fy * 1e-5];
                let t = Trial::new(d, 4, v);
                let mut log = |gap: usize, ratio: f64| {
                    let mut end = [0.; 2];
                    let trial = if gap == 0 { t } else { t.tail(gap, 24, ratio) };
                    let r = trial
                        .observe(
                            |_| 1.,
                            |j, w, _| {
                                if j <= 3328 {
                                    end = [w.sites()[1].x[0], w.sites()[2].x[0]];
                                }
                            },
                        )
                        .unwrap();
                    let [_, b, c] = r.marks;
                    writeln!(
                        rows,
                        "{fc},{fx},{fy},{gap},{ratio},{:e},{:e},{},{},{},{},{:e},{:e},{},{:e}",
                        end[0],
                        end[1],
                        b.peak,
                        c.start,
                        b.leave,
                        c.leave,
                        r.end[1].x[0],
                        r.end[2].x[0],
                        r.fixed,
                        r.residual
                    )
                    .unwrap();
                    (r, end)
                };
                let (r, early) = log(0, 0.);
                let j = r.marks[2].start;
                if j == 0
                    || j > 3328
                    || j < 2048 + r.marks[1].peak + 8
                    || !(0.5..=1.45).contains(&(early[0] / MARK))
                {
                    continue;
                }
                for gap in (200..=240).step_by(8) {
                    if gap * 4 > j - 2048 {
                        for sign in [0.875, -0.875] {
                            log(gap, sign);
                        }
                    }
                }
            }
        }
    }
    save(dir, "fork_search", rows)
}
fn main() {
    let mut args = env::args().skip(1).peekable();
    let sample = args.peek().is_some_and(|s| s == "--sample");
    if sample {
        args.next();
    }
    let path = args.next().expect("felt_limit [--sample] NEW_DIRECTORY");
    assert!(args.next().is_none());
    let dir = Path::new(&path);
    fs::create_dir(dir).unwrap();
    let (hit, None) = fresh(History::Bare).unwrap() else {
        panic!("expected bare road")
    };
    assert_eq!(hit.tick, 6654);
    let mut summary=String::from("q,flight,change_B,send,arrival,change_C,first_B,blank_B,blank_B2,first_C,first_C2,disagreements,max_error_C,B,B2,C,C2,fixed,fixed2,cost,error,error2\n");
    let mut trace =
        String::from("tick,B,B2,pad,pad2,send,send2,tail,receive,receive2,C,C2,sign,sign2\n");
    let mut bounds=String::from("q,k,part,from,to,B_at_k,start,leave,peak,min,C,last_motion,local,fixed,sent,removed,error\n");
    let mut checks=String::from("q,case,B_start,B_peak,B_blank,B_last,C_start,C_blank,C_max,C_min,B,C,fixed,initial,stored,dry,slip,numerical,removed,error\n");
    for &q in if sample {
        &[4][..]
    } else {
        &[2, 4, 8, 16, 32, 64, 128][..]
    } {
        compare(q, hit.speed, &mut summary, &mut trace);
        controls(q, hit.speed, &mut checks);
        prefixes(q, hit.speed, &mut bounds, sample);
    }
    save(dir, "fork", summary);
    save(dir, "fork_trace", trace);
    save(dir, "prefix", bounds);
    save(dir, "fork_checks", checks);
    if !sample {
        grid(dir, hit.speed)
    }
}
