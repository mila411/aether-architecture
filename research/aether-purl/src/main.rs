#![forbid(unsafe_code)]
//! Read one triple. No former observation, seed, clock or address is accepted.
use aether_purl::{Local, Medium};
use std::io::{self, Read};
fn main() -> Result<(), &'static str> {
    if std::env::args_os().len() != 1 {
        return Err("pipe one triple on stdin");
    }
    let mut input = String::new();
    io::stdin()
        .take(4097)
        .read_to_string(&mut input)
        .map_err(|_| "invalid input")?;
    if input.len() > 4096 {
        return Err("input too long");
    }
    let mut it = input.split_whitespace();
    let mut row = [0.; 15];
    for v in &mut row {
        *v = it
            .next()
            .ok_or("need 15 components")?
            .parse::<f64>()
            .map_err(|_| "invalid component")?;
        if !v.is_finite() || v.abs() > 1e6 {
            return Err("component out of range");
        }
    }
    if it.next().is_some() {
        return Err("unexpected component");
    }
    let v = Local::from_values(row);
    let m = Medium::usual(64);
    println!("side,force,power");
    println!("{},{:.15e},{:.15e}", v.side(), v.force(m), v.power(m));
    Ok(())
}
