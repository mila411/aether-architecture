use super::*;

struct Run {
    a: Vec<Meeting>,
    b: Vec<Meeting>,
    returning_a: Vec<Meeting>,
    returning_b: Vec<Meeting>,
    active: Vec<usize>,
    payers: Vec<usize>,
    cost: f64,
    removed: f64,
    outputs: f64,
    remaining: f64,
    drift: f64,
}
fn trace(mut w: World, slots: usize, control: &str) -> Run {
    let law = w.material.law;
    let map = w.bonds;
    let across = map.index(0, WIDTH / 2);
    let entry = if map.wiring == Wiring::Splice {
        DEPTH / 2
    } else {
        0
    };
    let upstream = map.index((entry + DEPTH - WIDTH / 2) % DEPTH, WIDTH / 2);
    let (source_a, source_b) = match map.wiring {
        Wiring::Ring => (across, across),
        Wiring::Advance | Wiring::Splice => (upstream, upstream),
        Wiring::Reciprocal => (upstream, map.index(WIDTH / 2, WIDTH / 2)),
    };
    let donor = map.index((entry + DEPTH - WIDTH) % DEPTH, 0);
    let mut r = Run {
        a: vec![],
        b: vec![],
        returning_a: vec![],
        returning_b: vec![],
        active: vec![],
        payers: vec![],
        cost: w.energy(),
        removed: 0.,
        outputs: 0.,
        remaining: 0.,
        drift: 0.,
    };
    for t in 0..slots {
        let mut active = 0;
        let mut payers = 0;
        w.inspect(false, |i, c| {
            if i == 0 {
                r.a.push(c);
            }
            if i == across {
                r.b.push(c);
            }
            if i == source_a {
                r.returning_a.push(c);
            }
            if i == source_b {
                r.returning_b.push(c);
            }
            active += usize::from(law.energy(c.after) > law.stiffness);
            payers += usize::from(c.paid > 0.);
            r.outputs += c.paid;
        });
        r.active.push(active);
        r.payers.push(payers);
        match control {
            "free" => {}
            "opening" => {
                if t < 10 {
                    r.removed += w.collect(0)
                }
            }
            "first" => {
                if t == 0 {
                    r.removed += w.collect(0)
                }
            }
            "all_out" => r.removed += w.collect(0),
            "late_out" => {
                if t >= 10 {
                    r.removed += w.collect(0)
                }
            }
            "foreign" => {
                if t < 10 {
                    r.removed += w.collect(donor)
                }
            }
            "home" => {
                if t == 23 {
                    r.removed -= w.replace(0, Rotor::default())
                }
            }
            "reflected" => {
                if t == 23 {
                    r.removed -= w.replace(0, invert(w.motion()[0]))
                }
            }
            "near" | "far" | "all" | "flip_all" => {
                if t == 22 {
                    for j in 0..map.depth {
                        let i = map.index(j, WIDTH / 2);
                        if control == "near" && i != across || control == "far" && i != upstream {
                            continue;
                        }
                        let value = if control == "flip_all" {
                            invert(w.motion()[i])
                        } else {
                            Rotor::default()
                        };
                        r.removed -= w.replace(i, value);
                    }
                }
            }
            "absent" => {
                if t == 23 {
                    for j in 0..map.depth {
                        r.removed -= w.replace(map.index(j, 0), Rotor::default())
                    }
                }
            }
            "new_out" => {
                if t == 39 {
                    r.removed += w.collect(0)
                }
            }
            "incident" => {
                if t >= 23 {
                    r.removed -= w.illuminate(0, Light::DARK)
                }
            }
            _ => unreachable!(),
        }
        r.remaining = w.energy();
        r.drift = r
            .drift
            .max((r.cost - r.remaining - r.outputs - r.removed).abs());
    }
    assert!(r.drift < 2e-10);
    r
}

