#![forbid(unsafe_code)]
//! Verify archived shapes, controls and event records, then test the physical
//! claims against both measurements. The short mode omits eight sweeps.
pub mod compare_tables;
mod drum_claims;
use std::{env, fs, path::Path, process::ExitCode};

type Check<T = ()> = Result<T, String>;
const TABLES: &[(&str, usize, &str)] = &[
    ("strip", 34, "case,n,length,half,gap,shift,bias,drag,yield,cut,price,left,right,last_light,first_work,count,open,first,second,gap_hat,shift_hat,w1,w2,total,front,back,de,dp"),
    ("alias", 48, "case,n,gap,shift,short,flight,price_a,price_b,same_ports,steps,local_prefix,work_prefix,second_end,same_two,delta_state,delta_work,count_a,count_b,wa,wb,de,dp"),
    ("bands", 9090, "case,t_end,x,front,back,pressure,work"),
    ("marks", 63, "case,n,length,gap,shift,mark,begin,end,centre,width,work,cut"),
    ("budget", 40, "case,n,drag,yield,cut,light,price,last_light,left,right,peak_free,first_work,count,open,work,front,back,de,dp"),
    ("limits", 210, "case,n,length,half,gap,shift,bias,drag,yield,cut,price,left,right,last_light,first_work,count,open,first,second,gap_hat,shift_hat,w1,w2,total,front,back,de,dp"),
    ("matched", 16, "case,n,cells,light,price,recoil,left,right,front,momentum,peak,de,dp"),
    ("probe", 216, "n,position,start,dose,price,free,loaded,difference,equal_movie,same_bin,count,open,same_pair,second,work,de,dp"),
    ("refinement", 225, "n,length,distance,gap,dose,bend,bias,left,right,contrast,first_loss,order,coarse,fine,front,price,de,dp"),
    ("routes", 504, "n,length,distance,gap,dose,bend,bias,left,right,contrast,first_loss,order,coarse,fine,front,price,de,dp"),
    ("identity", 7, "case,n,price_a,price_b,in_fields,in_diff,bend_fields,bend_diff,skin_fields,skin_diff,local_fields,push_diff,work_diff,reply_diff"),
    ("witness", 28, "case,n,offset,emitted,equal_movie,equal_ports,inside_steps,scalars_per_step,prefix,last_light,first_work,w1,w2,x1,x2,work,front,back,de,dp"),
    ("overlap", 207, "n,distance,gap,sign,control,light,price,recoil,left,right,front,max_speed,peak_impulse,de,dp"),
    ("survey", 459, "case,n,length,half,gap,shift,bias,drag,yield,cut,price,left,right,last_light,first_work,count,open,first,second,gap_hat,shift_hat,w1,w2,total,front,back,de,dp"),
    ("order", 95, "n,length,distance,gap,dose,bend,bias,left,right,contrast,first_loss,order,coarse,fine,front,price,de,dp"),
    ("return", 36, "n,length,distance,gap,dose,bend,bias,left,right,contrast,first_loss,order,coarse,fine,front,price,de,dp"),
    ("retry", 124, "case,n,flight,extra,count,open,work,mark,begin,end,centre,width,cost,de,dp"),
    ("characteristics", 132, "n,bend,offset,points,weight,coefficient"),
    ("guides", 9, "case,n,force,energy,one_exit,two_exit,twice_exit,one_light,two_light,twice_light,de,dp"),
    ("bellows", 63, "case,n,delay,period,left,right,order,de,dp"),
    ("standby", 10, "flight,policy,left,right,stroke,decision,price,extra,marks,open,first,second,gap_hat,shift_hat,display,work,de,dp"),
    ("weak", 56, "gap,n,single,contrast"),
    ("normal", 42, "case,n,bend,distance,gap,dose,a,b,price,recoil,left,right,loss,gain,k,p,support,floor,sharp,quartic,replay_error,de,dp"),
    ("antipodes", 414, "case,n,bend,distance,gap,dose,a,b,price,recoil,left,right,loss,gain,k,p,support,floor,sharp,quartic,replay_error,de,dp"),
    ("quartic", 12, "profile,n,single,momentum,quartic,bound,l1_bound"),
    ("wide", 18, "n,bend,dose,input,loss,k,p,quartic,de,dp"),
    ("precision", 12, "n,bend,dose,input,loss,k,p,quartic,de,dp"),
    ("relaunch", 54, "case,n,bend,dose,a,left,b,right,price,recoil,mismatch,k,p,edge,quartic,de,dp"),
    ("shapes", 36, "case,n,bend,dose,a,left,b,right,price,recoil,mismatch,k,p,edge,quartic,de,dp"),
    ("correction", 12, "bend,n,loss,max_p,reversal,scaled,profile,backward,cross"),
];

