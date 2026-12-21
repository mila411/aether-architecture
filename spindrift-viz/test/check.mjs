// Checks the WebAssembly frames against the archived record and against the
// claim the page makes.
//
//   node check.mjs <spindrift_viz.wasm> <witness.csv>
//
// 1. Every `weak` row of docs/spindrift/witness.csv is compared with the
//    frame after transport of the same contact. Numbers are compared as exact
//    f64 values (Object.is), never within a tolerance.
// 2. The two worlds must differ after contact 0 and be identical, heat
//    included, in every frame from the end of step 0 onward, with 32 and 0
//    cumulative jobs throughout.
import { readFileSync } from "node:fs";
import { decode, record } from "../web/layout.mjs";

const [wasmPath, csvPath] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const frames = record(instance.exports).map(decode);

let failures = 0;
const fail = (msg) => { failures++; console.log("  FAIL " + msg); };

// ---- 1. archived rows --------------------------------------------------
const lines = readFileSync(csvPath, "utf8").trim().split("\n");
const names = lines[0].split(",");
const rows = lines.slice(1).map((l) => l.split(",")).filter((c) => c[0] === "weak")
  .map((c) => Object.fromEntries(names.map((k, i) => [k, c[i]])));

// The laboratory's comparisons, written as in witness(): plain differences
// of the values the solver produced.
function columns(f) {
  const { paid: a, idle: b } = f;
  let heat = 0, motion = 0, loose = 0, traffic = 0, acts = 0;
  for (let i = 0; i < f.n; i++) {
    const p = a.sites[i], q = b.sites[i];
    heat = Math.max(heat, Math.abs(p.heat - q.heat));
    motion = Math.max(motion, Math.abs(p.right - q.right), Math.abs(p.left - q.left));
    loose += Math.abs(p.loose - q.loose);
    acts += Number(p.paid !== q.paid);
    for (let c = 0; c < 4; c++)
      traffic += Number(p.cells[c].right !== q.cells[c].right || p.cells[c].left !== q.cells[c].left);
  }
  return {
    t: f.contact, sine: 0, first: a.input, jobs: a.jobs, control_jobs: b.jobs,
    impacts: a.landedNow, flying: a.flying, loose_diff: loose, flight_diff: traffic,
    heat_diff: heat, heat_gap: a.heat - b.heat, motion_diff: motion, response_diff: acts,
    state_equal: Number(f.stateEqual), heat_equal: Number(heat === 0),
    active_equal: Number(motion === 0 && traffic === 0 && loose === 0),
    source_heat: a.sites[0].heat, control_heat: b.sites[0].heat,
    source_loose: a.sites[0].loose, far_loose: a.sites[f.n / 2].loose,
    stored: a.motion + a.kinetic, control_stored: b.motion + b.kinetic,
  };
}

let cells = 0;
const after = frames.filter((f) => f.phase === 2);
if (rows.length !== after.length) fail(`archive has ${rows.length} weak rows, WASM has ${after.length} steps`);
for (const [k, f] of after.entries()) {
  const got = columns(f), row = rows[k];
  for (const [key, value] of Object.entries(got)) {
    cells++;
    if (!Object.is(Number(row[key]), value) && !(value === 0 && Number(row[key]) === 0))
      fail(`contact ${f.contact} ${key}: archive ${row[key]}, WASM ${value}`);
  }
}
const checked = Object.keys(columns(after[0]));
console.log(`archive: ${rows.length} weak rows x ${checked.length} columns = ${cells} values compared exactly`);
console.log(`  columns: ${checked.join(" ")}`);
console.log(`  not derivable from the retained state, covered by the byte comparison of the full record instead: ${names.filter((n) => n !== "case" && !checked.includes(n)).join(" ")}`);

// ---- 2. the coincidence ------------------------------------------------
const same = (p, q) => p.bits.every((w, j) => w === q.bits[j])
  && p.cells.every((c, j) => c.right === q.cells[j].right && c.left === q.cells[j].left);
const bitwise = (f) => f.paid.sites.every((p, i) => same(p, f.idle.sites[i]));

const [start, contact0, end0] = frames;
if (!(start.stateEqual && bitwise(start))) fail("prepared worlds differ");
if (contact0.stateEqual || contact0.hashEqual || bitwise(contact0)) fail("worlds do not differ after contact 0");
if (contact0.paid.jobs !== 32 || contact0.idle.jobs !== 0) fail("jobs after contact 0 are not 32 and 0");
if (contact0.paid.sites.some((s) => !s.paid) || contact0.idle.sites.some((s) => s.paid)) fail("per-site payments at contact 0");
for (const f of frames.slice(2)) {
  if (!(f.stateEqual && f.hashEqual && bitwise(f) && f.paid.hash === f.idle.hash))
    fail(`frame ${f.frame} (contact ${f.contact}): retained states differ`);
  if (f.paid.jobs !== 32 || f.idle.jobs !== 0) fail(`frame ${f.frame}: jobs ${f.paid.jobs} / ${f.idle.jobs}`);
}

const show = (f, label) => {
  const s = (w) => `jobs ${String(w.jobs).padStart(2)}  loose ${String(w.loose).padStart(3)}  flying ${String(w.flying).padStart(3)}  heat ${w.heat.toPrecision(17).padEnd(19)}  site0 heat ${w.sites[0].heat.toPrecision(17).padEnd(20)}  hash ${w.hash}`;
  console.log(`${label}\n    32-job world  ${s(f.paid)}\n     0-job world  ${s(f.idle)}\n    Sheet == Sheet: ${f.stateEqual}   hashes equal: ${f.hashEqual}   every f64 bit pattern equal: ${bitwise(f)}`);
};
console.log("coincidence:");
show(start, "  prepared");
show(contact0, "  after contact 0, before transport");
show(end0, "  end of step 0 = what contact 1 meets");
show(frames.at(-1), `  end of step ${frames.at(-1).contact}`);
console.log(`  frames with differing retained state: ${frames.filter((f) => !f.stateEqual).map((f) => f.frame).join(", ")} of 0..${frames.length - 1}`);

console.log(failures ? `${failures} FAILURE(S)` : "all checks passed");
process.exit(failures ? 1 : 0);
