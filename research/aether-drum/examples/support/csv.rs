use std::{fs::File, io::Write, path::Path};
pub type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn create(dir: &Path, name: &str) -> Check<File> {
    Ok(File::create_new(dir.join(format!("{name}.csv")))?)
}

pub struct Table {
    file: File,
    width: usize,
}
pub fn table(dir: &Path, name: &str, header: &str) -> Check<Table> {
    let mut file = create(dir, name)?;
    writeln!(file, "{header}")?;
    Ok(Table {
        file,
        width: header.split(',').count(),
    })
}
impl Table {
    pub fn write(&mut self, cells: &[String]) -> Check {
        assert_eq!(cells.len(), self.width);
        assert!(cells
            .iter()
            .all(|s| !s.is_empty() && !s.contains([',', '\n'])));
        writeln!(self.file, "{}", cells.join(","))?;
        Ok(())
    }
}
pub trait Cell {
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
        use crate::csv::Cell as _;
        $w.write(&[$(($x).cell()),+])?;
    }}
}
