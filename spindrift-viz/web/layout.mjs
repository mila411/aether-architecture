// Decodes one frame of 64-bit words written by src/lib.rs (Pair::words).
// Integers stay BigInt-exact where it matters; every f64 is rebuilt from its
// raw bits, so no value is rounded or re-derived on this side.
export const HEADER = 6, WORLD_HEADER = 11, SITE_WORDS = 6, CELL_WORDS = 2, RESOLUTION = 4;

const scratch = new DataView(new ArrayBuffer(8));
export function f64(word) {
  scratch.setBigUint64(0, word);
  return scratch.getFloat64(0);
}
export const hex = (word) => word.toString(16).padStart(16, "0");

function world(w, at, n) {
  const sites = [];
  let p = at + WORLD_HEADER;
  for (let i = 0; i < n; i++, p += SITE_WORDS) {
    sites.push({
      right: f64(w[p]), left: f64(w[p + 1]), loose: Number(w[p + 2]), heat: f64(w[p + 3]),
      paid: w[p + 4] === 1n, landed: Number(w[p + 5]),
      bits: [w[p], w[p + 1], w[p + 2], w[p + 3]],
      cells: [],
    });
  }
  for (let q = 0; q < RESOLUTION * n; q++, p += CELL_WORDS) {
    sites[Math.floor(q / RESOLUTION)].cells.push({ right: Number(w[p]), left: Number(w[p + 1]) });
  }
  return {
    jobs: Number(w[at]), paidNow: Number(w[at + 1]), landedNow: Number(w[at + 2]),
    input: f64(w[at + 3]), hash: hex(w[at + 4]),
    loose: Number(w[at + 5]), flying: Number(w[at + 6]),
    motion: f64(w[at + 7]), kinetic: f64(w[at + 8]), heat: f64(w[at + 9]), momentum: f64(w[at + 10]),
    sites, end: p,
  };
}

export function decode(w) {
  const n = Number(w[5]);
  const paid = world(w, HEADER, n);
  const idle = world(w, paid.end, n);
  return {
    frame: Number(w[0]), contact: Number(w[1]), phase: Number(w[2]),
    stateEqual: w[3] === 1n, hashEqual: w[4] === 1n, n, paid, idle,
  };
}

// Runs the WebAssembly module from the prepared state to the end of the
// record and returns a private copy of every frame it produced.
export function record(exports) {
  const words = exports.viz_frame_words();
  const read = () => new BigUint64Array(exports.memory.buffer, exports.viz_frame_ptr(), words).slice();
  exports.viz_reset();
  const frames = [read()];
  while (exports.viz_advance()) frames.push(read());
  return frames;
}
