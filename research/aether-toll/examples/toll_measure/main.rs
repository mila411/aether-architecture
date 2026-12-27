#![forbid(unsafe_code)]
//! Deterministic laboratory records. No tally below is an apparatus input.
mod evidence;
mod memory;
#[path = "../probes/mod.rs"]
mod probes;
mod processes;
mod returns;
mod weak;

use std::{env, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const GRIDS: [usize; 6] = [128, 256, 512, 1024, 2048, 4096];
fn number(x: Option<f64>) -> String {
    x.map_or("-".to_string(), |v| format!("{v:.12}"))
}

fn save(dir: &Path, name: &str, s: String) -> Result<()> {
    let mut rows = s.lines();
    let n = rows.next().ok_or("missing header")?.split(',').count();
    if rows.clone().next().is_none()
        || rows.clone().any(|line| {
            line.split(',').count() != n
                || line
                    .split(',')
                    .any(|v| v.is_empty() || v.parse::<f64>().is_ok_and(|x| !x.is_finite()))
        })
    {
        return Err(format!("invalid record in {name}").into());
    }
    let file = dir.join(format!("{name}.csv"));
    if file.exists() {
        return Err(format!("refusing to replace {name}.csv").into());
    }
    println!("{name} {}", rows.count());
    fs::write(file, s)?;
    Ok(())
}
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [group, path] = args.as_slice() else {
        return Err("toll_measure GROUP FRESH_DIRECTORY".into());
    };
    let root = Path::new(path);
    fs::create_dir_all(root)?;
    match group.as_str() {
        "evidence" => evidence::gather(root),
        "returns" => returns::gather(root),
        "weak" => weak::gather(root),
        "memory" => memory::gather(root),
        "search" => memory::search(root),
        "processes" => processes::gather(root),
        _ => Err("unknown group".into()),
    }
}
