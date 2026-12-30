//! Output only. Each writer owns a new directory. Subsets keep full-run IDs.
use std::{
    env,
    fs::{create_dir, File},
    io::{BufWriter, Write},
    path::PathBuf,
};
pub type Error = Box<dyn std::error::Error>;
pub struct Output {
    path: PathBuf,
    pub sample: bool,
}
impl Output {
    pub fn new() -> std::result::Result<Self, Error> {
        let args: Vec<_> = env::args().skip(1).collect();
        let (sample, dir) = match args.as_slice() {
            [dir] if !dir.starts_with('-') => (false, dir),
            [flag, dir] if flag == "--sample" => (true, dir),
            _ => return Err("expected [--sample] NEW_DIRECTORY".into()),
        };
        let path = PathBuf::from(dir);
        create_dir(&path)?;
        Ok(Self { path, sample })
    }
    pub fn file(&self, name: &str, head: &str) -> std::io::Result<BufWriter<File>> {
        let mut f = BufWriter::new(File::create_new(self.path.join(name))?);
        writeln!(f, "{head}")?;
        Ok(f)
    }
}
pub fn at(t: Option<usize>) -> i64 {
    t.map_or(-1, |a| a as i64)
}
