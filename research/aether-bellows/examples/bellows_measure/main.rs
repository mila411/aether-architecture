#![forbid(unsafe_code)]
//! Rebuild the measurements in a fresh directory with one bounded sweep.
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::Path,
    process::Command,
};
type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn create(dir: &Path, name: &str) -> Check<File> {
    Ok(File::create_new(dir.join(format!("{name}.csv")))?)
}

struct Table {
    file: File,
    width: usize,
}
fn table(dir: &Path, name: &str, header: &str) -> Check<Table> {
    let mut file = create(dir, name)?;
    writeln!(file, "{header}")?;
    Ok(Table {
        file,
        width: header.split(',').count(),
    })
}
impl Table {
    fn write(&mut self, cells: &[String]) -> Check {
        assert_eq!(cells.len(), self.width);
        assert!(cells
            .iter()
            .all(|s| !s.is_empty() && !s.contains([',', '\n'])));
        writeln!(self.file, "{}", cells.join(","))?;
        Ok(())
    }
}
trait Cell {
    fn cell(&self) -> String;
}
impl Cell for f64 {
    fn cell(&self) -> String {
        assert!(self.is_finite());
        format!("{self:.16e}")
    }
}
impl Cell for Option<f64> {
    fn cell(&self) -> String {
        self.map_or_else(|| "none".into(), |n| n.cell())
    }
}
macro_rules! simple {
    ($($ty:ty),*)=>{$(impl Cell for $ty {fn cell(&self)->String{self.to_string()}})*}
}
simple!(i32, u32, usize, bool, str, String);
macro_rules! row {
    ($w:expr,$($x:expr),+ $(,)?)=>{{
        use crate::Cell as _;
        $w.write(&[$(($x).cell()),+])?;
    }}
}

mod contacts;
#[path = "../../controls/keel.rs"]
mod keel;
mod light;
mod load;
mod process;

fn main() -> Check {
    let args: Vec<_> = env::args_os().collect();
    let [_, p] = args.as_slice() else {
        return Err("expected a new output directory".into());
    };
    let dir = Path::new(p);
    fs::create_dir(dir)?;
    let me = env::current_exe()?;
    let here = me.parent().ok_or("no example directory")?;
    let audit = here.join(format!("bellows_audit{}", env::consts::EXE_SUFFIX));
    let status = Command::new(audit).stdout(create(dir, "audit")?).status()?;
    if !status.success() {
        return Err("independent audit failed".into());
    }
    light::run(dir)?;
    contacts::run(dir)?;
    load::run(dir)?;
    process::run(dir, here.parent().ok_or("no binary directory")?)
}
