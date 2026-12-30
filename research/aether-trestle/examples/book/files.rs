use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub const MESHES: &[usize] = &[2, 4, 8, 16, 32, 64, 128];

pub fn arguments() -> (PathBuf, bool) {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (name, sample) = match args.as_slice() {
        [s, d] if s == "--sample" => (d, true),
        [d] => (d, false),
        _ => panic!("[--sample] NEW_DIRECTORY"),
    };
    let dir = PathBuf::from(name);
    fs::create_dir(&dir).unwrap();
    (dir, sample)
}
pub fn save(dir: &Path, name: &str, body: String) {
    assert!(body.ends_with('\n') && !body.contains("NaN") && !body.contains("inf,"));
    let mut lines = body.lines();
    let columns = lines.next().unwrap().split(',').count();
    let mut n = 0;
    for row in lines {
        assert_eq!(row.split(',').count(), columns, "{name} row {n}");
        n += 1
    }
    assert!(n > 0);
    let dest = dir.join(format!("{name}.csv"));
    assert!(!dest.exists());
    println!("{name} {n} rows, {} bytes", body.len());
    fs::write(dest, body).unwrap()
}
