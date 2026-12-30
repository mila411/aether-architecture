use std::{
    env, fs,
    path::{Path, PathBuf},
};
pub fn output() -> (PathBuf, bool) {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (folder, sample) = match args.as_slice() {
        [d] if !d.starts_with('-') => (d, false),
        [s, d] if s == "--sample" => (d, true),
        _ => panic!("[--sample] NEW_DIRECTORY"),
    };
    fs::create_dir(folder).unwrap();
    (PathBuf::from(folder), sample)
}
pub fn save(path: &Path, name: &str, csv: String) {
    let columns = csv.lines().next().unwrap().split(',').count();
    assert!(csv.ends_with('\n') && !csv.contains("NaN") && !csv.contains("inf,"));
    assert!(csv.lines().all(|l| l.split(',').count() == columns));
    println!("{name} {}", csv.lines().count() - 1);
    fs::write(path.join(format!("{name}.csv")), csv).unwrap();
}
