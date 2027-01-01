//! One unused directory per group. The archived tables are never solver inputs.
use std::{env, fs, io::Write, path::PathBuf};
pub struct Run {
    dir: PathBuf,
    pub small: bool,
}
impl Run {
    pub fn start() -> Self {
        let mut args = env::args_os().skip(1);
        let dir = PathBuf::from(args.next().expect("provide a new output path"));
        let small = if let Some(a) = args.next() {
            assert_eq!(a, "sample");
            true
        } else {
            false
        };
        assert!(args.next().is_none());
        if let Some(parent) = dir.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::create_dir(&dir).expect("new directory required");
        Self { dir, small }
    }
    pub fn write(&self, name: &str, s: &str) {
        let mut it = s.lines();
        let n = it.next().unwrap().split(',').count();
        assert!(n > 1 && s.ends_with('\n') && s.lines().count() > 1 && s.is_ascii());
        for line in it {
            assert_eq!(n, line.split(',').count(), "{name} {line}");
            assert!(!line.contains("NaN") && !line.contains(",inf") && !line.contains(",-inf"));
        }
        fs::File::create_new(self.dir.join(format!("{name}.csv")))
            .unwrap()
            .write_all(s.as_bytes())
            .unwrap();
    }
}
