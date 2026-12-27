#![forbid(unsafe_code)]
//! Each group consumes only the named preparations. Run groups one at a time.
use std::{env, fs, path::Path};
mod dark;
mod loads;
mod posts;
mod processes;
mod search;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MESHES: [usize; 6] = [128, 256, 512, 1024, 2048, 4096];
const SIGNS: [&str; 4] = ["++", "+-", "-+", "--"];
const ROUTES: [&str; 5] = ["shaft", "idle", "heat", "held", "clutch"];
fn f(x: Option<f64>) -> String {
    x.map_or("-".into(), |v| format!("{v:.12}"))
}
fn n(x: Option<usize>) -> String {
    x.map_or("-".into(), |v| v.to_string())
}
fn verdict(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "yes",
        Some(false) => "no",
        None => "open",
    }
}
fn save(dir: &Path, name: &str, data: String) -> Result<()> {
    let mut rows = data.lines();
    let count = rows.next().ok_or("no header")?.split(',').count();
    if rows.clone().next().is_none() {
        return Err("missing rows".into());
    }
    for row in rows {
        if row.split(',').count() != count
            || row
                .split(',')
                .any(|v| v.is_empty() || matches!(v, "NaN" | "inf" | "-inf"))
        {
            return Err(format!("invalid row in {name} {row}").into());
        }
    }
    fs::write(dir.join(format!("{name}.csv")), data)?;
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [group, path] = args.as_slice() else {
        return Err(
            "chime_measure posts|materials|loads|scan|search|dark|processes DIRECTORY".into(),
        );
    };
    let dir = Path::new(path);
    fs::create_dir_all(dir)?;
    match group.as_str() {
        "posts" => posts::run(dir),
        "materials" => posts::materials(dir),
        "loads" => loads::run(dir),
        "scan" => loads::scan(dir),
        "search" => search::run(dir),
        "dark" => dark::run(dir),
        "processes" => processes::run(dir),
        _ => Err("unknown group".into()),
    }
}
