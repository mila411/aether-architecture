//! Keep every balanced four-site packet from the working Riffle
//! sector, with its *earlier* assignment weight. Reuse the old lamps.
use crate::{cells, list};
use aether_riffle::shell::{lamp, Frame};
use aether_weft::{Cell, Material::Free, Ring};
use std::collections::BTreeMap;

fn lit(m: i32) -> Result<bool, &'static str> {
    lamp(i8::try_from(m).unwrap())
}
fn half(s: &Ring) -> Ring {
    // A single-site intervention, never used to resolve a tie in the model.
    let (left, side) = s.sites()[0].mobile().turn().split();
    let mut row = s.sites().iter().map(|s| s.mobile()).collect::<Vec<_>>();
    row[0] = left;
    for j in [1, 3] {
        row[j] = row[j].join(side).unwrap()
    }
    Ring::uniform(&row, Free).unwrap()
}
pub fn lamps() {
    let mut result = BTreeMap::<Frame, [usize; 7]>::new();
    let mut choices = vec![];
    for (i, u) in [1, 4, 6, 4, 1].into_iter().enumerate() {
        for (j, v) in [1, 2, 1].into_iter().enumerate() {
            choices.push((
                Cell::new([i as u16, 4 - i as u16, j as u16, 2 - j as u16]).unwrap(),
                u * v,
            ))
        }
    }
    for mut n in 0usize..15usize.pow(4) {
        let mut weight = 1;
        let c: [Cell; 4] = std::array::from_fn(|_| {
            let (x, w) = choices[n % 15];
            n /= 15;
            weight *= w;
            x
        });
        let Ok(key) = Frame::new(c.map(|x| ((x.light() + 8) / 2) as u8)) else {
            continue;
        };
        if key.sector() != 1 {
            continue;
        }
        let row = result.entry(key).or_default();
        let x = Ring::uniform(&c, Free).unwrap();
        let p = x.orbit(128).unwrap();
        let mut match_all = true;
        assert_eq!(x.balance().3, 2);
        for (t, u) in p.states().iter().enumerate() {
            let l = u.light();
            assert_eq!(u.balance(), x.balance());
            assert!(l.iter().all(|v| v.rem_euclid(2) == (t % 2) as i32));
            if t % 2 == 0 {
                assert_ne!(lit(l[0]).unwrap(), lit(l[2]).unwrap());
                assert_ne!(lit(l[1]).unwrap(), lit(l[3]).unwrap());
            } else {
                assert!(l.iter().all(|&v| lit(v).is_err()));
                match_all &= l[0] == l[2];
                if t == 1 {
                    assert_eq!(l[0], l[2]);
                    assert_eq!(l[1], l[3])
                }
            }
        }
        row[0] += 1;
        row[1] += weight;
        match p.period() {
            4 => row[2] += weight,
            12 => row[3] += weight,
            _ => panic!("unseen period"),
        }
        row[4] += usize::from(match_all) * weight;
        let cut = half(&x);
        assert_eq!(cut.balance(), x.balance());
        if cut.light().iter().any(|v| v % 2 != 0) {
            row[5] += weight
        }
        row[6] = row[6].max(p.entry());
    }
    println!("frame,populations,weight,period4,period12,odd_equal_across_orbit,mixed_after_one_site,max_entry");
    for (k, [n, w, a, b, v, h, m]) in result {
        assert_eq!(k.weight() as usize, w);
        println!("{k},{n},{w},{a},{b},{v},{h},{m}");
    }
}
pub fn dial() {
    println!("law,step,light,phase,old_lamps,cells,dipole");
    let a = Cell::new([1, 3, 2, 0]).unwrap();
    let b = Cell::new([1, 3, 1, 1]).unwrap();
    let c = Cell::new([0, 4, 2, 0]).unwrap();
    let x = Ring::uniform(&[a, b, c, c], Free).unwrap();
    let mut s = x.clone();
    for t in 0..=12 {
        for (label, v) in [("together", s.clone()), ("first_only", half(&s))] {
            let l = v.light();
            let lamps = list(l.iter().map(|&v| match lit(v) {
                Ok(true) => "on",
                Ok(false) => "off",
                Err(_) => "outside",
            }));
            println!(
                "{label},{t},{},{},{lamps},{},{}",
                list(&l),
                list(l.iter().map(|a| a.rem_euclid(2))),
                cells(&v),
                v.balance().3
            );
        }
        s = s.step();
    }
}
