//! Input checks and edge-connected paths for material experiments.
//! All measurements use the solver's unquoted, finite CSV format.
use std::{fs, path::Path};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Table {
    pub name: String,
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

const DEFAULT_LABELS: &[&str] = &["background", "input", "station", "material", "leg"];

impl Table {
    pub fn read(path: &str) -> Result<Self> {
        Self::parse(Self::file_name(path)?, &fs::read_to_string(path)?)
    }

    pub fn file_name(path: &str) -> Result<&str> {
        let name = Path::new(path)
            .file_stem()
            .and_then(|v| v.to_str())
            .ok_or("need CSV filename")?;
        if !name
            .chars()
            .all(|v| v.is_ascii_alphanumeric() || matches!(v, '_' | '-'))
        {
            return Err("use simple alphanumeric filenames with - or _".into());
        }
        Ok(name)
    }

    pub fn parse(name: &str, s: &str) -> Result<Self> {
        Self::parse_with_labels(name, s, DEFAULT_LABELS)
    }

    pub fn parse_with_labels(name: &str, s: &str, labels: &[&str]) -> Result<Self> {
        let mut data = s
            .lines()
            .map(|line| line.split(',').map(str::to_owned).collect::<Vec<_>>());
        let header = data.next().ok_or("missing header")?;
        let rows: Vec<_> = data.collect();
        if rows.is_empty()
            || header
                .iter()
                .enumerate()
                .any(|(i, h)| h.is_empty() || header[..i].contains(h))
        {
            return Err("missing records or invalid header".into());
        }
        for row in &rows {
            if row.len() != header.len() {
                return Err("ragged data".into());
            }
            for (key, value) in header.iter().zip(row) {
                if labels.contains(&key.as_str()) {
                    if value.is_empty()
                        || !value.chars().all(|c| c.is_ascii_alphabetic() || c == '_')
                    {
                        return Err("invalid series name".into());
                    }
                } else if !value.parse::<f64>()?.is_finite() {
                    return Err("non-finite value".into());
                }
            }
        }
        Ok(Self {
            name: name.into(),
            header,
            rows,
        })
    }

    pub fn column(&self, name: &str) -> Result<usize> {
        self.header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("missing {name}").into())
    }

    pub fn groups(&self, name: &str) -> Result<impl Iterator<Item = &[Vec<String>]>> {
        let w = self.column(name)?;
        Ok(self.rows.chunk_by(move |a, b| a[w] == b[w]))
    }
}

pub fn number(value: &str) -> f64 {
    value.parse().expect("validated numeric column")
}

// Check the order and completeness before interpreting positions as
// neighbors. One cell is always the same pair of material triangles.
pub fn mesh_scale(t: &Table, rows: &[Vec<String>], area: &str) -> Result<usize> {
    let (x, y, half, j) = (
        t.column("x")?,
        t.column("y")?,
        t.column("triangle")?,
        t.column(area)?,
    );
    let s = [1, 2, 4]
        .into_iter()
        .find(|s| rows.len() == 24 * 14 * 2 * s * s)
        .ok_or("incomplete mesh")?;
    for (k, row) in rows.iter().enumerate() {
        if row[x].parse::<usize>()? != k / 2 % (24 * s)
            || row[y].parse::<usize>()? != k / 2 / (24 * s)
            || row[half].parse::<usize>()? != k % 2
            || number(&row[j]) <= 0.
        {
            return Err("invalid or unordered material elements".into());
        }
    }
    Ok(s)
}

// Find the largest field threshold for which some edge-connected
// region still spans the entire strip. Return a shortest witness at
// this threshold. This analysis has no access to the wave solver.
pub fn span(width: usize, field: &[f64]) -> (f64, Vec<usize>) {
    let find = |level: f64| {
        use std::collections::VecDeque;
        let mut queue = VecDeque::new();
        let mut pred = vec![None; field.len()];
        for i in (0..field.len()).step_by(width) {
            if field[i] >= level {
                queue.push_back(i);
                pred[i] = Some(i);
            }
        }
        while let Some(i) = queue.pop_front() {
            if i % width == width - 1 {
                let mut path = vec![i];
                let mut current = i;
                while !current.is_multiple_of(width) {
                    current = pred[current].expect("visited point");
                    path.push(current);
                }
                path.reverse();
                return Some(path);
            }
            for j in [i + 1, i.wrapping_sub(1), i + width, i.wrapping_sub(width)] {
                if j < field.len()
                    && (i / width == j / width || i % width == j % width)
                    && pred[j].is_none()
                    && field[j] >= level
                {
                    pred[j] = Some(i);
                    queue.push_back(j);
                }
            }
        }
        None
    };
    let mut levels = field.to_vec();
    levels.sort_unstable_by(f64::total_cmp);
    let end = levels.partition_point(|&v| find(v).is_some());
    let threshold = levels[end - 1];
    (threshold, find(threshold).expect("verified threshold"))
}