fn compare(table: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if [x, y]
        .iter()
        .any(|s| s.is_empty() || s.parse::<f64>().is_ok_and(|v| !v.is_finite()))
    {
        return Err("empty or non-finite cell");
    }
    if x == y {
        return Ok(0.);
    }
    if !(x.contains('.') && y.contains('.'))
        || matches!(
            key,
            "length"
                | "half"
                | "distance"
                | "gap"
                | "shift"
                | "dose"
                | "bias"
                | "drag"
                | "yield"
                | "cut"
                | "flight"
                | "position"
                | "offset"
                | "sign"
                | "start"
                | "delay"
                | "force"
                | "energy"
                | "t_end"
                | "x"
                | "begin"
                | "end"
                | "first_work"
                | "last_light"
                | "support"
        )
    {
        return Err("control, event, integer or label changed");
    }
    let a = x.parse::<f64>().map_err(|_| "bad reference")?;
    let b = y.parse::<f64>().map_err(|_| "bad measurement")?;
    if (matches!(
        key,
        "work"
            | "total"
            | "w1"
            | "w2"
            | "extra"
            | "delta_state"
            | "delta_work"
            | "width"
            | "coefficient"
    ) || (key == "contrast" && table != "weak"))
        && a.signum() != b.signum()
    {
        return Err("sign changed");
    }
    if matches!(
        key,
        "work"
            | "total"
            | "w1"
            | "w2"
            | "width"
            | "delta_state"
            | "delta_work"
            | "difference"
            | "coefficient"
            | "contrast"
            | "extra"
    ) && (a == 0.) != (b == 0.)
    {
        return Err("zero changed");
    }
    let d = (a - b).abs();
    let bound = match key {
        "k" | "quartic" | "gain" | "loss" | "edge" | "bound" | "l1_bound" => {
            2e-8 * a.abs().max(1e-28)
        }
        // Both bounds are recalculated from p and support in drum_claims.
        "floor" | "sharp" => 2e-8 * a.abs() + 1e-28,
        "mismatch" => 1e-27,
        "max_p" | "reversal" => 1e-14,
        "scaled" | "profile" | "backward" | "cross" => 1e-12 * a.abs(),
        "p" if matches!(table, "precision" | "wide" | "relaunch" | "shapes") => 1e-12 * a.abs(),
        "p" if table == "normal" || table == "antipodes" => 2e-12 * a.abs() + 5e-15,
        "contrast" | "first_loss" => 3e-10,
        "de" | "dp" => 5e-13,
        "delta_state" | "delta_work" | "difference" | "work" | "width" | "coefficient" => {
            2e-12 * a.abs() + 5e-15
        }
        _ => 3e-13 * (1. + a.abs()),
    };
    if d > bound {
        return Err("outside numeric allowance");
    }
    Ok(d)
}
fn load(dir: &Path, name: &str, header: &str) -> Check<String> {
    let p = dir.join(format!("{name}.csv"));
    let text = fs::read_to_string(&p).map_err(|e| format!("{} ({e})", p.display()))?;
    if text.lines().next() != Some(header) {
        return Err(format!("bad header in {}", p.display()));
    }
    Ok(text)
}

fn run() -> Check {
    let args: Vec<_> = env::args_os().collect();
    let (dir, core) = match &args[..] {
        [_, p] => (Path::new(p), false),
        [_, flag, p] if flag == "--core" => (Path::new(p), true),
        _ => return Err("usage: check_drum [--core] DIRECTORY".into()),
    };
    let reference = Path::new("docs/drum");
    let mut total = 0;
    for &(name, count, head) in TABLES {
        if core
            && matches!(
                name,
                "refinement"
                    | "routes"
                    | "limits"
                    | "survey"
                    | "probe"
                    | "antipodes"
                    | "precision"
                    | "shapes"
            )
        {
            continue;
        }
        let a = load(reference, name, head)?;
        let b = load(dir, name, head)?;
        let verify = |s: &str| compare_tables::table(compare, name, count, s, &b);
        let mut result = verify(&a);
        if name == "alias" {
            // Accept either whole recorded platform result. No per-row
            // selection and no tolerance on the first unequal sample.
            let other = load(&reference.join("native"), name, head)?;
            drum_claims::cross_platform(&a, &other)?;
            if result.is_err() {
                result = verify(&other);
                if result.is_ok() {
                    println!("Using the recorded native alias table")
                }
            }
        }
        let d = result.map_err(|e| format!("{name}.csv {e}"))?;
        println!("{name:16} {count:5} rows  max |difference| {d:.6e}");
        total += count;
    }
    for path in [reference, dir] {
        drum_claims::verify(path, core)?;
    }
    println!("Checked {total} rows and both sets of physical claims");
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_numbers_and_signed_events_are_evidence() {
        assert!(compare("alias", "local_prefix", "900", "899").is_err());
        assert!(compare("standby", "display", "exact", "rounded").is_err());
        assert!(compare("retry", "begin", "10.750000000", "10.750000001").is_err());
        assert!(compare("shapes", "k", "1.614281587e-22", "0.0").is_err());
        assert!(compare("precision", "p", "-5.822e-11", "5.822e-11").is_err());
        assert!(compare("bands", "work", "0.0", "1.0e-30").is_err());
        assert!(compare("relaunch", "k", "4.28068143e-8", "4.28068144e-8").is_ok());
    }

    #[test]
    fn reject_bad_cells_even_when_shared_by_both_inputs() {
        for x in ["", "NaN", "inf", "-inf", "1.0e999"] {
            assert!(compare("order", "left", x, x).is_err());
        }
        for b in [
            "x,y\n1\n",
            "x,y\n1,2,3\n",
            "x,y\n",
            "x,y\n1,2\n1,2\n",
            "x,z\n1,2\n",
        ] {
            assert!(compare_tables::table(compare, "sample", 1, "x,y\n1,2\n", b).is_err());
        }
    }
}
