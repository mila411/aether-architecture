#![forbid(unsafe_code)]
//! Small, deterministic experiments. Each table is created once in a fresh directory.
use std::{
    env,
    error::Error,
    fmt::Display,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};
type Fallible<T = ()> = std::result::Result<T, Box<dyn Error>>;

struct Sheet {
    file: BufWriter<File>,
    width: usize,
}
fn table(dir: &Path, name: &str, header: &str) -> Fallible<Sheet> {
    let mut file = BufWriter::new(File::create_new(dir.join(format!("{name}.csv")))?);
    writeln!(file, "{header}")?;
    Ok(Sheet {
        file,
        width: header.split(',').count(),
    })
}
impl Sheet {
    fn row(&mut self, values: &[String]) -> Fallible {
        if values.len() != self.width
            || values
                .iter()
                .any(|x| x.is_empty() || x.contains([',', '\n', '\r']))
        {
            return Err("invalid row".into());
        }
        writeln!(self.file, "{}", values.join(","))?;
        Ok(())
    }
    fn finish(mut self) -> Fallible {
        self.file.flush()?;
        Ok(())
    }
}
fn f(x: f64) -> String {
    assert!(x.is_finite());
    format!("{x:.16e}")
}
fn val(x: Option<f64>) -> String {
    x.map_or_else(|| "NA".into(), f)
}
fn cell(x: impl Display) -> String {
    x.to_string()
}
fn flag(x: bool) -> usize {
    usize::from(x)
}
macro_rules! row {
    ($sink:expr; $($v:expr),+ $(,)?)=>{ $sink.row(&[$(crate::cell($v)),+])? };
}
mod controls;
mod flight;
mod memory;
mod process;
mod reader;

fn main() -> Fallible {
    let args: Vec<_> = env::args().skip(1).collect();
    let [group, out] = args.as_slice() else {
        return Err("keel_measure memory|flight|reader|processes OUT".into());
    };
    let dir = Path::new(out);
    match group.as_str() {
        "memory" => memory::run(dir),
        "flight" => {
            flight::run(dir)?;
            controls::run(dir)
        }
        "reader" => reader::run(dir),
        "processes" => process::run(dir),
        _ => Err("unknown group".into()),
    }
}
