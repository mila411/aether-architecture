//! Child processes are local. The driver routes ports and observes replies.
//! Only counts enter a cell, only signed readings enter a judge, and only
//! W enters a standby. EOF never supplies a decision.
use crate::list;
use aether_ebb::{Standby, Stroke};
use aether_weft::{
    evidence::{Eye, Lab},
    harvest::Sweep,
    relay, Cell,
    Material::{Clasp, Free},
    Ring, EMPTY,
};
use std::{
    collections::VecDeque,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdout, Command, Stdio},
};
fn command(name: &str, args: &[&str]) -> Command {
    let mut file = std::env::current_exe().unwrap();
    file.pop();
    file.pop();
    file.push(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let mut c = Command::new(file);
    c.args(args).env_clear();
    c
}
fn batch(args: &[&str]) -> Vec<String> {
    let output = command("weft", args).output().unwrap();
    assert!(output.status.success() && output.stderr.is_empty());
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}
struct Live {
    child: Child,
    read: BufReader<ChildStdout>,
}
impl Live {
    fn new(name: &str, args: &[&str]) -> Self {
        let mut child = command(name, args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let read = BufReader::new(child.stdout.take().unwrap());
        Self { child, read }
    }
    fn answer(&mut self, request: Option<&str>) -> String {
        if let Some(s) = request {
            let pipe = self.child.stdin.as_mut().unwrap();
            writeln!(pipe, "{s}").unwrap();
            pipe.flush().unwrap();
        }
        let mut word = String::new();
        assert!(self.read.read_line(&mut word).unwrap() > 0);
        word.trim_end().to_owned()
    }
    fn finish(mut self) {
        drop(self.child.stdin.take());
        assert_eq!(self.read.read_line(&mut String::new()).unwrap(), 0);
        assert!(self.child.wait().unwrap().success())
    }
}
impl Drop for Live {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
pub fn wires(native: bool) {
    println!(
        "case,delivery,site,incoming,outgoing,capture,release,local,eye,pending,lost2,account2"
    );
    for (case, word, lifo, loss) in [
        ("queue", "ahqqqqq", false, false),
        ("stack", "ahqqqqq", true, false),
        ("two", "ahqqqqh", false, false),
        ("drop", "ahqqqqq", false, true),
        ("hole", "a.qqqqq", false, false),
    ] {
        let x = Ring::prepare(word, Clasp).unwrap();
        let mut nodes = x.sites().to_vec();
        let mut pq = VecDeque::new();
        let mut lost = 0;
        let mut peers = vec![];
        if native {
            for s in &nodes {
                peers.push(Live::new("weft", &["peer", &s.mobile().to_string()]))
            }
        }
        let width = nodes.len();
        for k in 0..width + 42 {
            let (dest, incoming) = if k < width {
                (k, EMPTY)
            } else if let Some(v) = if lifo { pq.pop_back() } else { pq.pop_front() } {
                v
            } else {
                break;
            };
            let pulse = relay::node(nodes[dest], incoming).unwrap();
            nodes[dest] = pulse.site;
            let response = format!(
                "{} {} {} {} {}",
                pulse.side,
                pulse.capture,
                u8::from(pulse.release),
                pulse.site.mobile(),
                pulse.site.pocket().code()
            );
            let mut flow = pulse.side;
            if native {
                let text = incoming.to_string();
                let answer = peers[dest].answer((k >= width).then_some(&text));
                assert_eq!(answer, response);
                flow = answer
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse::<Cell>()
                    .unwrap();
            }
            if flow != EMPTY {
                for j in [(dest + 1) % width, (dest + width - 1) % width] {
                    if loss && k == 0 && j == width - 1 {
                        lost += flow.energy2()
                    } else {
                        pq.push_back((j, flow))
                    }
                }
            }
            let sum = nodes.iter().map(|s| s.energy2()).sum::<u32>()
                + pq.iter().map(|(_, v)| v.energy2()).sum::<u32>()
                + lost;
            assert_eq!(sum, x.energy2());
            println!(
                "{case},{},{dest},{incoming},{},{},{},{},{},{},{lost},{sum}",
                k as i32 + 1 - width as i32,
                pulse.side,
                pulse.capture,
                u8::from(pulse.release),
                pulse.site.mobile(),
                pulse.site.pocket().code(),
                pq.len()
            );
        }
        for child in peers {
            child.finish()
        }
    }
}
pub fn judges(native: bool) {
    println!("case,sample,reading,verdict,closed,fresh,total");
    let lab = Lab::new(4).unwrap();
    for (name, word) in [
        ("return", "abab"),
        ("fixed", "aabb"),
        ("dark", "aaaa"),
        ("fresh", "aaaa"),
        ("missed", "abab"),
    ] {
        let mut x = Ring::prepare(word, Free).unwrap();
        let mut tape: Vec<_> = (0..8)
            .map(|_| {
                x = x.step();
                x.light()[0].to_string()
            })
            .collect();
        if native {
            let actual = batch(&["shine", word, "point", "8"]);
            assert_eq!(tape, actual);
            tape = actual
        }
        if name == "fresh" {
            tape = vec!["0".to_owned(), "4".to_owned()]
        }
        if name == "missed" {
            tape = vec![tape[1].clone(), tape[4].clone()]
        }
        let mut child = native.then(|| Live::new("weft", &["judge", "4", "point"]));
        let mut b = lab.start();
        for (k, v) in tape.iter().enumerate() {
            b = lab.observe(&b, Eye::Point, &[v.parse().unwrap()]).unwrap();
            let (p, q) = b.masses();
            let verdict = match p.cmp(&q) {
                std::cmp::Ordering::Equal => "tie",
                std::cmp::Ordering::Greater => "leans-closed",
                _ if p == 0 => "fresh-only",
                _ => "leans-fresh",
            };
            if let Some(c) = &mut child {
                assert_eq!(
                    c.answer(Some(v)),
                    format!("{verdict} {p} {q} {}", b.total())
                )
            }
            println!("{name},{},{v},{verdict},{p},{q},{}", k + 1, b.total());
        }
        if let Some(c) = child {
            c.finish()
        }
    }
}
pub fn standby(native: bool) {
    println!("case,initial,mask,physical,delivered,reply,original_calls");
    for (case, word, mask) in [
        ("all", "aaabbab", "1111111"),
        ("absent", "aaabbab", "1111101"),
        ("last", "aaabbab", "0000100"),
        ("none", "aaabbab", "0000000"),
        ("lost", "aaabbab", "1111111"),
        ("twice", "abababa", "1111111"),
        ("restart", "abababa", "1111111"),
        ("replay", "aaabbab", "1111111"),
    ] {
        let r = Sweep::new(word, mask).unwrap();
        let mut input = vec!["W".to_owned(); r.hits.len()];
        if native {
            let actual = batch(&["work", word, mask, "48"]);
            assert_eq!(actual, input);
            input = actual;
        }
        if case == "lost" {
            input.clear()
        }
        if case == "replay" {
            input.push(input[0].clone())
        }
        let peer = || native.then(|| Live::new("ebb", &["standby", "never"]));
        let mut child = peer();
        let mut live = Standby::new(None).unwrap();
        let mut answer = vec![];
        for (i, v) in input.iter().enumerate() {
            if case == "restart" && i == 1 {
                if let Some(c) = child.take() {
                    c.finish()
                }
                child = peer();
                live = Standby::new(None).unwrap();
            }
            let expected = live.receive(Stroke::Work);
            if let Some(c) = &mut child {
                assert_eq!(c.answer(Some(v)), expected)
            }
            answer.push(expected);
        }
        if let Some(c) = child {
            c.finish()
        }
        println!(
            "{case},{word},{mask},{},{},{},{}",
            r.hits.len(),
            input.len(),
            if answer.is_empty() {
                "silent".to_string()
            } else {
                list(&answer)
            },
            answer.iter().filter(|&&v| v == "original").count()
        );
    }
}
