# R-0026 — Frame time in a browser («arnés wasm de tiempo por cuadro»)

- **Status:** Accepted (implemented; QA sign-off pending)
- **Milestone:** M4 (throughput: measuring it, on the target a creator's tool will run on)
- **Owner:** Gustavo Delgadillo (westerngazoo)
- **Created:** 2026-12-03
- **Depends on:** R-0022 (the frame-time bench whose scenes and phases this repeats), R-0024 (garust by git, so the harness builds from a worktree)
- **Realized by:** SPEC-0026
- **QA:** `qa` agent run scoped to this requirement

## 1. Statement

The owner must be able to measure, **on a phone's browser**, how long motoreel's geometry
takes per frame: the same two orbit reels the native bench times (`curl_orbit`,
`gym_orbit`), through the same frame function, compiled to `wasm32-unknown-unknown` and
run by a static page. The page reports the per-frame distribution (p50, p95, p99) by
phase (faceted, sweep, x-ray) and by scene, a fingerprint that says whether the frames
are the ones the native build draws, a long run that shows thermal throttling, and a
JSON the owner can copy back.

It measures **geometry only** (`orbit::frame`: evaluation, depth order, finish, down to
`Vec<Prim2>`). Rasterising is not in it: the interactive path hands the `Prim2` to the
host's own canvas, so `PpmSink` is not what runs on the device.

## 2. Rationale

fitAI's Estudio (R-0069, ADR 0003: wasm first, native later) draws interactively with
motoreel on a phone. The budget is 30 fps (33 ms a frame), with the geometry's p95 at
16 ms or less, on a deliberately slow device (the owner's Ulefone). What exists:

- Native, M-series (R-0022's bench): geometry about 2.0 ms a frame (`curl_orbit`),
  2.2 ms (`gym_orbit`), x-ray about 1.4× that.
- A fitAI spike in wasm, **before** R-0022's depth-order speed-up (4–9× on the order):
  19 ms faceted, 48 ms x-ray. Nobody has repeated it.

Nothing measures wasm on a phone with the current code. A number from the real device
decides whether the Estudio can draw interactively, drop quality while dragging, or must
change approach; guessing from an M-series figure would decide it wrongly in either
direction.

## 3. Acceptance criteria

- **AC1. Outside the workspace.** The harness is a crate of its own under `tools/`, with
  its own (empty) `[workspace]`, not a member of the repository's. `cargo metadata` of
  the workspace does not list it, and `cargo tree -p motoreel --no-default-features` is
  byte-identical to before (R-0009 AC7, R-0024 AC8). Nothing under `crates/` changes.
- **AC2. The same scenes, in place.** `curl_orbit` and `gym_orbit` are the examples' own
  sources, read in place by `#[path]` as `benches/orbit.rs` does; the frame function,
  framing, 30 fps, frame count and phase assignment are those of that bench. No scene
  code is copied.
- **AC3. Builds for the browser.** `cargo build --release --target wasm32-unknown-unknown`
  in the crate succeeds with no warnings, with no dependency beyond what the examples
  themselves use (`motoreel`, `garust`, and whatever `motoreel` pulls in) and no GPU or
  windowing dependency. Its release profile is the workspace's (LTO, one codegen unit), so
  its figures are comparable with the native bench's.
- **AC4. What it measures.** For each scene the page times every frame call with
  `performance.now()`, after a warm-up that runs until the timing is steady (the first, cold pass is
  reported separately: it is what a first drag feels like), until at least 300 timed
  frames per phase exist (it repeats the timeline as needed; the page says when `n` is too
  small for p99 to mean much), and shows p50, p95 and p99 per phase
  (faceted, sweep, x-ray) and per scene. It also reports the primitives per frame and the
  timer's measured resolution (a browser coarsens `performance.now()`).
- **AC5. Same frames as native, two ways.** The page shows, for each scene, (a) the FNV
  fingerprint folded with the bench's own `Fingerprint` — bit-exact — and (b) the total
  count of primitives over the timeline — structural — each beside its native value and
  each with its own match/mismatch. (a) is expected to differ on wasm, because `sin`/`cos`
  differ in the last ulp between libm builds (project-specifics.md; verified 2026-12-03 in
  V8: same primitive counts, different bits); the README says so with the evidence, and the
  page never reports a mismatch as a pass. (b) must match. A native test in the crate pins
  both native values, so they cannot go stale unnoticed.
- **AC6. Throttling.** A sustained mode runs the scenes back to back for about five
  minutes and records the p95 (and p50) of each minute, overall and per phase, so a decline shows
  and a change in the frame mix does not pass for one. A run during which the page was
  hidden is marked invalid in the JSON (a backgrounded tab is throttled).
- **AC7. A JSON to copy.** The result exports as one JSON: `navigator.userAgent`,
  `hardwareConcurrency`, `deviceMemory` where the browser has it, the timer resolution,
  the build's identity, every statistic of AC4, the fingerprints of AC5 and the series of
  AC6. Copying works from an `http://` LAN address, where `navigator.clipboard` does not
  exist (the box is selectable by hand as the fallback).
- **AC8. It runs.** Verified in desktop Chrome: every statistic fills, the fingerprints
  are shown, the JSON is valid. **Not verifiable by the agent: a run on the phone.**
- **AC9. The owner can repeat it alone.** A short README in the crate: build, serve on
  the LAN with a stock static server (`python3 -m http.server`, no new script), open it on
  the phone (Chrome, same network, battery saver off), and the protocol: cold run and run
  after five minutes of continuous use, recording model, SoC, Chrome and Android versions.
- **AC10. The gates, unchanged.** The workspace's test, clippy and fmt commands are green
  and behave as before; CI is not touched.

## 4. Constraints & non-goals

- **No raster, no `PpmSink`.** Painting the `Prim2` (Flutter's canvas on the device) is
  not measured here and is the other half of a real frame; the harness reports the
  primitive count so the owner can reason about it. Measuring that half is a fitAI task.
- **No `wgpu`, no GPU dependency** (owner decision, 2026-12-03).
- **No new dependency in the workspace**, and none in the harness without naming it and
  the alternative rejected, before it is added.
- **Not a regression gate.** No threshold fails a build; it is a measuring tool the owner
  runs by hand. Wiring wasm into CI is a separate decision and not in this requirement.
- **Main thread, one instance.** It does not test Web Workers, threads or SIMD.
- **No scripts in Python.** The repository froze `tools/*.py`; new tooling is Rust (the
  page itself is plain HTML and JS).

## 5. Open questions

- ~~**OQ-1. A second garust pin.**~~ Settled 2026-12-03 as recommended. A crate outside the workspace cannot inherit
  `[workspace.dependencies]`, and the examples use `garust` directly, so the harness
  declares garust by git rev itself (same rev) and has its own `Cargo.lock`. R-0024's test
  walks only the root and `crates/*`, so it does not see it; the rev can drift on a bump.
  *Recommendation:* accept, with a comment at the declaration and a line in the README's
  bump note; guarding it with a test is possible but touches `crates/`, which this
  requirement leaves alone.
- ~~**OQ-2. Milestone.**~~ Settled 2026-12-03: M4. M4 is the nearest fit (throughput).
- ~~**OQ-3. Pacing of the sustained mode.**~~ Settled 2026-12-03: back to back. Back to back (worst case for heat) or paced at
  30 fps (what a drag really does)? *Recommendation:* back to back, the pessimistic bound;
  paced mode is easy to add if it is wanted (a later change, not this one).

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-03 | A requirement and spec are written for this tool (owner: «sí a las tres») | CLAUDE.md §1.1: nothing is implemented without them; R-0022's bench had the same |
| 2026-12-03 | Serve with `python3 -m http.server`; CI is not touched | Owner: no new scripts; changing CI needs his OK and he declined it |
| 2026-12-03 | **R-0026 accepted** with OQ-1 (the harness repeats garust's rev, with a comment and a README bump note), OQ-2 (M4) and OQ-3 (sustained mode back to back) as recommended | Owner: «acepto R-0026 y las tres OQ como están» |

## Changelog

- 2026-12-03: created (Draft).
- 2026-12-03: AC3 (release profile), AC4 (cold pass, steady warm-up), AC5 (two fingerprints) and AC6 (validity, per-phase buckets) sharpened after the architect's review of SPEC-0026.
- 2026-12-03: Accepted by the owner; OQ-1, OQ-2 and OQ-3 settled as recommended.
