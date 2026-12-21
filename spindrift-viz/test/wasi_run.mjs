// Runs an unmodified research binary built for wasm32-wasip1 and passes its
// standard output through. Usage: node wasi_run.mjs <file.wasm> [args...]
import { readFileSync } from "node:fs";
import { WASI } from "node:wasi";

const [file, ...args] = process.argv.slice(2);
const wasi = new WASI({ version: "preview1", args: [file, ...args] });
const { instance } = await WebAssembly.instantiate(readFileSync(file), wasi.getImportObject());
wasi.start(instance);
