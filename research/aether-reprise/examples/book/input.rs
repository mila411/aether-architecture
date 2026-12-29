//! Optical input saved by Witness. Treat missing planes as exactly dark.
//! The reader checks the histories before any mechanical experiment.
use aether_harp::{Lamp, Sum, C};
use std::{fs, path::Path};
pub const HIST: [&str; 4] = ["live", "once", "late", "bare"];
pub struct Road {
    pub name: String,
    pub n: usize,
    pub start: Lamp,
    pub planes: Vec<[f64; 4]>,
    pub last: usize,
    pub next: usize,
    pub hit: [usize; 4],
    pub side: [i8; 4],
}
impl Road {
    pub fn base(&self) -> bool {
        self.name == "base" && self.n == 64
    }
    pub fn key(&self) -> String {
        format!("{},{}", self.name, self.n)
    }
    fn dark(&mut self) {
        let p = &self.planes;
        let lit = |e: &[f64; 4]| e.iter().any(|v| *v > 0.);
        if let Some(begin) = p.iter().position(|e| e[1] != e[2]) {
            self.last = begin + p[begin..].iter().take_while(|e| lit(e)).count() - 1;
            self.next = (self.last + 1..p.len())
                .find(|&k| lit(&p[k]))
                .unwrap_or(p.len());
            assert!(self.next > self.last + 1);
        } else {
            assert_eq!(self.name, "narrow")
        }
    }
}
pub fn read(dir: &Path) -> Vec<Road> {
    let roads = fs::read_to_string(dir.join("roads.csv")).unwrap();
    let planes = fs::read_to_string(dir.join("planes.csv")).unwrap();
    assert_eq!(roads.lines().next().unwrap(),"case,n,past,dose,tap,opening,valid,press,change,difference,free,impact,stop,disconnect,replace,light,axial,R,T,strain,heat,loaded_error,road_error,momentum_error,work_error,unresolved,absorbed");
    assert_eq!(
        planes.lines().next().unwrap(),
        "case,n,k,live,once,late,bare"
    );
    let mut lines = planes
        .lines()
        .skip(1)
        .map(|s| s.split(',').collect::<Vec<_>>())
        .peekable();
    let rows = roads
        .lines()
        .skip(1)
        .map(|s| s.split(',').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert_eq!(rows.len() % 4, 0);
    let mut list = Vec::new();
    for batch in rows.chunks_exact(4) {
        let name = batch[0][0];
        let n = batch[0][1].parse::<usize>().unwrap();
        assert!((8..=384).contains(&n) && n % 8 == 0);
        let dose = batch[0][3].parse::<f64>().unwrap();
        let mut t = Road {
            name: name.to_owned(),
            n,
            start: Lamp {
                axial: -dose / C,
                spin: 0.,
            },
            planes: vec![[0.; 4]; 48 * n + 1],
            last: 0,
            next: 0,
            hit: [0; 4],
            side: [0; 4],
        };
        let mut last = 0;
        while let Some(r) = lines.peek() {
            assert_eq!(r.len(), 7);
            if r[0] != name || r[1] != batch[0][1] {
                break;
            }
            let k = r[2].parse().unwrap();
            assert!(k > last && k <= 48 * n);
            last = k;
            for (v, bits) in t.planes[k].iter_mut().zip(&r[3..]) {
                *v = f64::from_bits(u64::from_str_radix(bits, 16).unwrap());
                assert!(v.is_finite() && *v >= 0.);
            }
            assert!(t.planes[k].iter().any(|x| *x > 0.));
            lines.next();
        }
        assert!(last > 0);
        t.dark();
        for (i, r) in batch.iter().enumerate() {
            assert_eq!(r.len(), 27);
            assert_eq!(
                (r[0], r[1], r[2], r[3], r[6]),
                (name, batch[0][1], HIST[i], batch[0][3], "1")
            );
            let sum = t.planes.iter().map(|e| e[i]).collect::<Sum>().get();
            assert!((sum - r[26].parse::<f64>().unwrap()).abs() < 1e-14);
            t.hit[i] = r[11].parse().unwrap();
            t.side[i] = match r[12] {
                "LIP" => -1,
                "ROOF" => 1,
                "-" => 0,
                _ => panic!("invalid contact"),
            };
        }
        list.push(t)
    }
    assert!(lines.next().is_none());
    list
}
