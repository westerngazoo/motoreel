// R-0026 / SPEC-0026: loads the wasm, times motoreel's orbit-reel frames with
// performance.now(), and renders the tables and the JSON. Statistics are in
// stats.js; the exports are in src/lib.rs.
import { summarize, steady, minuteOf } from "./stats.js";

const WASM_URL = "target/wasm32-unknown-unknown/release/motoreel_wasm_bench.wasm";
const INVALID = -1; // lib.rs `INVALID`
const PHASES = ["facetas", "barrido", "rayos-x"]; // lib.rs `Phase`, in order
const SCENES = [
  // What `cargo bench -p motoreel --bench orbit` printed on 2026-12-03 at
  // garust 5aae4a9 (release build), and the primitives over the timeline.
  // tools/wasm-bench/tests/native.rs asserts the same numbers.
  { id: 0, name: "curl_orbit", nativeFingerprint: "5f809c71fd7cbd0d", nativePrims: 151770 },
  { id: 1, name: "gym_orbit", nativeFingerprint: "2a7c94c6e2178e61", nativePrims: 179086 },
];
const WARMUP_TOLERANCE = 0.05; // two warm passes this close: steady
const WARMUP_MAX_PASSES = 20;
const YIELD_EVERY_MS = 250; // work between yields to the event loop
const P99_MIN_SAMPLES = 1000; // below this p99 is flagged indicative

const params = new URLSearchParams(location.search);
const minPerPhase = Math.max(1, Number(params.get("min")) || 300);
const sustainedSeconds = Math.max(1, Number(params.get("sustained")) || 300);

const $ = (id) => document.getElementById(id);
const nextTurn = () => new Promise((r) => setTimeout(r, 0));
const fmt = (x) => (x === null || x === undefined ? "–" : x.toFixed(2));

let wasm = null;
let wasmBytes = 0;
let hidden = false; // the page was hidden at some point of the current run
document.addEventListener("visibilitychange", () => {
  if (document.hidden) hidden = true;
});

const result = {
  schema: 1,
  date: null,
  userAgent: navigator.userAgent,
  hardwareConcurrency: navigator.hardwareConcurrency ?? null,
  deviceMemory: navigator.deviceMemory ?? null, // Chrome withholds it on http://
  timerResolutionMs: null,
  build: null,
  budget: { fps: 30, frameMs: 33.3, geometryP95Ms: 16 },
  scenes: [],
  fingerprints: [],
  sustained: null,
};

async function load() {
  const bytes = await (await fetch(WASM_URL)).arrayBuffer();
  wasmBytes = bytes.byteLength;
  wasm = (await WebAssembly.instantiate(bytes, {})).instance.exports;
  if (wasm.scene_init() !== SCENES.length) throw new Error("unexpected scene count");
  result.build = { wasmBytes };
}

/** The smallest non-zero step performance.now() takes over a 50 ms spin. */
function timerResolution() {
  let best = Infinity;
  const end = performance.now() + 50;
  for (let a = performance.now(), b; a < end; a = b) {
    b = performance.now();
    if (b > a && b - a < best) best = b - a;
  }
  return Number.isFinite(best) ? best : null;
}

/** One timed call. The call is everything between the two clock reads. */
function timed(id, i) {
  const t0 = performance.now();
  const prims = wasm.frame(id, i);
  const t1 = performance.now();
  if (prims === INVALID) throw new Error(`frame(${id}, ${i}) is INVALID`);
  return [t1 - t0, prims, t1];
}

function phasesOf(id, count) {
  return Int8Array.from({ length: count }, (_, i) => wasm.phase(id, i));
}

const median = (xs) => summarize(xs).p50;

/**
 * One scene: the cold pass, a warm-up until two warm passes agree, then
 * timeline passes until every phase has `minPerPhase` samples.
 */
