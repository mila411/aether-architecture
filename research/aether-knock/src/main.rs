#![forbid(unsafe_code)]
use aether_knock::{
    aperture::Sign,
    protocol::{invalid, serve, Machine},
    service, twins,
};
use std::io;

fn run() -> io::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    match args.as_slice(){
        ["watch",_]|["write",_]|["read"]=>serve(Machine::new(&args)?,io::stdin().lock(),io::stdout().lock()),
        ["record",w,mode,t]=>{
            let world=w.parse().map_err(|_|invalid("choose world 0 or 1"))?;
            let (p,_,x)=service::ready(world,mode)?;
            let count=t.parse::<usize>().ok().filter(|n|(1..=96).contains(n)).ok_or_else(||invalid("use 1 to 96 slots"))?;
            for s in twins::listen(p.line,x,count){ println!("{}",service::wire(s));}
            Ok(())
        },
        ["processes"]=>service::run(true),
        ["inline"]=>service::run(false),
        [kind @ ("fresh"|"calls")]=>{
            println!("bonds,word,writer_in,writer_out,reader_in,reader_out,last,paid,turned,lost,read,cost,collected");
            for length in [12,13,24,25]{for sign in [Sign::Plus,Sign::Minus]{
                println!("{}",service::fresh(length,sign,*kind=="fresh")?);
            }}
            Ok(())
        }
        ["demo"]|[]=>{
            for w in [0,1]{
                let (p,_,x)=service::ready(w,"question")?;
                let v=twins::listen(p.line,x,4);
                println!("History {w}");
                for &s in &v{println!("  {}",service::wire(s))}
            }
            Ok(())
        }
        _=>Err(invalid("use demo, record <0|1> <question|reverse|dark|retain> <slots>, watch <trust|renew|listen|echo|abstain>, write <+|->, read, inline, processes, calls or fresh")),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("knock: {e}");
        std::process::exit(2);
    }
}
