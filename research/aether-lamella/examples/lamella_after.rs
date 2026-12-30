#![forbid(unsafe_code)]
//! Longer continuations and conservative budgets for all subsequent steps.
#[path = "book/files.rs"]
mod files;
#[path = "book/record.rs"]
mod record;
#[path = "book/screen.rs"]
mod screen;
use aether_lamella::{
    cases::{prepare, CASES},
    MESHES,
};
fn main() {
    let (dir, sample) = files::output();
    let mut b = record::Book::new(sample);
    for case in CASES {
        for q in MESHES {
            for duration in [192, 800] {
                if q > 32 && (duration == 800 || !matches!(case, "firm" | "soft")) {
                    continue;
                }
                let mut t = prepare(case, q, "mixed", "normal").unwrap();
                t.duration = duration;
                b.run(case, "normal", t, q == 2 && duration == 192);
            }
        }
    }
    b.save(&dir, ["after", "changes", "bounds"]);
}
