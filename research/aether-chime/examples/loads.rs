use super::{f, n, save, Result, MESHES, SIGNS};
use aether_chime::{
    bench::Bench,
    duet,
    end::End,
    series::{Pulse, Trial, Window, A, B},
    CATCH, MARGIN,
};
use std::{fmt::Write as _, path::Path};

const FLIP: End = End::new(0.0625, 1., 0.75);
type Prepared<'a> = (&'a str, &'a str, End, f64, &'a str, &'a [Pulse]);
struct Record {
    jobs: String,
    flow: String,
}
impl Record {
    fn add(
        &mut self,
        mesh: usize,
        (name, mode, material, flight, signs, pulses): Prepared<'_>,
    ) -> Result<()> {
        let bench = Bench {
            material,
            flight,
            connected: mode != "dump",
        };
        let gate = match mode {
            "before" => Window::Before,
            "after" => Window::After,
            "early" => Window::Early(3.125),
            "earned" => Window::Earned(3.125),
            "dump" | "back" => Window::All,
            _ => return Err("unknown screen".into()),
        };
        let archive = mesh == 2048
            && (matches!(name, "flip" | "long" | "short")
                && matches!(signs, "++" | "+-")
                && matches!(mode, "dump" | "back" | "earned")
                || matches!(name, "ring" | "cascade"));
        let h = 1. / mesh as f64;
        let mut spent = 0.;
        let mut path = [0.; 5];
        let mut energy = [0.; 2];
        let mut bins = Vec::new();
        let x = bench.control(mesh, 12., pulses, gate, |j, inc, s| {
            for k in 0..2 {
                energy[k] += h * inc[k] * inc[k];
            }
            if !archive {
                return;
            }
            spent += s.work;
            for (v, a) in
                path.iter_mut()
                    .zip([s.arriving, s.answer, s.returning, s.sent, s.velocity])
            {
                *v += h * a * a;
            }
            if (j + 1) % (mesh / 16) == 0 {
                bins.push(((j + 1) as f64 * h, spent, path));
                path = [0.; 5];
            }
        })?;
        for (time, work, [arrival, echo, back, launch, motion]) in bins {
            writeln!(self.flow,"{name},{mode},{signs},{time:.5},{work:.12},{arrival:.12},{echo:.12},{back:.12},{launch:.12},{motion:.12}")?;
        }
        let r = x.cut;
        let b = r.book;
        let dark = pulses.iter().map(|p| p.at + 0.5).fold(0_f64, f64::max);
        writeln!(self.jobs,"{mesh},{name},{mode},{signs},{flight},{:.12},{:.12},{dark},{:.12},{:.12},{},{},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e},{:.6e}",
            energy[0],energy[1],x.dark.load.removed(),x.dark.live(),f(x.first_answer),f(x.first_return),
            f(x.crossings.first().copied()),f(x.crossings.get(1).copied()),f(x.crossings.get(2).copied()),f(x.crossings.last().copied()),
            x.crossings.len(),n(r.count(MARGIN)),b.input,b.escaped,b.diverted,b.launches,b.arrivals,b.answers,b.returns,
            r.load.removed(),r.load.kinetic(),r.load.elastic(),r.rotor.stored(),r.forward,r.backward,r.live(),b.signed,r.residual(),b.peak)?;
        Ok(())
    }
}
pub fn run(dir: &Path) -> Result<()> {
    let mut record=Record{
        jobs:"n,case,mode,signs,flight,left,right,dark,work_dark,live_dark,answer,return,first,second,third,last,paid,bound,input,escape,dump,launch,arrive,reflect,back,work,kinetic,elastic,spin,outward,inward,live,signed,residual,peak\n".to_string(),
        flow:"case,mode,signs,t,work,arrive,reflect,back,launch,speed2\n".to_string(),
    };
    for mesh in MESHES {
        for signs in SIGNS {
            let flip = duet::pair(signs, 2.125, 1.)?;
            for mode in ["dump", "back", "before", "after", "early", "earned"] {
                record.add(mesh, ("flip", mode, FLIP, 0.75, signs, &flip))?;
            }
            let pair = duet::pair(signs, duet::GAP, 1.)?;
            for (name, flight) in duet::NAMES.into_iter().zip(duet::PATHS) {
                for mode in ["dump", "back"] {
                    record.add(mesh, (name, mode, duet::LOAD, flight, signs, &pair))?;
                }
            }
        }
        for mode in ["dump", "back"] {
            for (name, material, flight) in [
                ("matched", End::MATCHED, 0.25),
                ("fixed", End::Fixed, 0.25),
                ("lossless", End::new(0.125, 1., 0.), 0.25),
                ("ring", End::new(0.5, 0.25, 2.), 0.125),
                ("long", duet::LOAD, duet::LONG),
                ("short", duet::LOAD, duet::SHORT),
                ("flip", FLIP, 0.75),
            ] {
                record.add(mesh, (name, mode, material, flight, "AB", &[A, B]))?;
                record.add(
                    mesh,
                    (
                        name,
                        mode,
                        material,
                        flight,
                        "BA",
                        &[B.later(-0.75), A.later(0.75)],
                    ),
                )?;
            }
            record.add(
                mesh,
                (
                    "cascade",
                    mode,
                    End::new(0.03125, 4., 2.),
                    0.125,
                    "inverted",
                    &[A, B, A.later(1.25).scaled(-1.), B.later(1.25).scaled(-1.)],
                ),
            )?;
        }
        for (name, flight) in duet::NAMES.into_iter().zip(duet::PATHS) {
            let pair = duet::pair("+-", duet::GAP, 1.)?;
            for (j, label) in ["noA1", "noB1", "noA2", "noB2"].into_iter().enumerate() {
                let mut omitted = pair;
                omitted[j] = omitted[j].scaled(0.);
                record.add(mesh, (name, "back", duet::LOAD, flight, label, &omitted))?;
            }
            record.add(mesh, (name, "back", duet::LOAD, flight, "A", &[A]))?;
            record.add(mesh, (name, "back", duet::LOAD, flight, "B", &[B]))?;
            record.add(
                mesh,
                (
                    name,
                    "back",
                    duet::LOAD,
                    flight,
                    "inverted",
                    &pair.map(|p| p.scaled(-1.)),
                ),
            )?;
        }
    }
    save(dir, "jobs", record.jobs)?;
    save(dir, "flow", record.flow)
}

