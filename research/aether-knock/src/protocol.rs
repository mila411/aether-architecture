//! Small text protocol. These machines have no access to the experimental
//! geometry, a label or a counterfactual. One line in, one line out.
use crate::aperture::{read, Action, Reception, Sign, Writer};
use std::io::{self, BufRead, Write};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
    Trust,
    Renew,
    Listen,
    Echo,
    Abstain,
}
impl Rule {
    pub const ALL: [Rule; 5] = [
        Self::Trust,
        Self::Renew,
        Self::Listen,
        Self::Echo,
        Self::Abstain,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Trust => "trust",
            Self::Renew => "renew",
            Self::Listen => "listen",
            Self::Echo => "echo",
            Self::Abstain => "abstain",
        }
    }
}
pub enum Machine {
    Judge {
        rule: Rule,
        first: Option<i32>,
        extra: bool,
    },
    Source(Writer),
    Reader,
}
pub fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}
pub fn numbers<const N: usize>(s: &str) -> io::Result<[i32; N]> {
    let mut fields = s.split_whitespace();
    let mut a = [0; N];
    for n in &mut a {
        *n = fields
            .next()
            .ok_or_else(|| invalid("short record"))?
            .parse()
            .map_err(|_| invalid("expected a signed integer"))?;
    }
    if fields.next().is_some() {
        return Err(invalid("long record"));
    }
    Ok(a)
}

impl Machine {
    pub fn new(args: &[&str]) -> io::Result<Self> {
        match args {
            ["watch", kind] => Ok(Self::Judge {
                rule: Rule::ALL
                    .into_iter()
                    .find(|r| r.name() == *kind)
                    .ok_or_else(|| invalid("unknown rule"))?,
                first: None,
                extra: false,
            }),
            ["write", "+"] => Ok(Self::Source(Writer::new(Sign::Plus))),
            ["write", "-"] => Ok(Self::Source(Writer::new(Sign::Minus))),
            ["read"] => Ok(Self::Reader),
            _ => Err(invalid("unknown instrument")),
        }
    }
    /// Boolean is terminal. A writer prints the two actual offers, never
    /// recovers a clock value from a header and carries no site counter.
    pub fn step(&mut self, s: &str) -> io::Result<(String, bool)> {
        let word = match self {
            Self::Judge { rule, first, extra } => {
                let [x, _, a, b] = numbers(s)?;
                first.get_or_insert(x);
                match (*extra, a == 0 && b == 0, *rule) {
                    (true, true, _) => "keep",
                    (true, false, _) => "replace",
                    (_, true, _) => "wait",
                    (_, _, Rule::Trust) => "keep",
                    (_, _, Rule::Renew) => "replace",
                    (_, _, Rule::Listen) => {
                        *extra = true;
                        "wait"
                    }
                    (_, _, Rule::Abstain) => "?",
                    (_, _, Rule::Echo) => {
                        if a != 0 && first.and_then(i32::checked_neg) == Some(a) && b == 0 {
                            "keep"
                        } else {
                            "replace"
                        }
                    }
                }
            }
            Self::Reader => match read(numbers(s)?) {
                Reception::Wait => "wait",
                Reception::Conflict => "!",
                Reception::Read(sign) => sign.word(),
            },
            Self::Source(writer) => {
                let reply = writer.act(numbers(s)?);
                let last = matches!(reply, Action::Last(_));
                return match reply {
                    Action::Send(x) | Action::Last(x) => Ok((
                        format!("{} {} {}", if last { "last" } else { "send" }, x.a, x.b),
                        last,
                    )),
                    Action::Stop => Ok(("stop".into(), true)),
                };
            }
        };
        Ok((word.to_owned(), word != "wait"))
    }
}
pub fn serve(mut machine: Machine, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    for line in input.lines() {
        let (reply, done) = machine.step(&line?)?;
        writeln!(output, "{reply}")?;
        output.flush()?;
        if done {
            break;
        }
    }
    Ok(())
}
