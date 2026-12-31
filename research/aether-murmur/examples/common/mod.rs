//! Output belongs to the experimenter. Refuse to overwrite earlier work.
use std::{env, fs, path::PathBuf};
pub struct Run {
    dir: PathBuf,
    pub small: bool,
}
impl Run {
    pub fn start() -> Self {
        let mut args = env::args().skip(1);
        let dir = PathBuf::from(args.next().expect("supply an empty output directory"));
        let small = match args.next().as_deref() {
            Some("sample") => true,
            None => false,
            _ => panic!("only optional argument is sample"),
        };
        assert!(args.next().is_none(), "surplus argument");
        fs::create_dir_all(&dir).unwrap();
        assert!(
            fs::read_dir(&dir).unwrap().next().is_none(),
            "output directory is not empty"
        );
        Self { dir, small }
    }
    pub fn write(&self, name: &str, data: String) {
        use std::io::Write;
        assert!(!data.contains("NaN") && !data.contains("inf,"));
        let n = data.lines().next().unwrap().split(',').count();
        assert!(
            data.lines().all(|line| line.split(',').count() == n),
            "{name} field count"
        );
        let mut f = fs::File::create_new(self.dir.join(format!("{name}.csv"))).unwrap();
        f.write_all(data.as_bytes()).unwrap();
    }
}
