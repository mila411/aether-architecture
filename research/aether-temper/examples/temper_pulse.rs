#![forbid(unsafe_code)]
mod common;
use aether_temper::{bench::optical, pulse::Pulse, A, B};
use common::{at, Error, Output};
use std::io::Write;

fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let q = 4;
    let mut id = 0;
    for (origin, name) in [(A, "source"), (B, "centre")] {
        let mut csv=out.file(&format!("{name}.csv"),"id,origin,q,dose,flight,z,rate,spring,drag,cap,until,fork,out,arrive,change,a_p_first,a_p_loss,a_p_peak,a_flow,a_dry,a_slide,h_first,h_loss,h_back,h_opposite,h_entries,h_p_back,h_peak,h_paid,f_first,f_loss,f_back,f_opposite,f_entries,f_p_back,f_peak,f_paid,verdict,d_mech,d_heat,d_line,d_strain")?;
        for flight in [1, 2, 4, 8] {
            for dose in [1., 1.5, 2., 3., 4.] {
                for z in [0.25, 0.5, 1., 2., 4.] {
                    for rate in [0.03125, 0.125, 0.5, 2.] {
                        for spring in [0.125, 0.5, 1., 2.] {
                            for drag in [0.0625, 0.5] {
                                for cap in [2., 16.] {
                                    id += 1;
                                    if out.sample && id % 211 != 1 {
                                        continue;
                                    }
                                    let setup = Pulse {
                                        origin,
                                        speed: kick * dose,
                                        flight,
                                        z,
                                        rate,
                                        spring,
                                        drag,
                                        cap,
                                    };
                                    let t = setup.compare(q, 6 * flight + 8)?;
                                    let a = t.live.sites[A];
                                    write!(csv,"{id},{origin},{q},{dose},{flight},{z},{rate},{spring},{drag},{cap},{},{},{},{},{},{},{},{},{},{},{},",t.live.step,t.fork,at(t.first_out),at(t.first_in),at(t.first_change),at(a.offset.first),at(a.offset.lost),a.offset.peak,a.flow,a.dry,at(a.first_slide))?;
                                    for (i, l) in [(1, &t.held), (0, &t.live)] {
                                        let b = l.sites[B];
                                        let m = b.hand;
                                        write!(
                                            csv,
                                            "{},{},{},{},{},{},{},{},",
                                            at(m.first),
                                            at(m.lost),
                                            at(m.back),
                                            at(m.opposite),
                                            m.entries,
                                            at(b.offset.back),
                                            t.peaks[i],
                                            t.crossing_work[i]
                                        )?;
                                    }
                                    let [d, h, k, i] = t.residual;
                                    writeln!(csv, "{},{d:e},{h:e},{k:e},{i:e}", t.verdict())?;
                                }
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
