use aether_ebb::{Standby, Stroke};
use aether_shuttle::{
    combined::{joint, Method},
    echo::Mirror,
};
use std::{
    env,
    io::Write,
    process::{Command, Stdio},
};

fn process(bin: &str, args: &[&str], input: &str) -> String {
    let path = env::current_exe().unwrap();
    let exe = path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("{bin}{}", env::consts::EXE_SUFFIX));
    let mut child = Command::new(exe)
        .env_clear()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success() && result.stderr.is_empty());
    String::from_utf8(result.stdout).unwrap()
}

pub fn standby(symbols: &str, native: bool, cmd: &[&str]) -> String {
    let mut service = Standby::new(Some(1)).unwrap();
    let answer = symbols
        .chars()
        .map(|x| {
            service.receive(match x {
                'W' => Stroke::Work,
                'T' => Stroke::Tick,
                _ => unreachable!(),
            })
        })
        .collect::<Vec<_>>()
        .join("+");
    if native {
        let actual = process("shuttle", cmd, "");
        assert_eq!(
            actual,
            symbols
                .chars()
                .map(|x| format!("{x}\n"))
                .collect::<String>()
        );
        let reply = process("ebb", &["standby", "1"], &actual);
        assert_eq!(reply.lines().collect::<Vec<_>>().join("+"), answer);
    }
    answer
}

pub fn delivery(native: bool) {
    println!("mirror,pitch,wire,decision");
    for id in super::echoes::RIGS {
        for k in [8, 12, 14, 16] {
            let w = joint(Mirror::named(id).unwrap(), Method::Ring, k, 256)
                .unwrap()
                .wire()
                .unwrap();
            let d = standby(w, native, &["wire", id, &k.to_string()]);
            println!("{id},{k},{w},{d}");
        }
    }
}
