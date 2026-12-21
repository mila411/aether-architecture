// Shows frames produced by spindrift_viz.wasm. This file computes no physics:
// it copies each frame out of the module's memory, prints the numbers, and
// draws bars whose height is that number on a fixed scale.
import { decode, hex, record } from "./layout.mjs";

const $ = (id) => document.getElementById(id);
const el = (tag, cls, text) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text;
  return e;
};

// Fixed drawing scales, chosen once so both worlds and all frames share them.
const SCALE = { pile: 8, heat: 0.5, motion: 0.8 };
const PHASE = ["準備された状態", "接触の直後（輸送の前）", "輸送の後（ステップの終わり）"];
const WORLDS = [
  { key: "paid", name: "32仕事の世界", sub: "接触0で全負荷を接続" },
  { key: "idle", name: "0仕事の世界", sub: "接触0だけ全負荷を切断" },
];
const TRACKS = [
  ["paid", "仕事"], ["fly", "飛行"], ["pile", "パイル"], ["heat", "熱"], ["motion", "運動"],
];

let raw = [], frames = [], at = 0, selected = 0, timer = null;
const ui = { worlds: [], strip: [] };

function build(n) {
  for (const w of WORLDS) {
    const box = el("article", "world");
    const head = el("header");
    const title = el("div");
    title.append(el("h2", null, w.name), el("span", "note", w.sub));
    const count = el("div", "count");
    head.append(title, count);
    const hash = el("div", "hash");
    const rows = el("div", "rows");
    const tracks = {};
    for (const [key, label] of TRACKS) {
      const track = el("div", "track t-" + key);
      const sites = [];
      for (let i = 0; i < n; i++) {
        const s = el("button", "site");
        s.setAttribute("aria-label", `サイト ${i} ${label}`);
        s.addEventListener("click", () => { selected = i; render(); });
        if (key === "fly") for (let c = 0; c < 4; c++) s.append(el("b"));
        else if (key !== "paid") s.append(el("div", "bar"));
        track.append(s);
        sites.push(s);
      }
      rows.append(el("span", null, label), track);
      tracks[key] = sites;
    }
    const axis = el("div", "axis");
    for (let i = 0; i < n; i++) axis.append(el("span", null, i % 8 === 0 ? String(i) : ""));
    rows.append(el("span", null, "サイト"), axis);
    box.append(head, hash, rows);
    $("worlds").append(box);
    ui.worlds.push({ box, count, hash, tracks });
  }
  frames.forEach((f, k) => {
    const cell = el("i", f.stateEqual ? "" : "diff");
    cell.addEventListener("click", () => go(k));
    $("strip").append(cell);
    ui.strip.push(cell);
  });
  $("scrub").max = frames.length - 1;
}

const sameSite = (p, q) => p.bits.every((w, j) => w === q.bits[j])
  && p.cells.every((c, j) => c.right === q.cells[j].right && c.left === q.cells[j].left);

// Retained-state words that differ between the two worlds in this frame.
function differingWords(f) {
  let d = 0, total = 0;
  f.paid.sites.forEach((p, i) => {
    const q = f.idle.sites[i];
    p.bits.forEach((w, j) => { total++; d += Number(w !== q.bits[j]); });
    p.cells.forEach((c, j) => { total += 2; d += Number(c.right !== q.cells[j].right) + Number(c.left !== q.cells[j].left); });
  });
  return [d, total];
}

const pct = (value, max) => Math.max(0, Math.min(100, (100 * value) / max)) + "%";

function render() {
  const f = frames[at], words = raw[at];
  $("where").textContent = at === 0 ? "接触0の前" : `ステップ ${f.contact}`;
  $("where2").textContent = `${PHASE[f.phase]}　フレーム ${at} / ${frames.length - 1}`;
  $("scrub").value = at;
  ui.strip.forEach((c, k) => c.classList.toggle("now", k === at));
  $("back").disabled = at === 0;
  $("step").disabled = at === frames.length - 1;

  const [d, total] = differingWords(f);
  $("verdict").classList.toggle("diff", !f.stateEqual);
  $("verdictText").textContent = f.stateEqual ? "内部状態は完全に一致" : "内部状態は異なる";
  $("vjobs").textContent = `${f.paid.jobs} と ${f.idle.jobs}`;
  $("vdetail").textContent = `Rust の Sheet == Sheet: ${f.stateEqual}　ハッシュ: ${f.hashEqual ? "同じ" : "異なる"}　サイトと飛行セルの ${total} 語のうち ${d} 語が相違`;

  WORLDS.forEach((w, k) => {
    const world = f[w.key], other = f[WORLDS[1 - k].key], view = ui.worlds[k];
    view.box.classList.toggle("diffing", !f.stateEqual);
    view.count.replaceChildren(String(world.jobs), el("small", null, "累積の仕事数"));
    view.hash.replaceChildren(el("span", null, "状態ハッシュ"), world.hash);
    world.sites.forEach((s, i) => {
      const differs = !sameSite(s, other.sites[i]);
      for (const [key] of TRACKS) {
        const node = view.tracks[key][i];
        node.classList.toggle("sel", i === selected);
        node.classList.toggle("differs", differs);
      }
      view.tracks.paid[i].classList.toggle("on", s.paid && f.phase === 1);
      s.cells.forEach((c, j) => {
        view.tracks.fly[i].children[j].className = (c.right ? "r " : "") + (c.left ? "l" : "");
      });
      view.tracks.pile[i].firstChild.style.height = pct(s.loose, SCALE.pile);
      view.tracks.heat[i].firstChild.style.height = pct(s.heat, SCALE.heat);
      view.tracks.motion[i].firstChild.style.height = pct(Math.abs(s.right + s.left), SCALE.motion);
    });
  });
  table(f, words);
}

