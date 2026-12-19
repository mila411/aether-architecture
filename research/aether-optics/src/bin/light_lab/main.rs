//! Generate the offline notebook and numerical traces with one command.
mod detections;
mod drift;
mod line;
mod slits;

use line::{Crossing, Trial};
use slits::Screen;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

fn traces(
    out: &Path,
    crossing: &Crossing,
    glare: &[Trial],
    screen: &Screen,
    events: &[detections::Event],
    runs: &[drift::Experiment],
) -> io::Result<()> {
    let mut file = BufWriter::new(File::create(out.join("crossing.csv"))?);
    writeln!(
        file,
        "tick,time_fs,center_E_y,center_cB_z,total_energy_cells,X_right_y,Y_right_y"
    )?;
    for &[t, e, b, u, x, y] in &crossing.trace {
        writeln!(file, "{t},{},{e},{b},{u},{x},{y}", t * line::TICK_FS)?;
    }
    file.flush()?;
    let mut file = BufWriter::new(File::create(out.join("glare.csv"))?);
    writeln!(
        file,
        "amplitude_ratio,mode,end_tick,end_time_fs,mean_square,unfiltered,source_b_only,polarizer_y,saturated"
    )?;
    for trial in glare {
        for g in &trial.gates {
            writeln!(
                file,
                "{},{},{},{},{},{},{},{},{}",
                trial.ratio,
                trial.mode,
                g.tick,
                g.tick as f64 * line::TICK_FS,
                g.ideal,
                g.bare,
                g.control,
                g.filtered,
                g.saturated
            )?;
        }
    }
    file.flush()?;
    let mut file = BufWriter::new(File::create(out.join("screen.csv"))?);
    writeln!(file, "y_over_lambda,single,in_phase,opposite_phase")?;
    for (i, [one, pair, opposite]) in screen.profile.iter().enumerate() {
        let y = slits::LENGTH as f64 / 2. - i as f64 / screen.ppw as f64;
        writeln!(file, "{y},{one},{pair},{opposite}")?;
    }
    file.flush()?;
    let mut file = BufWriter::new(File::create(out.join("detections.csv"))?);
    writeln!(
        file,
        "event,z_bin_16bit,single_row,in_phase_row,opposite_phase_row"
    )?;
    for (i, event) in events.iter().enumerate() {
        let [a, b, c] = event.row;
        writeln!(file, "{},{},{a},{b},{c}", i + 1, event.z)?;
    }
    file.flush()?;
    let mut file = BufWriter::new(File::create(out.join("drift.csv"))?);
    writeln!(file,"beta,contract_parallel,length_ratio,parallel_out,parallel_back,transverse_out,transverse_back,delta_over_L_c")?;
    for (i, r) in runs.iter().enumerate() {
        writeln!(
            file,
            "{},{},{},{},{},{},{},{}",
            r.beta,
            i % 2 == 1,
            r.length,
            r.parallel.out,
            r.parallel.back,
            r.transverse.out,
            r.transverse.back,
            r.parallel.total() - r.transverse.total()
        )?;
    }
    file.flush()
}