fn signal(a: &Trial, b: &Trial) -> &'static str {
    match (a.crossings.len() >= 2, b.crossings.len() >= 2) {
        (true, true) => "both",
        (true, false) => "long",
        (false, true) => "short",
        (false, false) => "none",
    }
}
fn closed(x: &Trial) -> bool {
    x.crossings.len() >= 2 || x.cut.load.removed() + x.cut.live() + MARGIN < 2. * CATCH
}
pub fn scan(dir: &Path) -> Result<()> {
    let mut table="n,signs,gap,gain,long,short,long_live,short_live,long_first,short_first,long_second,short_second,long_bound,short_bound,signal,settled\n".to_string();
    for mesh in [256, 1024] {
        for gain in [0.25, 0.5, 0.75, 1., 1.25, 1.5] {
            for k in 20..=64 {
                let gap = k as f64 / 16.;
                for signs in ["++", "+-"] {
                    let pair = duet::pair(signs, gap, gain)?;
                    let trial = |flight| {
                        Bench {
                            material: duet::LOAD,
                            connected: true,
                            flight,
                        }
                        .run(mesh, 12., &pair, |_, _, _| {})
                    };
                    let (a, b) = (trial(duet::LONG)?, trial(duet::SHORT)?);
                    writeln!(table,"{mesh},{signs},{gap},{gain},{:.12},{:.12},{:.12},{:.12},{},{},{},{},{},{},{},{}",
                        a.cut.load.removed(),b.cut.load.removed(),a.cut.live(),b.cut.live(),
                        f(a.crossings.first().copied()),f(b.crossings.first().copied()),f(a.crossings.get(1).copied()),f(b.crossings.get(1).copied()),
                        n(a.cut.count(MARGIN)),n(b.cut.count(MARGIN)),signal(&a,&b),closed(&a)&&closed(&b))?;
                }
            }
        }
    }
    save(dir, "scan", table)
}
