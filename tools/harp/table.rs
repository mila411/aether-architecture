//! Strict unquoted ASCII records shared by the independent archive readers.
use std::collections::BTreeMap;
pub(super) type Row<'a> = BTreeMap<&'a str, &'a str>;

pub(super) fn iter(text: &str) -> impl Iterator<Item = Row<'_>> {
    let mut lines = text.lines();
    let keys = lines.next().unwrap().split(',');
    let count = keys.clone().count();
    lines.map(move |line| {
        let fields = line.split(',');
        assert_eq!(fields.clone().count(), count);
        let row: Row = keys.clone().zip(fields).collect();
        assert_eq!(row.len(), count);
        row
    })
}
pub(super) fn rows(text: &str, expected: usize) -> Vec<Row<'_>> {
    let data: Vec<_> = iter(text).collect();
    assert_eq!(data.len(), expected);
    data
}
#[track_caller]
pub(super) fn n(r: &Row<'_>, key: &str) -> usize {
    r[key].parse().unwrap()
}
#[track_caller]
pub(super) fn x(r: &Row<'_>, key: &str) -> f64 {
    let v = r[key].parse::<f64>().unwrap();
    assert!(v.is_finite());
    v
}
#[track_caller]
pub(super) fn close(a: f64, b: f64, t: f64) {
    assert!((a - b).abs() <= t, "{a:e} vs {b:e}, tolerance {t:e}")
}
