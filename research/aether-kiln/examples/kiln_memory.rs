#![forbid(unsafe_code)]
//! Interventions on separate copies. Never wait for a predicate inside
//! the apparatus. Count the work needed at each laboratory boundary.
mod common;
use aether_kiln::{
    lab::{directions, pads, Run, PAIRS},
    reader::{DOSE, READER},
    Kiln, Transport, A, B, C,
};
use common::{row, Check, Output, Table};

fn read(k: &mut Kiln) -> Check<Run> {
    k.push(DOSE, 1)?;
    Ok(k.wait(64)?)
}

/// Signed additions and removals, counted by reservoir and direction.
/// This is heat bookkeeping, not a price for the sorting apparatus.
fn moved(old: &Kiln, new: &Kiln) -> [f64; 2] {
    let mut add = 0.;
    let mut remove = 0.;
    let mut see = |d: f64| {
        add += d.max(0.);
        remove += (-d).max(0.);
    };
    for (x, y) in pads(old.chamber())
        .into_iter()
        .flatten()
        .zip(pads(new.chamber()).into_iter().flatten())
    {
        see(y - x);
    }
    for (x, y) in directions(old)
        .into_iter()
        .flatten()
        .flatten()
        .zip(directions(new).into_iter().flatten().flatten())
    {
        see((y - x) * old.h());
    }
    [add, remove]
}

/// Spend a known amount over every reservoir in proportion to capacity.
fn top_up(w: &mut Kiln, total: f64) -> Check {
    let s = w.snapshot();
    let t = (total - s.heat()) / s.capacity;
    let mut h = pads(w.chamber());
    for ([skin, body], m) in h.iter_mut().zip(w.chamber().materials()) {
        *skin += m.capacity * t;
        *body += m.backing * t;
    }
    let mut f = directions(w);
    for x in f.iter_mut().flatten().flatten() {
        *x += t;
    }
    w.prepare_heat(h, f)?;
    Ok(())
}

struct History {
    ends: [i8; 2],
    at64: Kiln,
    waited: Kiln,
    asked: Kiln,
}
impl History {
    fn new(q: usize, ends: [i8; 2]) -> Check<Self> {
        let mut at64 = Kiln::new(q, ends, READER, Transport::default())?;
        at64.wait(64)?;
        let mut waited = at64.clone();
        waited.wait(64)?;
        let mut asked = at64.clone();
        read(&mut asked)?;
        Ok(Self {
            ends,
            at64,
            waited,
            asked,
        })
    }
    fn intervene(&self, other: &Self, table: &mut Table) -> Check {
        let [a, c] = self.ends;
        let paid = 20. + DOSE;
        let mut test = |control: &str, source: &Kiln, mut k: Kiln| -> Check {
            let s = source.snapshot();
            let t = k.snapshot();
            let [add, remove] = moved(source, &k);
            let lost = s.motion - t.motion;
            let err = s.total() + add - remove - lost - t.total();
            assert!(err.abs() < 1e-10);
            let impulse = k.push(DOSE, 1)?.impulse;
            let r = k.wait(64)?;
            row!(table; k.rate()/64,a,c,control,s.total(),lost,add,remove,t.motion,t.heat(),t.span,t.bias,t.rms,
                t.skin[B]/8.,t.body[B]/64.,t.radius,impulse,r.first.unwrap_or(0),r.dry(),r.peak,r.hand,r.offset,
                r.end.total(),r.end.future,err.abs().max(r.error));
            Ok(())
        };
        let asked = &self.asked;
        let late = &self.waited;
        test("intact", asked, asked.clone())?;
        test("late", late, late.clone())?;
        let mut k = asked.clone();
        k.rest()?;
        test("rest", asked, k.clone())?;
        top_up(&mut k, paid)?;
        test("thermal", asked, k.clone())?;
        let mut flat = k.clone();
        flat.level(paid, 0.)?;
        test("flat", asked, flat.clone())?;
        let mut uniform = late.clone();
        uniform.rest()?;
        top_up(&mut uniform, paid)?;
        test("added", late, uniform)?;
        let mut no_extra = k.clone();
        top_up(&mut no_extra, 20.)?;
        test("subtracted", asked, no_extra)?;
        let mut still = k.clone();
        let mut f = directions(&still);
        for [p, m] in f.iter_mut().flatten() {
            *p = 0.5 * (*p + *m);
            *m = *p;
        }
        still.prepare_heat(pads(k.chamber()), f)?;
        test("no_current", asked, still)?;
        for (control, base, donor) in [
            ("skin_only", &flat, asked),
            ("same_skin", &k, &flat),
            ("swap_skin", &k, &other.asked),
            ("no_primer_skin", &k, late),
        ] {
            let mut copy = base.clone();
            let mut h = pads(base.chamber());
            let target = donor.chamber().heads()[B].skin;
            let delta = target - h[B][0];
            h[B][0] = target;
            // Compensate at the remote backings. Compare the first slide
            // with the shortest possible return from that compensation.
            h[A][1] -= 0.5 * delta;
            h[C][1] -= 0.5 * delta;
            copy.prepare_heat(h, directions(base))?;
            test(control, asked, copy)?;
        }
        Ok(())
    }

