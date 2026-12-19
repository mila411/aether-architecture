//! Run an optical reader with actual pipes. Drain both output streams
//! while feeding the input, even when the reader replies line by line.
use std::{
    io::{ErrorKind, Write},
    process::{Command, Output, Stdio},
    thread,
};

pub fn pipe(command: &mut Command, bytes: &[u8]) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    thread::scope(|scope| {
        let writer = scope.spawn(move || input.write_all(bytes));
        let out = child.wait_with_output().unwrap();
        if let Err(e) = writer.join().unwrap() {
            // Bad options or an invalid header can end a reader before
            // its parent has written even one byte. Only an explicit CLI
            // rejection permits that. Never mask a crash or short success.
            assert!(
                e.kind() == ErrorKind::BrokenPipe
                    && out.status.code() == Some(1)
                    && out.stderr.starts_with(b"sea: "),
                "stdin failed ({e}) for {command:?} with {} and stderr {}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            );
        }
        out
    })
}