// Only generated numeric values cross the template boundary. Keep all
// quantitative readouts separate from the compact display movie.
fn notebook(
    out: &Path,
    crossing: &Crossing,
    glare: &[Trial],
    screen: &Screen,
    events: &[detections::Event],
    runs: &[drift::Experiment],
) -> io::Result<()> {
    let (head, tail) = include_str!("lab.html")
        .split_once("__RUST_DATA__")
        .expect("notebook template");
    let mut w = BufWriter::new(File::create(out.join("index.html"))?);
    write!(
        w,
        "{head}{{tick:{},dx:{},ppw:{},last:{},width:{},x:{},y:{},probe:{},",
        line::TICK_FS,
        line::DX_NM,
        line::PPW,
        line::LAST,
        line::WIDTH,
        line::X,
        line::Y,
        line::PROBE
    )?;
    write!(w, "glare:[")?;
    for trial in glare {
        write!(w, "{{ratio:{},mode:'{}',gates:[", trial.ratio, trial.mode)?;
        for g in &trial.gates {
            write!(
                w,
                "[{},{},{},{},{},{}],",
                g.tick, g.ideal, g.bare, g.control, g.filtered, g.saturated
            )?;
        }
        write!(w, "],fields:[")?;
        for g in &trial.gates {
            for [a, b] in g.contributions {
                write!(w, "[{a},{b}],")?;
            }
        }
        write!(w, "]}},")?;
    }
    write!(w, "],pulse:[")?;
    for v in &crossing.pulse {
        write!(w, "{v},")?;
    }
    write!(w, "],trace:[")?;
    for [_, e, b, u, x, y] in &crossing.trace {
        write!(w, "[{e},{b},{u},{x},{y}],")?;
    }
    write!(
        w,
        "],side:{},fps:{},end:{},profile:[",
        slits::LENGTH * slits::PIXELS_PER_WAVE + 1,
        slits::FRAMES_PER_PERIOD,
        slits::END
    )?;
    for [a, b, c] in &screen.profile {
        write!(w, "[{a},{b},{c}],")?;
    }
    write!(w, "],maps:[")?;
    for [a, b, c] in &screen.maps {
        write!(w, "{a:.7},{b:.7},{c:.7},")?;
    }
    write!(w, "],events:[")?;
    for event in events {
        let [a, b, c] = event.row;
        write!(w, "[{},{a},{b},{c}],", event.z)?;
    }
    write!(w, "],drift:[")?;
    for r in runs {
        write!(
            w,
            "[{},{},{},{},{},{}],",
            r.beta,
            r.length,
            r.parallel.out,
            r.parallel.total(),
            r.transverse.out,
            r.transverse.total()
        )?;
    }
    write!(w, "],movie:'")?;
    for byte in &screen.frames {
        write!(w, "{byte:02x}")?;
    }
    write!(w, "'}}{tail}")?;
    w.flush()
}

fn main() -> io::Result<()> {
    let out = Path::new("target/aether-optics");
    fs::create_dir_all(out)?;
    let crossing = line::crossing();
    let glare = line::trials();
    println!(
        "Light in a stationary medium · λ = {} nm · Δt = {:.6} fs",
        line::WAVELENGTH_NM,
        line::TICK_FS
    );
    let [t, e, b, u, ..] = crossing.trace[line::CROSSING];
    println!("Crossing at tick {t} · E_y = {e}, cB_z = {b}, total energy = {u:.6}");
    for i in [0, 5, 10] {
        let g = &glare[0].gates[i];
        println!(
            "Gate {:2} · ideal {:.2}, bare {:.2}, bright-only {:.2}, y-polarizer {:.2}",
            i + 1,
            g.ideal,
            g.bare,
            g.control,
            g.filtered
        );
    }
    let screen = slits::simulate(32, true);
    let [one, pair, opposite] = screen.center();
    let (distance, ratio) = screen.first_minimum();
    println!("Screen center · one {one:.8}, pair {pair:.8}, opposite {opposite:.8}");
    println!(
        "First off-axis minimum · |y| = {distance:.4} λ, {:.3}% of center",
        ratio * 100.
    );
    let events = detections::sample(&screen);
    let runs = drift::sweep();
    for r in runs.iter().rev().take(2).rev() {
        println!(
            "v/c = {} · length ratio {}, round trips in L/c = {:.3} and {:.3}",
            r.beta,
            r.length,
            r.parallel.total(),
            r.transverse.total()
        );
    }
    traces(out, &crossing, &glare, &screen, &events, &runs)?;
    notebook(out, &crossing, &glare, &screen, &events, &runs)?;
    println!(
        "Open {}/index.html · numerical traces in adjacent CSV files",
        out.display()
    );
    Ok(())
}