async function measureScene(scene, progress) {
  const { id } = scene;
  const count = wasm.frames(id);
  const phase = phasesOf(id, count);
  const perPhase = PHASES.map((_, p) => phase.reduce((n, q) => n + (q === p), 0));
  let lastYield = performance.now();
  const breathe = async (now, label) => {
    if (now - lastYield < YIELD_EVERY_MS) return;
    progress(label);
    await nextTurn();
    lastYield = performance.now();
  };

  // Cold: the first pass after instantiation, apart from everything else.
  const cold = [];
  for (let i = 0; i < count; i++) cold.push(timed(id, i)[0]);

  // Warm-up until two consecutive passes have the same median.
  let previous = median(cold);
  let warmPasses = 0;
  while (warmPasses < WARMUP_MAX_PASSES) {
    const pass = [];
    for (let i = 0; i < count; i++) {
      const [ms, , now] = timed(id, i);
      pass.push(ms);
      await breathe(now, `${scene.name}: warm-up ${warmPasses + 1}`);
    }
    warmPasses++;
    const current = median(pass);
    const done = steady(previous, current, WARMUP_TOLERANCE);
    previous = current;
    if (done) break;
  }

  // Measure: preallocated samples, one array per phase.
  const passes = Math.ceil(minPerPhase / Math.min(...perPhase));
  const samples = perPhase.map((n) => new Float64Array(n * passes));
  const filled = perPhase.map(() => 0);
  const prims = perPhase.map(() => 0);
  for (let pass = 0; pass < passes; pass++) {
    for (let i = 0; i < count; i++) {
      const [ms, n, now] = timed(id, i);
      const p = phase[i];
      samples[p][filled[p]++] = ms;
      prims[p] += n;
      await breathe(now, `${scene.name}: pass ${pass + 1}/${passes}`);
    }
  }
  const stats = (xs) => ({ ...summarize(xs), indicativeP99: xs.length < P99_MIN_SAMPLES });
  const all = Float64Array.from({ length: filled.reduce((a, b) => a + b, 0) });
  let at = 0;
  for (const xs of samples) all.set(xs, at), (at += xs.length);
  return {
    scene: scene.name,
    frames: count,
    warmPasses,
    warmedUp: warmPasses < WARMUP_MAX_PASSES,
    cold: { ...summarize(cold), firstFrameMs: cold[0] },
    phases: PHASES.map((name, p) => ({
      phase: name,
      ...stats(samples[p]),
      primsPerFrame: prims[p] / filled[p],
    })),
    overall: stats(all),
  };
}

/** The bit-exact and the structural fingerprint of every scene. */
function fingerprints() {
  return SCENES.map((s) => {
    const wasmFingerprint = wasm.fingerprint(s.id).toString(16).padStart(16, "0");
    const wasmPrims = Number(wasm.prim_total(s.id));
    return {
      scene: s.name,
      bitExact: {
        wasm: wasmFingerprint,
        native: s.nativeFingerprint,
        match: wasmFingerprint === s.nativeFingerprint,
      },
      structural: { wasm: wasmPrims, native: s.nativePrims, match: wasmPrims === s.nativePrims },
    };
  });
}

/** Alternates the scenes back to back, bucketing every sample by minute and phase. */
async function runSustained(seconds, progress) {
  hidden = false;
  const frameSets = SCENES.map((s) => {
    const count = wasm.frames(s.id);
    return { s, count, phase: phasesOf(s.id, count) };
  });
  const buckets = []; // buckets[minute][phase] = ms[]
  const start = performance.now();
  let lastYield = start;
  for (let turn = 0; ; turn++) {
    const { s, count, phase } = frameSets[turn % frameSets.length];
    for (let i = 0; i < count; i++) {
      const [ms, , now] = timed(s.id, i);
      const minute = minuteOf(now - start);
      const row = (buckets[minute] ??= PHASES.map(() => []));
      row[phase[i]].push(ms);
      if (now - lastYield >= YIELD_EVERY_MS) {
        progress(`sustained ${((now - start) / 1000).toFixed(0)} s of ${seconds} s`);
        await nextTurn();
        lastYield = performance.now();
      }
      if (now - start >= seconds * 1000) return finishSustained(buckets, seconds);
    }
  }
}

function finishSustained(buckets, seconds) {
  return {
    seconds,
    valid: !hidden, // a hidden tab is throttled: the run says nothing
    minutes: buckets.map((row, minute) => {
      const all = row.flat();
      return {
        minute,
        overall: summarize(all),
        phases: PHASES.map((phase, p) => ({ phase, ...summarize(row[p]) })),
      };
    }),
  };
}

// --- rendering -------------------------------------------------------------

function table(head, rows) {
  const cells = (tag, xs) => `<tr>${xs.map((x) => `<${tag}>${x}</${tag}>`).join("")}</tr>`;
  return `<table>${cells("th", head)}${rows.map((r) => cells("td", r)).join("")}</table>`;
}

const statRow = (label, s) => [
  label,
  s.n,
  fmt(s.p50),
  fmt(s.p95),
  s.indicativeP99 ? `${fmt(s.p99)}*` : fmt(s.p99),
  fmt(s.max),
];

