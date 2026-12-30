#![forbid(unsafe_code)]
//! Two preparations of every instrument, including every failure.
#[path = "book/files.rs"]
mod files;
use aether_stylus::bench::{band, isolated, Fixture, Material, Watch, MARK};
use std::fmt::Write;

const Q: usize = 4;
const N: usize = 64 * Q * 16;

fn pair(f: Fixture) -> ([Watch; 2], usize) {
    let (j, twins) = f.build(Q).unwrap();
    let mut x = Vec::with_capacity(N + 1);
    let mut difference = 0;
    let a = isolated(j.clone(), twins[0], N, 0, |_, s, _| x.push(band(s.gap()))).unwrap();
    x.resize(N + 1, band(a.end.gap()));
    let b = isolated(j, twins[1], N, 0, |i, s, _| {
        if x[i] != band(s.gap()) {
            difference += 1
        }
    })
    .unwrap();
    if b.held > 0 {
        difference += x[b.held + 1..]
            .iter()
            .filter(|&&v| v != band(b.end.gap()))
            .count()
    }
    ([a, b], difference)
}
fn row(index: usize, f: Fixture, out: &mut String) {
    let ([a, b], diff) = pair(f);
    let mut free = f;
    free.material = free.material.free();
    let (j, twins) = free.build(Q).unwrap();
    let [u, v] = twins.map(|s| isolated(j.clone(), s, N, 0, |_, _, _| {}).unwrap());
    let open = if a.open > 0 {
        let (k, s) = f.build(Q).unwrap();
        isolated(k, s[0], N, a.open, |_, _, _| {}).unwrap()
    } else {
        a
    };
    let m = f.material;
    let all = [a, b, u, v].iter().all(|r| r.held > 0);
    let unmarked = u.d.peak() < MARK && v.d.peak() < MARK;
    let accurate = all
        && unmarked
        && a.first > a.x.loss
        && a.x.loss > 0
        && a.x.entries == 1
        && b.x.loss == 0
        && a.d.now < 0
        && b.d.now == 0
        && diff == 0
        && u.x.now == 0
        && v.x.now == 1;
    let returned = a.x.now == 1
        && a.held > 0
        && a.x.loss > 0
        && a.first > a.x.loss
        && a.next > a.open
        && a.open > 0
        && a.x.again > a.next
        && open.x.entries == 1
        && open.x.now == 0
        && u.x.entries == 1
        && u.x.now == 0;
    write!(
        out,
        "{index},{},{},{},{},{},{}",
        f.drive, m.mass, m.spring, m.drag, m.stop, m.play
    )
    .unwrap();
    for z in [a, b] {
        write!(
            out,
            ",{},{},{},{},{},{},{},{},{},{},{},{},{:.9},{:.9},{:.9}",
            z.held,
            z.first,
            z.open,
            z.next,
            z.x.loss,
            z.x.again,
            z.g.loss,
            z.g.again,
            z.d.first,
            z.d.loss,
            z.x.entries,
            z.g.entries,
            z.end.y[0] / MARK,
            z.end.gap() / MARK,
            z.end.y[2] / MARK
        )
        .unwrap()
    }
    writeln!(
        out,
        ",{diff},{:.9},{:.9},{:.9},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        a.low_before / MARK,
        a.d.peak() / MARK,
        open.end.y[0] / MARK,
        open.held,
        open.x.entries,
        open.x.now,
        u.x.now,
        u.x.entries,
        u.d.now,
        v.x.now,
        v.d.now,
        u.held,
        v.held,
        u8::from(unmarked),
        u8::from(accurate),
        u8::from(returned),
        u8::from(returned && open.held > 0 && u.held > 0),
        u8::from(returned && a.low_before < 0.)
    )
    .unwrap();
}
fn main() {
    let (dir, sample) = files::output();
    for (name, drive) in [("fall", 1.), ("strong", 2.5)] {
        let mut out=String::from("id,drive,m,k,f,K,play,H_rest,H_touch,H_open,H_next,H_loss,H_again,H_g_loss,H_g_again,H_d_first,H_d_loss,H_entries,H_g_entries,H_x,H_g,H_d,R_rest,R_touch,R_open,R_next,R_loss,R_again,R_g_loss,R_g_again,R_d_first,R_d_loss,R_entries,R_g_entries,R_x,R_g,R_d,g_differences,min_before,peak_d,cut_x,cut_rest,cut_entries,cut_band,free_x,free_entries,free_d,other_x,other_d,free_rest,other_rest,quiet,read,return,settled,crossed\n");
        let mut i = 0;
        for m in [0.03125, 0.0625, 0.125, 0.25, 0.5, 0.75, 1., 2., 4.] {
            for k in [0.125, 0.5, 2., 8., 16., 32.] {
                for f in [0.0625, 0.1875, 0.3125, 0.5] {
                    for stop in [8., 128., 512.] {
                        for play in [
                            0.15625, 0.25, 0.375, 0.625, 0.875, 1.125, 1.3125, 1.4375, 1.625,
                        ] {
                            i += 1;
                            if sample
                                && !(i % 379 == 0
                                    || (f == 0.3125
                                        && (play == 1.3125 || play == 0.25)
                                        && ((m == 0.125 && k == 0.125 && stop == 8.)
                                            || (m == 1. && k == 16. && stop == 512.))))
                            {
                                continue;
                            }
                            let mut t = Fixture::fall(Material::new(m, k * m, f * m, stop, play));
                            t.drive = drive;
                            row(i, t, &mut out);
                        }
                    }
                }
            }
        }
        assert_eq!(i, 5832);
        files::save(&dir, name, out)
    }
}
