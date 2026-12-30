#![forbid(unsafe_code)]
//! Early response maps. No preparation is allowed to alter the observation window.
mod common;
use aether_temper::{
    bench::{optical, poised, run},
    A, B,
};
use common::{at, Error, Output};
use std::io::Write;
fn main() -> Result<(), Error> {
    let out = Output::new()?;
    let kick = optical()?;
    let head="id,q,load,flight,prior,rate,feedback,cap,a_loss,a_p_loss,a_slide,a_load,a_flow,a_dry,a_temp,b_first,b_loss,b_back,b_opposite,b_p_first,b_p_loss,b_p_back,b_entries,b_first_wave,b_high,b_low,b_end,b_end_p,b_slide,b_flow,b_dry,b_work,b_cost,b_temp,d_mech,d_heat,d_line,d_strain";
    let mut fixed = out.file("screen.csv", head)?;
    let mut low = out.file("soften.csv", head)?;
    let q = 4;
    let mut id = 0;
    for flight in [2, 3, 4, 5, 6, 8, 12, 16] {
        for load in [2., 3., 4., 4.5, 5., 6., 7., 8., 9., 10.] {
            for prior in [1, 0, -1] {
                for rate in [0., 0.03125, 0.125, 0.5, 2.] {
                    for feedback in ["both", "flow", "yield", "none"] {
                        for cap in [load * 1.125, 16.] {
                            let csv = if cap == 16. { &mut fixed } else { &mut low };
                            id += 1;
                            if out.sample && id % 137 != 1 {
                                continue;
                            }
                            let mut s = poised(kick * f64::from(prior), -load);
                            s.lengths = [64 * flight; 2];
                            s.materials[A].rate = rate;
                            s.materials[A].limit = cap;
                            for m in &mut s.materials {
                                if matches!(feedback, "yield" | "none") {
                                    m.faster = 0.;
                                }
                                if matches!(feedback, "flow" | "none") {
                                    m.weaker = 0.;
                                }
                            }
                            let (w, l) = run(s, q, 2 * 64 * q * flight)?;
                            let a = l.sites[A];
                            let b = l.sites[B];
                            let win = l.b;
                            let [d, h, k, i] = l.residual(&w);
                            if let Some(t) = win.first_input {
                                assert!(t > 64 * q * flight)
                            }
                            if rate == 0. {
                                assert_eq!(win.first_input, None)
                            }
                            write!(csv,"{id},{q},{load},{flight},{prior},{rate},{feedback},{cap},{},{},{},{},{},{},{},",at(a.hand.lost),at(a.offset.lost),at(a.first_slide),a.peak_load,a.flow,a.dry,a.hottest)?;
                            write!(
                                csv,
                                "{},{},{},{},{},{},{},{},{},",
                                at(b.hand.first),
                                at(b.hand.lost),
                                at(b.hand.back),
                                at(b.hand.opposite),
                                at(b.offset.first),
                                at(b.offset.lost),
                                at(b.offset.back),
                                b.hand.entries,
                                at(win.first_input)
                            )?;
                            writeln!(
                                csv,
                                "{},{},{},{},{},{},{},{},{},{},{d:e},{h:e},{k:e},{i:e}",
                                win.high,
                                win.low,
                                b.last.y,
                                b.last.offset(),
                                at(b.first_slide),
                                b.flow,
                                b.dry,
                                win.work,
                                win.at_back.unwrap_or(0.),
                                b.hottest
                            )?;
                        }
                    }
                }
            }
        }
    }
    fixed.flush()?;
    low.flush()?;
    Ok(())
}
