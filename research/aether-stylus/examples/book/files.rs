use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub fn output() -> (PathBuf, bool) {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (path, sample) = match args.as_slice() {
        [d] if !d.starts_with('-') => (d, false),
        [s, d] if s == "--sample" => (d, true),
        _ => panic!("[--sample] NEW_DIRECTORY"),
    };
    let dir = PathBuf::from(path);
    fs::create_dir(&dir).unwrap();
    (dir, sample)
}
pub fn save(dir: &Path, name: &str, rows: String) {
    let columns = rows.lines().next().unwrap().split(',').count();
    assert!(rows.ends_with('\n') && !rows.contains("NaN"));
    assert!(rows.lines().all(|l| l.split(',').count() == columns));
    println!("{name} {}", rows.lines().count() - 1);
    fs::write(dir.join(format!("{name}.csv")), rows).unwrap();
}
