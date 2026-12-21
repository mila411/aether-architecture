// Prints every frame of the WebAssembly run in the format of
// src/bin/native_trace.rs: one line of hexadecimal words per frame.
import { readFileSync } from "node:fs";
import { hex, record } from "../web/layout.mjs";

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]), {});
for (const frame of record(instance.exports)) console.log(Array.from(frame, hex).join(" "));
