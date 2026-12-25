#![forbid(unsafe_code)]
mod light;
mod paths;
mod work;

fn mark(t: Option<f64>) -> String {
    t.map_or("none".to_owned(), |x| format!("{x:.9}"))
}
fn execute(bin: &str, args: &[&str], input: &str) -> String {
    use std::{
        env,
        io::Write,
        process::{Command, Stdio},
    };
    let mut path = env::current_exe().unwrap();
    path.pop();
    path.pop();
    path.push(format!("{bin}{}", env::consts::EXE_SUFFIX));
    assert!(input.len() < 1024);
    let mut p = Command::new(path)
        .args(args)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let r = p.wait_with_output().unwrap();
    assert!(r.status.success() && r.stderr.is_empty());
    String::from_utf8(r.stdout).unwrap()
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 1);
    match args[0].as_str() {
        "profiles" => light::profiles(),
        "emitters" => light::emitters(),
        "orders" => light::orders(),
        "equivalence" => light::equivalence(),
        "masses" => light::masses(),
        "echo" => light::echo(),
        "arrivals" => light::arrivals(),
        "ports" => light::ports(false),
        "responses" => paths::responses(),
        "lengths" => paths::lengths(),
        "pinned" => paths::pinned(),
        "drag" => paths::drag(),
        "turns" => work::turns(),
        "ends" => work::ends(),
        "wall" => work::wall(),
        "corners" => work::corners(),
        "bounds" => work::bounds(),
        "map" => work::map(),
        "projection" => work::projection(),
        "constant" => work::constant(),
        "race" => work::race(),
        "replica" => work::replica(),
        "response" => work::response(),
        "delivery" => work::delivery(false),
        "ports-native" => light::ports(true),
        "delivery-native" => work::delivery(true),
        _ => panic!("expected one of the table names in docs/crease/README.md"),
    }
}
