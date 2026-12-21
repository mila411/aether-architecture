//! Prints every frame of the native run, one line of hexadecimal words each.
//! `test/wasm_trace.mjs` prints the same from the WebAssembly build.
use spindrift_viz::Pair;

fn main() {
    let mut pair = Pair::new();
    loop {
        let line: Vec<String> = pair.words().iter().map(|w| format!("{w:016x}")).collect();
        println!("{}", line.join(" "));
        if !pair.advance() {
            break;
        }
    }
}