pub fn causes(table: &str) {
    match table{
        "intervene"=>return intervene(),
        "tied"=>return tied(),
        "elsewhere"=>return elsewhere(),
        "sparks"=>return sparks(),
        "local"=>return local(),
        "episodes"=>println!("load,place,entry,end,turn,extent,net,peak,payments,work"),
        "paths"=>println!("load,place,t,a,b,out_a,out_b,phase,rate,arc,energy,crest,paid,active,payers"),
        "routes"=>println!("load,route,slots,first_in,first_code,first_before,first_after,first_out,first_work,lit,paid,turn,undisturbed,reverse,supply,escape,final,error"),
        "cuts"=>println!("load,route,cut,slots,first_in,first_code,first_after,first_out,first_work,same_layer_turn,a_side_turn,b_side_turn,entry_turn,renewal,payment,work,peak,supply,removed,escape,final,error"),
        _=>unreachable!()
    }
    for load in LOADS {
        let m = mat(load);
        let reference = watch(&mut ring(m), END);
        for wire in WIRES {
            if matches!(table, "episodes" | "paths") && wire != Wiring::Ring {
                continue;
            }
            let world = World::uniform(Bonds::stack(wire), m, start());
            let clean = trace(world.clone(), END, "free");
            let a = &clean.a;
            let tag = route(wire);
            match table {
                "episodes" | "paths" => {
                    for (key, h) in [("A", a), ("B", &clean.b)] {
                        if table == "episodes" {
                            for e in episodes(m.law, h) {
                                println!(
                                    "{load},{key},{},{},{},{},{},{},{},{}",
                                    e.entry,
                                    index(e.end),
                                    index(e.complete),
                                    e.extent,
                                    e.net,
                                    e.peak,
                                    e.payments,
                                    e.work
                                );
                            }
                        } else {
                            for (t, c) in h.iter().enumerate() {
                                println!(
                                    "{load},{key},{t},{},{},{},{},{},{},{},{},{},{},{},{}",
                                    c.rays.a,
                                    c.rays.b,
                                    c.out.a,
                                    c.out.b,
                                    c.after.q,
                                    c.after.p,
                                    c.arc,
                                    m.law.energy(c.after),
                                    c.crest,
                                    c.paid,
                                    clean.active[t],
                                    clean.payers[t]
                                );
                            }
                        }
                    }
                }
                "routes" => {
                    let (mut bare, mut backward, mut read) =
                        (world.clone(), world.clone(), world.clone());
                    for c in a {
                        bare.drift();
                        backward.inspect(true, |_, _| {});
                        assert_eq!(read.port(0), c.flash());
                        assert_eq!(bare, backward);
                        assert_eq!(read, bare);
                    }
                    assert_eq!(a, &reference);
                    println!(
                        "{load},{tag},{END},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        first(a, &reference, |x, y| light(x.rays, y.rays)),
                        first(a, &reference, |x, y| codes(x.rays, 4096.)
                            == codes(y.rays, 4096.)),
                        first(a, &reference, |x, y| same(x.before, y.before)),
                        first(a, &reference, |x, y| same(x.after, y.after)),
                        first(a, &reference, |x, y| light(x.out, y.out)),
                        first(a, &reference, |x, y| x.flash() == y.flash()),
                        a.iter().filter(|m| m.rays != Light::DARK).count(),
                        ready(a, WIDTH),
                        turn(m.law, a, WIDTH),
                        u8::from(bare == read),
                        u8::from(backward == bare),
                        clean.cost,
                        clean.outputs,
                        clean.remaining,
                        clean.drift
                    );
                }
                "cuts" => {
                    for cut in [
                        "free",
                        "first",
                        "opening",
                        "all_out",
                        "late_out",
                        "foreign",
                        "home",
                        "reflected",
                        "near",
                        "far",
                        "all",
                        "flip_all",
                        "absent",
                        "new_out",
                        "incident",
                        "no_start",
                    ] {
                        let mut fork = world.clone();
                        if cut == "no_start" {
                            fork.replace(0, Rotor::default());
                        }
                        let r = trace(fork, END, if cut == "no_start" { "free" } else { cut });
                        let b = &r.a;
                        println!("{load},{tag},{cut},{END},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                          first(a,b,|x,y|light(x.rays,y.rays)),first(a,b,|x,y|codes(x.rays,4096.)==codes(y.rays,4096.)),
                          first(a,b,|x,y|same(x.after,y.after)),first(a,b,|x,y|light(x.out,y.out)),first(a,b,|x,y|x.flash()==y.flash()),
                          turn(m.law,&r.b[..WIDTH],0),turn(m.law,&r.returning_a[..WIDTH],0),turn(m.law,&r.returning_b[..WIDTH],0),turn(m.law,&b[..WIDTH],0),turn(m.law,&b[..VIEW],WIDTH),
                          ready(&b[..VIEW],WIDTH),total(&b[WIDTH..VIEW]),peak(m.law,&b[WIDTH..VIEW]),r.cost,r.removed,r.outputs,r.remaining,r.drift);
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

// Which of the simultaneous remote rotations can affect this particular port?
fn tied() {
    println!("load,route,layer,turned,removed,first_in,first_code,first_work,renewal,work,error");
    let m = mat(1. / 64.);
    for wire in WIRES {
        let map = Bonds::stack(wire);
        let mut base = World::uniform(map, m, start());
        let mut turns = vec![vec![]; DEPTH];
        for _ in 0..23 {
            base.inspect(false, |i, c| {
                if i % WIDTH == WIDTH / 2 {
                    turns[i / WIDTH].push(c)
                }
            });
        }
        let reference = watch(&mut base.clone(), VIEW - 23);
        for (layer, far) in turns.iter().enumerate() {
            let mut copy = base.clone();
            let removed = -copy.replace(map.index(layer, WIDTH / 2), Rotor::default());
            let r = trace(copy, VIEW - 23, "free");
            let a = &r.a;
            let abs = |t: i32| if t < 0 { -1 } else { 23 + t };
            println!(
                "{},{},{layer},{},{removed},{},{},{},{},{},{}",
                m.load,
                route(wire),
                turn(m.law, far, 0),
                abs(first(a, &reference, |x, y| light(x.rays, y.rays))),
                abs(first(a, &reference, |x, y| codes(x.rays, 4096.)
                    == codes(y.rays, 4096.))),
                abs(first(a, &reference, |x, y| x.flash() == y.flash())),
                abs(turn(m.law, a, 1)),
                total(a),
                r.drift
            );
        }
    }
}
fn sparks() {
    println!("load,starts,slots,first_in,first_code,first_work,peak_delta,renewal,payment,work,supply,escape,final,error");
    let map = Bonds::stack(Wiring::Advance);
    for load in LOADS {
        let m = mat(load);
        let reference = watch(&mut ring(m), VIEW);
        let mut base = World::dark(map, m);
        for n in 1..=25 {
            base.replace(map.index((DEPTH - 2 * (n - 1)) % DEPTH, 0), start());
            let r = trace(base.clone(), VIEW, "free");
            let a = &r.a;
            let d = a
                .iter()
                .zip(&reference)
                .map(|(x, y)| (x.rays.a - y.rays.a).abs().max((x.rays.b - y.rays.b).abs()))
                .fold(0., f64::max);
            println!(
                "{load},{n},{VIEW},{},{},{},{d},{},{},{},{},{},{},{}",
                first(a, &reference, |x, y| light(x.rays, y.rays)),
                first(a, &reference, |x, y| codes(x.rays, 4096.)
                    == codes(y.rays, 4096.)),
                first(a, &reference, |x, y| x.flash() == y.flash()),
                turn(m.law, a, WIDTH),
                ready(a, WIDTH),
                total(&a[WIDTH..]),
                r.cost,
                r.outputs,
                r.remaining,
                r.drift
            );
        }
    }
}
fn local() {
    println!(
        "load,route,t,a_bits,b_bits,phase_bits,rate_bits,out_a_bits,out_b_bits,crest,paid_bits"
    );
    for wire in WIRES {
        let m = mat(1. / 64.);
        let mut world = World::uniform(Bonds::stack(wire), m, start());
        for (t, c) in watch(&mut world, END).iter().enumerate() {
            println!(
                "{},{},{t},{},{},{},{},{},{},{},{}",
                m.load,
                route(wire),
                bits(c.rays.a),
                bits(c.rays.b),
                bits(c.after.q),
                bits(c.after.p),
                bits(c.out.a),
                bits(c.out.b),
                c.crest,
                bits(c.paid)
            );
        }
    }
}

/// Only one site of the entire field has any initial mechanical motion.
/// The rest either receive pairs of light or have no preparation at all.
fn elsewhere() {
    use aether_vestige::launch::Launch;
    let material = mat(1. / 16.);
    let start = Rotor { q: 0., p: 2. };
    let direct = watch(
        &mut World::uniform(
            Bonds {
                width: WIDTH,
                depth: 1,
                wiring: Wiring::Ring,
            },
            material,
            start,
        ),
        END,
    );
    println!("arrangement,route,cut,lit,initial,first_in,first_local,first_work,lit_return,initial_turn,stop,peer_a,peer_b,renewal,first,second,w1,w2,removed,spent,final,error");
    for key in [
        "full",
        "starts_1",
        "starts_12",
        "starts_13",
        "starts_22",
        "starts_23",
        "starts_24",
        "extra",
    ] {
        let n = match key {
            "starts_1" => 1,
            "starts_12" => 12,
            "starts_13" => 13,
            "starts_22" => 22,
            "starts_23" => 23,
            _ => 24,
        };
        for wire in [Wiring::Ring, Wiring::Advance] {
            let map = Bonds::stack(wire);
            let mut world = World::dark(map, material);
            for distance in 1..DEPTH {
                let p = if key == "full" || distance % 2 == 0 && distance / 2 < n {
                    Launch::pair()
                } else if key == "extra" {
                    Launch::pair().reflected()
                } else {
                    Launch::Dark
                };
                p.at(&mut world, map.index(DEPTH - distance, 0));
            }
            world.replace(0, start);
            let lit = world.rays().iter().filter(|r| **r != Light::DARK).count();
            for cut in ["free", "opening", "foreign"] {
                if cut != "free" && !matches!(key, "full" | "starts_24" | "extra") {
                    continue;
                }
                let r = trace(world.clone(), END, cut);
                let h = &r.a;
                let mut receipts = h[WIDTH..VIEW]
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.paid > 0.);
                let one = receipts.next();
                let two = receipts.next();
                let time = |event: Option<(usize, &Meeting)>| index(event.map(|(t, _)| WIDTH + t));
                println!(
                    "{key},{},{cut},{lit},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    route(wire),
                    r.cost,
                    first(h, &direct, |a, b| light(a.rays, b.rays)),
                    first(h, &direct, |a, b| same(a.after, b.after)
                        && light(a.out, b.out)),
                    first(h, &direct, |a, b| a.flash() == b.flash()),
                    index(h.iter().position(|c| c.rays != Light::DARK)),
                    turn(material.law, &h[..WIDTH], 0),
                    index(episodes(material.law, h)[0].end),
                    turn(material.law, &r.returning_a[..WIDTH], 0),
                    turn(material.law, &r.returning_b[..WIDTH], 0),
                    turn(material.law, &h[..VIEW], WIDTH),
                    time(one),
                    time(two),
                    one.map_or(0., |(_, v)| v.paid),
                    two.map_or(0., |(_, v)| v.paid),
                    r.removed,
                    r.outputs,
                    r.remaining,
                    r.drift
                );
            }
        }
    }
}

/// Reproduce the full local paths behind the intervention summaries.
/// Show the post-meeting values before any collection in this slot.
fn intervene() {
    println!("route,cut,t,a,b,out_a,out_b,q,p,energy,arc,crest,work,code");
    let m = mat(1. / 64.);
    for wiring in [Wiring::Ring, Wiring::Advance] {
        for cut in ["free", "first", "home", "all"] {
            let r = trace(World::uniform(Bonds::stack(wiring), m, start()), END, cut);
            for (t, c) in r.a.iter().enumerate() {
                use aether_vestige::reader::units;
                let input = c.flash().map_or(0, units);
                println!(
                    "{},{cut},{t},{},{},{},{},{},{},{},{},{},{},{input}",
                    route(wiring),
                    c.rays.a,
                    c.rays.b,
                    c.out.a,
                    c.out.b,
                    c.after.q,
                    c.after.p,
                    m.law.energy(c.after),
                    c.arc / TAU,
                    c.crest,
                    c.paid
                );
            }
        }
    }
}