function render() {
  const sceneHtml = result.scenes
    .map(
      (r) =>
        `<h3>${r.scene}</h3>` +
        table(
          ["phase", "n", "p50", "p95", "p99", "max"],
          [...r.phases.map((p) => statRow(p.phase, p)), statRow("<b>all</b>", r.overall)],
        ) +
        `<p class="note">cold first pass: p50 ${fmt(r.cold.p50)} ms, max ${fmt(r.cold.max)} ms; ` +
        `warm-up ${r.warmPasses} pass(es)${r.warmedUp ? "" : " — NEVER settled"}; ` +
        `primitives per frame: ${r.phases.map((p) => Math.round(p.primsPerFrame)).join(" / ")}</p>`,
    )
    .join("");
  const fpHtml = result.fingerprints.length
    ? table(
        ["scene", "bit-exact (wasm / native)", "", "primitives (wasm / native)", ""],
        result.fingerprints.map((f) => [
          f.scene,
          `${f.bitExact.wasm}<br>${f.bitExact.native}`,
          f.bitExact.match ? "match" : "differs (expected: libm, see README)",
          `${f.structural.wasm} / ${f.structural.native}`,
          f.structural.match ? "match" : "<b>MISMATCH</b>",
        ]),
      )
    : "";
  const s = result.sustained;
  const susHtml = s
    ? `<h3>Sustained ${s.seconds} s${s.valid ? "" : " — INVALID: the page was hidden"}</h3>` +
      `<p class="note">per minute: p50 and p95 overall, then p95 by phase</p>` +
      table(
        ["min", "n", "p50", "p95", "facetas", "barrido", "rayos-x"],
        s.minutes.map((m) => [
          m.minute + 1,
          m.overall.n,
          fmt(m.overall.p50),
          fmt(m.overall.p95),
          ...m.phases.map((p) => fmt(p.p95 ?? null)),
        ]),
      )
    : "";
  $("tables").innerHTML = sceneHtml + fpHtml + susHtml;
  $("json").value = JSON.stringify(result, null, 2);
}

function setStatus(text) {
  $("status").textContent = text;
}

async function copyJson() {
  const box = $("json");
  box.select();
  try {
    if (navigator.clipboard) await navigator.clipboard.writeText(box.value);
    else if (!document.execCommand("copy")) throw new Error("copy refused");
    setStatus("JSON copied");
  } catch {
    setStatus("Could not copy by itself: the JSON is selected, use the system Copy.");
  }
}

// --- the buttons -----------------------------------------------------------

async function runBench() {
  hidden = false;
  result.date = new Date().toISOString();
  result.timerResolutionMs = timerResolution();
  $("resolution").textContent =
    `timer step ${result.timerResolutionMs === null ? "?" : result.timerResolutionMs.toFixed(3)} ms` +
    (result.timerResolutionMs > 0.1 ? " — coarse: read short frames with care" : "");
  result.scenes = [];
  for (const scene of SCENES) {
    result.scenes.push(await measureScene(scene, setStatus));
    render();
  }
  result.fingerprints = fingerprints();
  render();
  setStatus(hidden ? "Done, but the page was hidden during the run: repeat it" : "Done");
}

async function runSustainedButton() {
  result.date ??= new Date().toISOString();
  result.sustained = await runSustained(sustainedSeconds, setStatus);
  render();
  setStatus(result.sustained.valid ? "Sustained run done" : "Sustained run INVALID (page hidden)");
}

async function guarded(work) {
  for (const b of document.querySelectorAll("button")) b.disabled = true;
  try {
    await work();
  } catch (e) {
    setStatus(`Error: ${e.message}`);
  } finally {
    for (const b of document.querySelectorAll("button")) b.disabled = false;
  }
}

async function main() {
  $("run").addEventListener("click", () => guarded(runBench));
  $("sustained").addEventListener("click", () => guarded(runSustainedButton));
  $("copy").addEventListener("click", copyJson);
  $("sustained").textContent = `Sustained run (${sustainedSeconds} s)`;
  $("minnote").textContent = `≥ ${minPerPhase} samples per phase`;
  try {
    await load();
    setStatus("Ready");
    const auto = params.get("auto");
    if (auto === "bench" || auto === "both") await guarded(runBench);
    if (auto === "sustained" || auto === "both") await guarded(runSustainedButton);
  } catch (e) {
    setStatus(`Could not load ${WASM_URL}: ${e.message}. Build it first (README).`);
  }
}

main();