function table(f, words) {
  const body = $("tbody");
  body.replaceChildren();
  const row = (label, a, b, bitsA, bitsB) => {
    const equal = bitsA != null ? bitsA === bitsB : Object.is(a, b);
    const tr = el("tr", equal ? "" : "d");
    const cell = (v, bits) => {
      const td = el("td", "v", String(v));
      if (bits != null) td.append(el("small", null, "0x" + hex(bits)));
      return td;
    };
    tr.append(el("td", null, label), cell(a, bitsA), cell(b, bitsB), el("td", "eq", equal ? "一致" : "相違"));
    body.append(tr);
  };
  const section = (text) => {
    const tr = el("tr", "sec");
    const th = el("th", null, text);
    th.colSpan = 4;
    tr.append(th);
    body.append(tr);
  };
  // Word offsets follow Pair::words in src/lib.rs.
  const A = 6, B = A + (words.length - 6) / 2;
  const p = f.paid, q = f.idle;

  section("実験室の記録（内部状態には含まれない）");
  const lab = el("tr", "lab");
  lab.append(el("td", null, "累積の仕事数"), el("td", "v", String(p.jobs)), el("td", "v", String(q.jobs)), el("td", null, p.jobs === q.jobs ? "同じ" : "違う"));
  body.append(lab);
  const lab2 = el("tr", "lab");
  lab2.append(el("td", null, "この接触で支払ったサイト数"), el("td", "v", String(p.paidNow)), el("td", "v", String(q.paidNow)), el("td", null, p.paidNow === q.paidNow ? "同じ" : "違う"));
  body.append(lab2);

  section("世界全体（Sheet::state の合計）");
  row("状態ハッシュ", p.hash, q.hash);
  row("パイルの合計（1/8 ドーズ）", p.loose, q.loose);
  row("飛行中の合計（1/8 ドーズ）", p.flying, q.flying);
  row("運動のエネルギー", p.motion, q.motion, words[A + 7], words[B + 7]);
  row("飛行のエネルギー", p.kinetic, q.kinetic, words[A + 8], words[B + 8]);
  row("熱", p.heat, q.heat, words[A + 9], words[B + 9]);

  const s = p.sites[selected], t = q.sites[selected];
  section(`サイト ${selected}（上の列をクリックで選択）`);
  row("パイル loose（1/8 ドーズ）", s.loose, t.loose);
  row("熱 heat", s.heat, t.heat, s.bits[3], t.bits[3]);
  row("運動 motion.right", s.right, t.right, s.bits[0], t.bits[0]);
  row("運動 motion.left", s.left, t.left, s.bits[1], t.bits[1]);
  const cells = (x) => x.cells.map((c) => `${c.right}/${c.left}`).join("  ");
  row("飛行セル4つ（右行き/左行き）", cells(s), cells(t));
}

function go(k) {
  at = Math.max(0, Math.min(frames.length - 1, k));
  render();
}
function stop() {
  clearInterval(timer);
  timer = null;
  $("play").textContent = "再生";
}
function play() {
  if (timer) return stop();
  if (at === frames.length - 1) at = 0;
  $("play").textContent = "一時停止";
  render();
  timer = setInterval(() => {
    if (at === frames.length - 1) return stop();
    go(at + 1);
  }, 900);
}
// First frame where the states agree right after a frame where they did not.
const meeting = () => frames.findIndex((f, k) => k > 0 && f.stateEqual && !frames[k - 1].stateEqual);

async function start() {
  try {
    const bytes = await (await fetch("spindrift_viz.wasm")).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    raw = record(instance.exports);
    frames = raw.map(decode);
  } catch (e) {
    const box = $("error");
    box.hidden = false;
    box.textContent = "WebAssembly モジュール spindrift_viz.wasm を読み込めませんでした。ローカルでは web/ フォルダを HTTP サーバーで開いてください。(" + e + ")";
    return;
  }
  build(frames[0].n);
  $("play").addEventListener("click", play);
  $("step").addEventListener("click", () => { stop(); go(at + 1); });
  $("back").addEventListener("click", () => { stop(); go(at - 1); });
  $("reset").addEventListener("click", () => { stop(); go(0); });
  $("jump").addEventListener("click", () => { stop(); go(meeting()); });
  $("scrub").addEventListener("input", (e) => { stop(); go(Number(e.target.value)); });
  // Open on the one frame where the two worlds differ.
  go(Math.max(0, meeting() - 1));
}
start();
