//! Embed plain, bounded CSV records in an offline report.
use crate::Check;
use std::io::{Read, Write};
use std::path::Path;

pub(super) fn table(docs: &Path, name: &str, sample: Option<(usize, usize)>) -> Check<String> {
    bounded(docs, name, sample, 1_000_000)
}

/// Fixed bound chosen by the caller for each recorded experiment.
pub(super) fn bounded(
    docs: &Path,
    name: &str,
    sample: Option<(usize, usize)>,
    limit: usize,
) -> Check<String> {
    let mut input = String::new();
    std::fs::File::open(docs.join(format!("{name}.csv")))?
        .take(limit as u64 + 1)
        .read_to_string(&mut input)?;
    // Plain unquoted CSV only. In particular no HTML end tag, entity,
    // JavaScript string delimiter or other executable text can enter.
    if input.len() > limit
        || !input
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"\n\r,_.-+?".contains(&c))
    {
        return Err(format!("invalid replay data in {name}").into());
    }
    let mut lines = input.lines();
    let header = lines.next().ok_or("missing replay header")?;
    let width = header.split(',').count();
    let mut out = String::new();
    out.push_str(header);
    out.push('\n');
    let mut count = 0;
    for row in lines {
        let fields = row.split(',').collect::<Vec<_>>();
        if fields.len() != width {
            return Err(format!("broken row in {name}").into());
        }
        if let Some((index, stride)) = sample {
            let step = fields
                .get(index)
                .ok_or("missing sampling step")?
                .parse::<usize>()?;
            if step % stride != 0 {
                continue;
            }
        }
        out.push_str(row);
        out.push('\n');
        count += 1;
    }
    if count == 0 {
        return Err(format!("empty replay table {name}").into());
    }
    Ok(out)
}

pub(super) fn compile(
    docs: &str,
    template: &str,
    names: &[&str],
    data: fn(&Path, &str) -> Check<String>,
) -> Check {
    let mut payload = String::new();
    for &table in names {
        payload.push('@');
        payload.push_str(table);
        payload.push('\n');
        payload.push_str(&data(Path::new(docs), table)?);
    }
    let page = template.replace("@@RECORDS@@", &payload);
    std::io::stdout().lock().write_all(page.as_bytes())?;
    Ok(())
}
