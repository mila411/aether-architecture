#![forbid(unsafe_code)]
//! First-sheet trajectories, interventions and independent preparations.
trait Cell {
    fn put(&self, s: &mut String);
}
impl Cell for f64 {
    fn put(&self, s: &mut String) {
        use std::fmt::Write;
        assert!(self.is_finite());
        write!(s, "{self:e}").unwrap()
    }
}
impl Cell for usize {
    fn put(&self, s: &mut String) {
        use std::fmt::Write;
        write!(s, "{self}").unwrap()
    }
}
impl Cell for &str {
    fn put(&self, s: &mut String) {
        s.push_str(self)
    }
}
impl Cell for bool {
    fn put(&self, s: &mut String) {
        s.push(if *self { '1' } else { '0' })
    }
}
impl Cell for i8 {
    fn put(&self, s: &mut String) {
        use std::fmt::Write;
        write!(s, "{self}").unwrap()
    }
}
impl Cell for Option<f64> {
    fn put(&self, s: &mut String) {
        if let Some(v) = self {
            v.put(s)
        }
    }
}
macro_rules! row{
    ($out:expr,$first:expr $(,$v:expr)* $(,)?)=>{{
        let s:&mut String=&mut *$out;
        $crate::Cell::put(&$first,s);
        $(s.push(',');$crate::Cell::put(&$v,s);)*
        s.push('\n');
    }};
}
#[path = "book/files.rs"]
mod files;
#[path = "book/motion.rs"]
mod motion;
#[path = "book/relief.rs"]
mod relief;
#[path = "book/terminal.rs"]
mod terminal;
use aether_trestle::bench::{fresh, History};
use files::{save, MESHES};
fn main() {
    let (dir, sample) = files::arguments();
    let v = fresh(History::Bare).unwrap().0.speed;
    motion::run(&dir, sample, v);
    relief::run(&dir, sample, v);
    terminal::run(&dir, sample, v)
}
