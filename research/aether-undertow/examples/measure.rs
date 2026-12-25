#![forbid(unsafe_code)]
use aether_undertow::Launch;

fn main() {
    println!("launch,t,light,internal,energy");
    for launch in Launch::ALL {
        let p = launch.profile();
        for j in 0..=128 {
            let t = j as f64 / 8.;
            let k = p.optical(t);
            println!(
                "{launch:?},{t},{k:.15},{:.15},{:.15}",
                p.energy() - k,
                p.energy()
            );
        }
    }
}
