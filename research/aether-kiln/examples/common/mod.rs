//! No network, platform RNG or clock. Each example creates a new output
//! directory. A sample is an ordered subsequence of the same tables.
use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{BufWriter, Write},
    path::PathBuf,
};

pub type Check<T = ()> = Result<T, Box<dyn Error>>;
pub struct Output {
    pub sample: bool,
    dir: PathBuf,
}
impl Output {
    pub fn new() -> Check<Self> {
        let mut args = env::args_os().skip(1);
        let dir = PathBuf::from(
            args.next()
                .ok_or("expected new output directory [--sample]")?,
        );
        let sample = match args.next() {
            None => false,
            Some(a) if a == "--sample" => true,
            _ => return Err("expected --sample".into()),
        };
        if args.next().is_some() {
            return Err("too many arguments".into());
        }
        fs::create_dir(&dir)?;
        Ok(Self { dir, sample })
    }
    pub fn table(&self, name: &str, fields: &str) -> Check<Table> {
        let mut file = BufWriter::new(File::create_new(self.dir.join(name))?);
        writeln!(file, "{fields}")?;
        Ok(Table {
            file,
            width: fields.split(',').count(),
            rows: 0,
        })
    }
}
pub struct Table {
    file: BufWriter<File>,
    width: usize,
    rows: usize,
}
impl Table {
    pub fn row<const N: usize>(&mut self, r: [String; N]) -> Check {
        if N != self.width
            || r.iter()
                .any(|v| v.is_empty() || v.contains([',', '\n', '\r']))
        {
            return Err(format!(
                "row {} has {N} fields, expected {}",
                self.rows + 1,
                self.width
            )
            .into());
        }
        writeln!(self.file, "{}", r.join(","))?;
        self.rows += 1;
        Ok(())
    }
    pub fn finish(mut self) -> Check {
        if self.rows == 0 {
            return Err("empty table".into());
        }
        self.file.flush()?;
        Ok(())
    }
}

pub trait Column {
    fn field(&self) -> String;
}
impl Column for f64 {
    fn field(&self) -> String {
        assert!(self.is_finite());
        format!("{self:e}")
    }
}
macro_rules! display {
    ($($t:ty),*) => {
        $(impl Column for $t {fn field(&self)->String{self.to_string()}})*
    }
}
display!(usize, i32, i8, u8, &str, String, bool);
macro_rules! row {
    ($table:expr; $($e:expr),+ $(,)?) => {{
        use crate::common::Column;
        ($table).row([$(($e).field()),+])?
    }};
}
pub(crate) use row;
