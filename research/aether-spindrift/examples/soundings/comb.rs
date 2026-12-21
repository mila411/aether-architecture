use super::*;
const CELLS: usize = 8;

pub fn masks() {
    println!("case,mask,gap,amp,spread,primary,want1,actual1,want2,actual2,want3,actual3,want4,actual4,other,all,initial,loose,flight,ceiling,heat,input,escape,error");
    for (name, gap, amp, d) in [
        ("fixed", 32, 4., 0.125),
        ("bare", 32, 4., 0.125),
        ("dark", 32, 4., 0.125),
        ("weaker", 32, 3.5, 0.125),
        ("hot", 32, 6., 0.125),
        ("stock", 32, 6., 0.125),
        ("slow", 32, 4., 0.125),
        ("reverse", 32, 4., 0.125),
        ("thermal", 32, 4., 0.125),
        ("short", 24, 4., 0.125),
        ("long", 40, 4., 0.125),
        ("delay", 32, 4., 0.125),
        ("narrow", 32, 4., 1. / 32.),
        ("clear", 32, 4., 0.),
        ("faint", 32, 3., 1. / 64.),
    ] {
        for mask in 0..=u8::MAX {
            let mut law = Law {
                hops: if name == "slow" { 2 } else { 8 },
                ..Law::default()
            };
            law.foam.spread = d;
            if name == "thermal" {
                law.capture = Capture::Mix(0.)
            }
            let selected = |j: usize| mask & (1 << j) != 0;
            let n = CELLS * gap;
            let mut s = Sheet::new(n, law, 0);
            for j in 0..CELLS {
                if name == "fixed" || selected(j) {
                    s.sites[j * gap].loose = DOSE;
                }
                if name == "stock" {
                    s.sites[j * gap + gap / 2].loose = DOSE;
                }
            }
            let time = gap / 4;
            let mut lab = Lab::new(&s);
            let mut want = [mask; 5];
            for k in 1..=4 {
                want[k] = want[k - 1] & want[k - 1].rotate_right(1)
            }
            let mut actual = [0u8; 5];
            let mut extra = 0;
            for t in 0..=4 * time {
                let front = |i: usize| {
                    let j = i / gap;
                    let lit = i % gap == 0
                        && t == usize::from(name == "delay" && j % 2 == 1)
                        && (name != "dark" || selected(j));
                    let a = if name == "reverse" && j % 2 == 1 {
                        -amp
                    } else {
                        amp
                    };
                    (
                        if lit { flash(a) } else { Beam::OFF },
                        t != 0 || name != "fixed" || selected(j),
                    )
                };
                lab.tick(
                    &mut s,
                    front,
                    |i, e| {
                        if e.paid() {
                            let k = t / time;
                            let shifted = (i + n - k * gap / 2) % n;
                            if t % time == 0 && shifted % gap == 0 {
                                actual[k] |= 1 << (shifted / gap);
                            } else {
                                extra += 1
                            }
                        }
                    },
                    |_, _| {},
                );
            }
            let z = s.state();
            assert_eq!(
                lab.jobs,
                extra
                    + actual
                        .iter()
                        .map(|m| m.count_ones() as usize)
                        .sum::<usize>()
            );
            println!("{name},{mask},{gap},{amp},{d},{},{},{},{},{},{},{},{},{},{extra},{},{},{},{},{},{},{},{},{}",
        actual[0],want[1],actual[1],want[2],actual[2],want[3],actual[3],want[4],actual[4],
        lab.jobs,lab.initial.amount(),z.loose,z.flying,law.foam.ceiling(z.usable()),z.heat,lab.input,lab.out,lab.error);
        }
    }
}
