//! The laboratory freezes a map, then steps aside. Neither graph nor
//! distance enters the future encounters or the optical propagation.
use super::{meet, next, Grain, Imprint, Law, Pair, Result, UNITS};
use std::collections::VecDeque;

const CUTS: [f64; 3] = [0.2, 0.4, 0.6];
const WINDOWS: [usize; 3] = [4, 16, 64];

struct Map(Vec<Vec<bool>>);

impl Map {
    fn read(pool: &[Grain], cut: f64) -> Self {
        let n = pool.len();
        let mut links = vec![vec![false; n]; n];
        for i in 0..n {
            for j in 0..i {
                let near = pool[i].overlap(&pool[j]).in_phase >= cut;
                links[i][j] = near;
                links[j][i] = near;
            }
        }
        Self(links)
    }

    fn distances(&self, sources: &[usize]) -> Vec<usize> {
        let mut distance = vec![usize::MAX; self.0.len()];
        let mut queue = VecDeque::from(sources.to_vec());
        for &i in sources {
            distance[i] = 0;
        }
        while let Some(i) = queue.pop_front() {
            for (j, &near) in self.0[i].iter().enumerate() {
                if near && distance[j] == usize::MAX {
                    distance[j] = distance[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        distance
    }

    fn shape(&self) -> Shape {
        let mut s = Shape::default();
        for (i, row) in self.0.iter().enumerate() {
            let d = self.distances(&[i]);
            let mut size = 0;
            for &k in &d {
                if k != usize::MAX {
                    s.diameter = s.diameter.max(k);
                    size += 1;
                }
            }
            s.largest = s.largest.max(size);
            s.reachable += size - 1;
            let neighbors: Vec<_> = row
                .iter()
                .enumerate()
                .filter_map(|(j, &v)| v.then_some(j))
                .collect();
            s.edges += neighbors.len();
            for (k, &a) in neighbors.iter().enumerate() {
                for &b in &neighbors[..k] {
                    s.wedges += 1;
                    s.closed += usize::from(self.0[a][b]);
                }
            }
        }
        s.edges /= 2;
        s.reachable /= 2;
        s
    }

    fn count(&self, pool: &[Grain], cut: f64) -> (usize, usize) {
        let (mut end, mut kept) = (0, 0);
        for i in 0..pool.len() {
            for j in 0..i {
                if pool[i].overlap(&pool[j]).in_phase >= cut {
                    end += 1;
                    kept += usize::from(self.0[i][j]);
                }
            }
        }
        (end, kept)
    }
}

#[derive(Default)]
struct Shape {
    edges: usize,
    largest: usize,
    reachable: usize,
    diameter: usize,
    wedges: usize,
    closed: usize,
}

#[derive(Default, Clone, Copy)]
struct Flow {
    near: usize,
    far: usize,
    t_near: f64,
    t_far: f64,
}

fn prepare(n: usize, seed: &mut u64, law: Law) -> Result<Vec<Grain>> {
    let mut pool = vec![Grain::new(UNITS)?; n];
    for _ in 0..64 * n {
        meet(&mut pool, next(seed, n), law)?;
    }
    Ok(pool)
}

pub(super) fn persistence() -> Result {
    println!("case,n,seed,cut,start,end,edges,largest,reachable,diameter,wedges,closed,edges_end,kept,near,far,t_near,t_far");
    for (name, imprint, selective) in [
        ("shared", Imprint::Shared, true),
        ("erased", Imprint::Shared, true),
        ("open", Imprint::Shared, false),
        ("own", Imprint::Own, true),
        ("silent", Imprint::None, true),
    ] {
        let law = Law {
            imprint,
            selective,
            ..Law::default()
        };
        for n in [16, 32, 64] {
            for trial in 1..=12 {
                let mut seed = trial;
                let mut pool = prepare(n, &mut seed, law)?;
                let maps = CUTS.map(|cut| Map::read(&pool, cut));
                let shapes = maps.each_ref().map(Map::shape);
                if name == "erased" {
                    pool.iter_mut().for_each(Grain::relax);
                }
                let mut start = 0;
                for end in WINDOWS {
                    let mut flow = [Flow::default(); CUTS.len()];
                    for _ in start * n..end * n {
                        let pair @ [i, j] = next(&mut seed, n);
                        let t = meet(&mut pool, pair, law)?.transmission;
                        for (map, f) in maps.iter().zip(&mut flow) {
                            if map.0[i][j] {
                                f.near += 1;
                                f.t_near += t;
                            } else {
                                f.far += 1;
                                f.t_far += t;
                            }
                        }
                    }
                    for (i, cut) in CUTS.into_iter().enumerate() {
                        let Shape {
                            edges,
                            largest,
                            reachable,
                            diameter,
                            wedges,
                            closed,
                        } = shapes[i];
                        let (edges_end, kept) = maps[i].count(&pool, cut);
                        let Flow {
                            near,
                            far,
                            t_near,
                            t_far,
                        } = flow[i];
                        println!("{name},{n},{trial},{cut},{start},{end},{edges},{largest},{reachable},{diameter},{wedges},{closed},{edges_end},{kept},{near},{far},{t_near:.12e},{t_far:.12e}");
                    }
                    start = end;
                }
            }
        }
    }
    Ok(())
}

// Let the first naturally firing grain(s) after a dark preparation
// illuminate the sample. No grain has a laboratory-assigned source role.
fn first_light(n: usize, seed: &mut u64) -> Result<(Vec<Grain>, Vec<usize>)> {
    let mut pool = prepare(
        n,
        seed,
        Law {
            light: false,
            ..Law::default()
        },
    )?;
    for _ in 0..n * 1024 {
        let pair = next(seed, n);
        let hit = meet(&mut pool, pair, Law::default())?;
        let sources: Vec<_> = pair
            .into_iter()
            .zip(hit.flashes)
            .filter_map(|(id, e)| e.map(|_| id))
            .collect();
        if !sources.is_empty() {
            return Ok((pool, sources));
        }
    }
    Err("no spontaneous light within the preparation bound")
}

// Cut the lamps after one event. Keep exchange, rotation and absorption.
// Every emitted unit must still be in the field or accounted for locally.
pub(super) fn pulse(indirect: bool) -> Result {
    const N: usize = 32;
    let trials = if indirect {
        println!("case,seed,end,two,far,heat_two,heat_far");
        201..=2248
    } else {
        println!("case,seed,n,sources,end,band,grains,absorbed,field");
        1..=32
    };
    for trial in trials {
        let mut saved = trial;
        let (world, sources) = first_light(N, &mut saved)?;
        let energy = |pool: &[Grain]| pool.iter().map(|g| g.balance().light).sum::<f64>();
        let initial = energy(&world);
        if initial <= 0. {
            return Err("empty launch");
        }
        let bands = Map::read(&world, 0.4)
            .distances(&sources)
            .into_iter()
            .map(|d| match d {
                0..=2 => d,
                usize::MAX => 4,
                _ => 3,
            })
            .collect::<Vec<_>>();
        let mut sizes = [0; 5];
        for &b in &bands {
            sizes[b] += 1;
        }
        for name in ["shared", "erased", "open"] {
            let mut pool = world.clone();
            let mut seed = saved;
            if name == "erased" {
                pool.iter_mut().for_each(Grain::relax);
            }
            let law = Law {
                light: false,
                selective: name != "open",
                ..Law::default()
            };
            let mut absorbed = [0.; N];
            let mut direct = [false; N];
            let mut start = 0;
            for end in WINDOWS {
                for _ in start * N..end * N {
                    let pair: Pair = next(&mut seed, N);
                    let m = meet(&mut pool, pair, law)?;
                    for (i, q) in pair.into_iter().zip(m.absorbed) {
                        absorbed[i] += q / initial;
                        direct[i] |= pair.iter().any(|j| sources.contains(j));
                    }
                }
                start = end;
                let mut heat = [0.; 5];
                for (&b, &q) in bands.iter().zip(&absorbed) {
                    heat[b] += q;
                }
                let field = energy(&pool) / initial;
                if (heat.iter().sum::<f64>() + field - 1.).abs() > 1e-10 {
                    return Err("unaccounted light");
                }
                if indirect {
                    if end == 16 {
                        // Both groups started at the same minimum direct
                        // coupling to the source. Neither can have received
                        // light directly, even via a weak contact.
                        let mut count = [0; 2];
                        let mut sum = [0.; 2];
                        for i in 0..N {
                            if !direct[i]
                                && bands[i] >= 2
                                && sources.iter().all(|&j| {
                                    world[i].overlap(&world[j]).in_phase <= 0.
                                        && (world[i].saturated() || world[j].saturated())
                                })
                            {
                                let g = usize::from(bands[i] > 2);
                                count[g] += 1;
                                sum[g] += absorbed[i];
                            }
                        }
                        let [a, b] = count;
                        let [x, y] = sum;
                        println!("{name},{trial},{end},{a},{b},{x:.12e},{y:.12e}");
                        break;
                    }
                    continue;
                }
                for (b, band) in ["source", "one", "two", "more", "unreachable"]
                    .into_iter()
                    .enumerate()
                {
                    println!(
                        "{name},{trial},{N},{},{end},{band},{},{:.12e},{field:.12e}",
                        sources.len(),
                        sizes[b],
                        heat[b]
                    );
                }
            }
        }
    }
    Ok(())
}
