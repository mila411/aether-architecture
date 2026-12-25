//! Concrete paths have a branch number at each collision. These are
//! witnesses of possibility. Frequencies come from separate enumerations.
use aether_ebb::{Standby, Stroke};
use aether_riffle::bed::{
    spent, Bed,
    Reaction::{self, *},
    HOLES, SOURCE,
};
use aether_riffle::four::{Ring, DARK};
use aether_riffle::{Field, Mixer, SIX};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

fn executable(name: &str) -> Command {
    let mut file = std::env::current_exe().unwrap();
    file.pop();
    file.pop();
    file.push(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    Command::new(file)
}

fn send(cmd: &mut Command) -> Vec<String> {
    let raw = cmd.output().unwrap();
    assert!(raw.status.success() && raw.stderr.is_empty());
    String::from_utf8(raw.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Demand each reply before the next input and before EOF.
fn exchange(cmd: &mut Command, input: &[String]) -> Vec<String> {
    let mut peer = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut write = peer.stdin.take().unwrap();
    let mut read = BufReader::new(peer.stdout.take().unwrap());
    let mut result = vec![];
    for line in input {
        writeln!(write, "{line}").unwrap();
        write.flush().unwrap();
        let mut s = String::new();
        assert!(read.read_line(&mut s).unwrap() > 0);
        result.push(s.trim_end().to_owned());
    }
    drop(write);
    assert!(peer.wait().unwrap().success());
    assert_eq!(read.read_line(&mut String::new()).unwrap(), 0);
    result
}

struct Case {
    label: &'static str,
    rule: Reaction,
    start: Field<6>,
    indices: &'static [u32],
}
impl Case {
    fn native(&self, command: &str) -> Vec<String> {
        let key = match self.rule {
            Three => "three",
            Two => "two",
            Four => "four",
            EitherThree => "either",
        };
        send(
            executable("riffle")
                .args([command, key, &self.start.to_string()])
                .args(self.indices.iter().map(u32::to_string)),
        )
    }
    fn run(&self, report: bool) -> (Bed, Vec<String>) {
        let gas = Mixer::new(SIX);
        let (mut bed, mut hits) = Bed::new(self.start, self.rule);
        let mut work = vec![];
        let mut field = self.start;
        let mut choice = String::from("start");
        for t in 0..=self.indices.len() {
            assert_eq!(bed.total(), self.start.counts());
            for _ in 0..hits.count_ones() {
                work.push(String::from("W"))
            }
            if report {
                let [p, n] = bed.active().counts();
                let amount = bed.total().iter().sum::<usize>() - p - n;
                let [k, h, e] = bed.active().energy();
                let sum: i8 = bed.active().light().into_iter().sum();
                assert_eq!(
                    e as usize + 4 * amount,
                    4 * bed.total().iter().sum::<usize>()
                );
                println!(
                    "{},{:?},{t},{choice},{field},{hits},{},{k},{h},{},{sum},{}",
                    self.label,
                    self.rule,
                    bed.active(),
                    4 * amount,
                    work.len()
                );
            }
            if let Some(&i) = self.indices.get(t) {
                choice = i.to_string();
                field = gas.branch(bed.active(), i).unwrap();
                hits = bed.step(&gas, i).unwrap();
            }
        }
        (bed, work)
    }
}

fn cases() -> Vec<Case> {
    let mut result = vec![];
    let mut add = |label, rule, start, indices| {
        result.push(Case {
            label,
            rule,
            start,
            indices,
        })
    };
    add("before", Three, SOURCE, &[0]);
    add("loop", Three, SOURCE, &[0, 12470, 12470, 12470]);
    add("drawing", Three, SOURCE, &[0, 8383]);
    add("launch", Three, SOURCE, &[0, 8929]);
    add("inverted", Three, SOURCE.inverted(), &[0, 8929]);
    add("unasked", Three, HOLES, &[8929]);
    add("elsewhere", Three, SOURCE, &[0, 3770, 16]);
    add("late", Three, SOURCE, &[0, 12470, 12470, 8929]);
    add("opposite", Three, SOURCE, &[0, 496]);
    add("travel", Three, SOURCE, &[0, 496, 0, 0, 0, 0]);
    add("original", Three, SOURCE, &[0, 8929, 0, 0, 0, 0]);
    add("symmetric", EitherThree, SOURCE, &[0, 922]);
    add("split", EitherThree, SOURCE, &[0, 1297, 11]);
    add("cheap", Two, SOURCE, &[0, 145]);
    add("early", Four, SOURCE, &[0]);
    result
}

pub fn paths() {
    println!("case,rule,step,branch,incoming,mask,mobile,optical,internal,bound,signed_sum,events");
    for case in cases() {
        case.run(true);
    }
}

fn show(lines: &[String]) -> String {
    if lines.is_empty() {
        "none".to_owned()
    } else {
        lines.join(".")
    }
}

pub fn wires(native: bool) {
    println!("case,view,rule,wire,replies,frame,balance");
    for case in cases() {
        let (bed, wire) = case.run(false);
        if native {
            assert_eq!(case.native("bind"), wire)
        }
        let light = bed.active().light();
        let message = light.map(|m| m.to_string()).join(" ");
        let flag = if case.rule == Three {
            let ans = if spent(light).unwrap() {
                "spent"
            } else {
                "open"
            };
            if native {
                let output = case.native("glow");
                assert_eq!(output, [message.as_str()]);
                assert_eq!(exchange(executable("riffle").arg("read"), &output), [ans]);
            }
            ans
        } else {
            "outside"
        };
        // A replacement receives the suffix after the first transfer,
        // even when that suffix is empty. The optical frame belongs to
        // a different reader. The standby never receives the frame.
        for (name, input) in [
            ("live", wire.as_slice()),
            ("fresh", wire.get(1..).unwrap_or_default()),
        ] {
            let mut client = Standby::new(None).unwrap();
            let out: Vec<_> = input
                .iter()
                .map(|_| client.receive(Stroke::Work).to_owned())
                .collect();
            if native {
                assert_eq!(
                    exchange(executable("ebb").args(["standby", "never"]), input),
                    out
                );
            }
            println!(
                "{},{name},{:?},{},{},{message},{flag}",
                case.label,
                case.rule,
                show(input),
                show(&out)
            );
        }
    }
}

pub fn readers(native: bool) {
    println!("control,step,level,compatible,mixed_likelihood");
    let chain = Ring::default();
    for name in ["mirror", "match", "quiet"] {
        let mut law = chain.at(DARK).unwrap();
        let mut wire = vec![];
        let mut answers = vec![];
        for j in 1..=8 {
            let level = if name == "quiet" || j % 2 == 0 { 0 } else { 4 };
            chain.advance(&mut law, |s| s.light()[0] == level).unwrap();
            let decision = if name == "quiet" { "mixed" } else { "both" };
            wire.push(level.to_string());
            answers.push(format!("{decision} {}", law.total()));
            println!("{name},{j},{level},{decision},{}", law.total());
        }
        if native {
            let actual = send(executable("riffle").args(["stream", name, "8"]));
            assert_eq!(actual, wire);
            assert_eq!(
                exchange(executable("riffle").arg("watch"), &actual),
                answers
            );
        }
    }
}

/// Each process sees only one raw signed sum. Pairing and a possible
/// one-step skew are applied to the recorded outputs by the laboratory.
pub fn lamps(native: bool) {
    use aether_riffle::shell::{Frame, Layout::Flight};
    let mut s = "5344".parse::<Frame>().unwrap();
    let mut inputs = [vec![], vec![]];
    let mut answers = [vec![], vec![]];
    for t in 0..9 {
        for (k, j) in [0, 2].into_iter().enumerate() {
            inputs[k].push(s.light()[j].to_string());
            answers[k].push(if s.lit()[j] {
                "lit".to_owned()
            } else {
                "dark".to_owned()
            });
        }
        s = Flight.branch(s, if t % 2 == 0 { 0 } else { 58 }).unwrap();
    }
    if native {
        for i in 0..2 {
            assert_eq!(
                exchange(executable("riffle").arg("lamp"), &inputs[i]),
                answers[i]
            );
        }
    }
    println!("step,lag,a,c,first,second,lit");
    for lag in 0..=1 {
        for t in 0..8 {
            let a = &answers[0][t];
            let c = &answers[1][t + lag];
            let lit = u8::from(a == "lit") + u8::from(c == "lit");
            println!(
                "{t},{lag},{},{},{a},{c},{lit}",
                inputs[0][t],
                inputs[1][t + lag]
            );
        }
    }
}
