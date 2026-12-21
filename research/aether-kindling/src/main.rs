#![forbid(unsafe_code)]
mod service;
fn main() -> std::io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--material") => service::serve(),
        Some("services") => service::audit(true),
        Some("load") => service::returned::report(true),
        Some("load_local") => service::returned::report(false),
        Some("survey") => service::returned::survey(),
        Some("local") => service::audit(false),
        _ => Err(std::io::Error::other("expected services or local")),
    }
}