    fn prior(&self, table: &mut Table) -> Check {
        let [a, c] = self.ends;
        let mut equal = None;
        for mode in [
            "natural",
            "rest",
            "even",
            "bias",
            "reverse",
            "matched",
            "flat_after",
        ] {
            let mut k = self.at64.clone();
            let s = k.snapshot();
            if mode != "natural" {
                k.rest()?;
            }
            match mode {
                "even" | "flat_after" => {
                    k.level(20., 0.)?;
                }
                "bias" => {
                    k.level(20., 1.)?;
                }
                "reverse" => {
                    k.level(20., -1.)?;
                }
                "matched" => top_up(&mut k, 20.)?,
                _ => {}
            }
            let v = k.snapshot();
            let [add, remove] = moved(&self.at64, &k);
            let r = read(&mut k)?;
            let t = r.end;
            let mut extra = 0.;
            if mode == "flat_after" {
                k.rest()?;
                extra = -k.level(20. + DOSE, 0.)?.exported;
            }
            let u = k.snapshot();
            let z = read(&mut k)?;
            if mode == "even" {
                equal = Some(k.clone());
            }
            row!(table; k.rate()/64,a,c,mode,s.motion-v.motion,add,remove,v.motion,v.heat(),v.span,v.bias,v.rms,
                r.dry(),r.peak,t.span,t.bias,t.rms,t.motion,t.skin[B]/8.,t.motion-u.motion,extra,u.span,u.skin[B]/8.,
                z.first.unwrap_or(0),z.dry(),z.peak,z.end.total(),z.end.future,r.error.max(z.error));
        }
        // Compare the entire end state with a second, independently
        // prepared world with no pair of inputs at all.
        let mut blank = Kiln::new(self.at64.rate() / 64, [0, 0], READER, Transport::default())?;
        blank.level(20., 0.)?;
        read(&mut blank)?;
        read(&mut blank)?;
        assert!(blank.same_state(&equal.unwrap()));
        Ok(())
    }
}
fn main() -> Check {
    let out = Output::new()?;
    let mut table=out.table("edits.csv","q,a,c,control,before,removed_motion,added_heat,removed_heat,motion,heat,span,bias,rms,skin,body,radius,work,first,dry,peak,hand,offset,total,future,error")?;
    let mut prior=out.table("prior.csv","q,a,c,control,removed_motion,added_heat,removed_heat,m0,h0,span0,bias0,rms0,dry1,peak1,span1,bias1,rms1,m1,t1,rest2,extra2,span2,t2,first,dry2,peak2,total,future,error")?;
    for q in [2, 4, 8] {
        for same in PAIRS.chunks_exact(2) {
            if (out.sample && q != 2) || ((out.sample || q == 8) && same[0][0] > 0) {
                continue;
            }
            let x = History::new(q, same[0])?;
            let y = History::new(q, same[1])?;
            for (this, other) in [(&x, &y), (&y, &x)] {
                this.intervene(other, &mut table)?;
                this.prior(&mut prior)?;
            }
        }
    }
    table.finish()?;
    prior.finish()
}
