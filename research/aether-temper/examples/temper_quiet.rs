#![forbid(unsafe_code)]
//! All three contacts begin at zero displacement, temperature and offset.
//! The central pair alone moves. The branch point is a lab control.
mod common;
use aether_temper::{
    bench::optical,
    pulse::{compare, Ends},
    A, B,
};
use common::{at, Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let q = 4;
    let mut id = 0;
    for (name, masses) in [("light", [0.125, 0.25]), ("slow", [0.5, 1.])] {
        let mut csv=out.file(&format!("{name}.csv"),"id,q,mass,z,rate,spring_b,rate_b,cut,until,a_y,a_e,a_p,a_v,b_y,b_p,b_v,em,eh,out,arrive,change,a_first,a_loss,a_held,a_peak,a_load,a_flow,a_stop_flow,b_first,b_loss,b_back,b_opposite,b_entries,b_p_first,b_p_loss,b_p_back,b_peak,b_work,h_first,h_loss,h_back,h_opposite,h_entries,h_p_back,h_peak,h_work,verdict,d_mech,d_heat,d_line,d_strain")?;
        for mass in masses {
            for z in [2., 2.5, 2.75, 3., 3.25, 3.5, 4.] {
                for rate in [0.5, 2., 4.] {
                    for spring_b in [0.5, 1., 2.] {
                        for rate_b in [0.25, 0.5, 1., 2.] {
                            for offset in [0, 24, 30, 40, 64, 96] {
                                id += 1;
                                if out.sample && id % 193 != 1 {
                                    continue;
                                }
                                let s = Ends {
                                    mass,
                                    z,
                                    rate,
                                    spring_b,
                                    rate_b,
                                }
                                .setup(kick);
                                let p = compare(s, q, q * (256 + offset), 32 * 64 * q)?;
                                let x = p.at_cut[A];
                                let y = p.at_cut[B];
                                let a = p.live.sites[A];
                                let ah = p.held.sites[A];
                                let b = p.live.sites[B];
                                let h = p.held.sites[B];
                                write!(csv,"{id},{q},{mass},{z},{rate},{spring_b},{rate_b},{},{},{},{},{},{},{},{},{},{},{},{},{},{},",p.fork,p.live.step,x.y,x.e,x.offset(),x.v,y.y,y.offset(),y.v,p.charged[0],p.charged[1],at(p.first_out),at(p.first_in),at(p.first_change))?;
                                write!(
                                    csv,
                                    "{},{},{},{},{},{},{},",
                                    at(a.offset.first),
                                    at(a.offset.lost),
                                    ah.last.offset(),
                                    a.offset.peak,
                                    a.peak_load,
                                    p.relaxed[0],
                                    p.relaxed[1]
                                )?;
                                for (i, r) in [(0, b), (1, h)] {
                                    let m = r.hand;
                                    write!(
                                        csv,
                                        "{},{},{},{},{},",
                                        at(m.first),
                                        at(m.lost),
                                        at(m.back),
                                        at(m.opposite),
                                        m.entries
                                    )?;
                                    if i == 0 {
                                        write!(
                                            csv,
                                            "{},{},",
                                            at(r.offset.first),
                                            at(r.offset.lost)
                                        )?
                                    }
                                    write!(
                                        csv,
                                        "{},{},{},",
                                        at(r.offset.back),
                                        p.peaks[i],
                                        p.crossing_work[i]
                                    )?;
                                }
                                let [d, dh, k, i] = p.residual;
                                writeln!(csv, "{},{d:e},{dh:e},{k:e},{i:e}", p.verdict())?;
                            }
                        }
                    }
                }
            }
        }
        csv.flush()?;
    }
    Ok(())
}
