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

fn stream(args: &[&str], input: &[i32]) -> Vec<String> {
    let mut child = command("weft", args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut writer = child.stdin.take().unwrap();
    for v in input {
        writeln!(writer, "{v}").unwrap();
    }
    drop(writer);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}
pub fn rises(native: bool) {
    use aether_weft::gaps::{Memory, Onset, Record};
    println!("case,rule,frames,light,physical,delivered,levels,rises");
    let lab = Lab::new(4).unwrap();
    for (case, start, path) in [
        ("fixed", 3, vec![]),
        ("replay", 3, vec![]),
        ("natural", 0, vec![23, 36, 23]),
        ("cross", 0, vec![28, 10, 23]),
        ("late", 0, vec![28, 10, 17, 5, 23]),
        ("lost", 0, vec![28, 10, 17, 5, 23]),
        ("return", 5, vec![]),
    ] {
        let mut frames = vec![start];
        let closed = path.is_empty();
        if closed {
            for _ in 0..5 {
                frames.push(lab.closed(*frames.last().unwrap()))
            }
        } else {
            frames.extend(path)
        }
        assert!(frames
            .windows(2)
            .all(|v| lab.row(v[0]).iter().any(|&(j, w)| j == v[1] && w > 0)));
        let light = frames[1..]
            .iter()
            .map(|&i| lab.frames()[i].light()[0])
            .collect::<Vec<_>>();
        let mut detector = Onset::default();
        let physical = light
            .iter()
            .filter_map(|&v| detector.sample(v).unwrap())
            .collect::<Vec<_>>();
        if native {
            assert_eq!(list(stream(&["rises"], &light)), list(&physical));
        }
        let mut arrivals = physical.clone();
        if case == "replay" {
            arrivals.push(arrivals[0])
        }
        if case == "lost" {
            arrivals.remove(1);
        }
        let judge = |kind, flag| {
            let mut memory = Memory::Empty;
            let mut answers = vec![];
            for &v in &arrivals {
                memory = memory.hear(kind, v).unwrap();
                answers.push(memory.verdict())
            }
            if native {
                assert_eq!(stream(&["gaps", flag], &arrivals), answers)
            }
            list(answers)
        };
        println!(
            "{case},{},{},{},{},{},{},{}",
            if closed { "closed" } else { "fresh" },
            list(frames),
            list(light),
            list(physical),
            list(&arrivals),
            judge(Record::Level, "levels"),
            judge(Record::Rise, "rises")
        );
    }
}
