use super::Result;
use aether_optics::ether::{recorder::STEP, ring, Amplifier, World};
use std::io::{BufReader, BufWriter};
use std::process::{Child, Command, Stdio};

#[derive(Default)]
struct Children(Vec<Child>);

impl Drop for Children {
    fn drop(&mut self) {
        // Also covers partial startup, failed transfers and nonzero exits.
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn run(mut world: World, steps: usize, processes: usize, drive: Amplifier) -> Result<World> {
    if !(1..=8).contains(&processes) {
        return Err("use 1 to 8 processes".into());
    }
    if processes == 1 {
        world.advance_with(steps, STEP, drive)?;
        return Ok(world);
    }
    let mut children = Children::default();
    let mut streams = Vec::new();
    for _ in 0..processes {
        let mut child = Command::new(std::env::current_exe()?)
            .arg("__arc")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        streams.push((
            BufWriter::new(child.stdin.take().unwrap()),
            BufReader::new(child.stdout.take().unwrap()),
        ));
        children.0.push(child);
    }
    ring::advance_with(&mut world, &mut streams, steps, STEP, drive)?;
    drop(streams);
    for child in &mut children.0 {
        if !child.wait()?.success() {
            return Err("arc worker failed".into());
        }
    }
    children.0.clear();
    Ok(world)
}
