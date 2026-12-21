use std::{collections::BTreeMap, process::Command};

fn command(arg: &str) -> String {
    let r = Command::new(env!("CARGO_BIN_EXE_kindling"))
        .arg(arg)
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    String::from_utf8(r.stdout).unwrap()
}

#[test]
fn the_same_three_workers_move_the_job_and_lose_the_old_ledger() {
    let data = command("services");
    assert_eq!(data, command("local"));
    let mut read = BTreeMap::new();
    for line in data.lines().skip(1) {
        let a: Vec<_> = line.split(',').collect();
        assert_eq!(a.len(), 24);
        assert!(read
            .insert((a[0], a[1].parse::<usize>().unwrap()), a)
            .is_none());
    }
    assert_eq!(read.len(), 23 * 32);
    let who = |name: &str, at: usize| read[&(name, at)][3];
    assert_eq!(
        [who("relay", 192), who("relay", 480), who("relay", 704)],
        ["100", "010", "001"]
    );
    for t in [192, 480, 704] {
        let row = &read[&("relay", t)];
        assert_eq!(row[7..10].iter().filter(|x| **x == "1").count(), 1);
        assert_eq!(read[&("retry", t)][13], "1");
    }
    assert_eq!(who("retry", 704), "cc1");
    assert_eq!(who("tied", 256), "111");
    assert_eq!(who("unlit", 256), "000");
    assert_eq!(who("early", 448), "-00");
    assert_eq!(who("death", 448), "-10");
    assert_eq!(who("broken", 544), "-01");
    assert_eq!(who("hidden", 544), "001");
    assert_eq!(who("muted", 544), "000");
    assert_eq!(who("missed", 544), "-00");
    assert_eq!(who("pause", 288), "-00");
    assert_eq!(who("relay", 288), "100");
    for name in ["shutter", "hidden", "pause"] {
        assert_eq!(&read[&(name, 1024)][21..=22], ["1024", "1024"]);
    }
}

#[test]
fn unused_light_can_pay_for_a_later_application_or_only_make_a_flash() {
    let data = command("load");
    assert_eq!(data, command("load_local"));
    let mut take = BTreeMap::new();
    for line in data.lines().skip(1) {
        let v: Vec<_> = line.split(',').collect();
        if v[3] != "0.005" {
            continue;
        }
        let row = take
            .entry((v[0], v[1], v[5], v[7]))
            .or_insert((0usize, 0f64));
        row.0 += v[8].parse::<usize>().unwrap();
        row.1 += v[10].parse::<f64>().unwrap();
        assert!(v[17].parse::<f64>().unwrap() < 1e-9);
    }
    let bright = take[&("comb", "true", "idle", "2")];
    assert_eq!(bright.0, 0);
    assert!(bright.1 > 0.0006);
    assert_eq!(take[&("comb", "false", "idle", "2")].1, 0.);
    assert_eq!(take[&("comb", "true", "fresh", "2")].1, 0.);
    assert_eq!(take[&("forward", "true", "fresh", "1")].0, 0);
    assert_eq!(take[&("forward", "true", "idle", "1")].0, 4);
}

#[test]
fn a_clean_transition_can_leave_the_sender_lit_and_the_ledger_broken() {
    let data = command("crossings");
    assert_eq!(data, command("crossings_local"));
    let mut orders = BTreeMap::new();
    for line in data.lines().skip(1) {
        let v: Vec<_> = line.split(',').collect();
        assert_eq!(v.len(), 26);
        assert!(v[25].parse::<f64>().unwrap() < 1e-9);
        orders.insert((v[0], v[7]), v);
    }
    assert_eq!(orders.len(), 16 * 128);
    let donor = &orders[&("316", "8")];
    let successor = &orders[&("316", "9")];
    assert_eq!((donor[8], donor[16]), ("010", "7"));
    assert_eq!(
        (successor[8], successor[17], successor[23]),
        ("001", "1", "1")
    );
    assert!(successor[10].parse::<f64>().unwrap() > 1e-5);
    assert!(successor[13].parse::<f64>().unwrap() < 1e-5);
    assert_eq!(orders[&("316", "11")][8], "000");
}
