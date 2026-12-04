# SPEC-0026 — The wasm frame-time harness

- **Status:** Draft
- **Realizes:** R-0026
- **Author:** Claude (with the owner)
- **Created:** 2026-12-03
- **Depends on:** SPEC-0022 (`benches/orbit.rs`, `benches/common`)
- **Module(s):** `tools/wasm-bench/` (new, outside the workspace); nothing under `crates/`

## 1. Motivation

R-0026: measure the orbit reels' geometry per frame in a phone's browser. The native bench
(`benches/orbit.rs`) is the template; this spec moves its scenes into a `wasm32` library the
browser times from outside, and says how the page, the fingerprint and the sustained run work.

## 2. Design

### 2.1 Layout

```
tools/wasm-bench/
  Cargo.toml        own [workspace]; package motoreel-wasm-bench; crate-type cdylib + rlib;
                    the workspace's release profile, copied (a crate with its own
                    [workspace] ignores the root's), and garust by the root's rev (OQ-1)
  tests/native.rs   the native values of AC5, and the exports' rejected inputs
  Cargo.lock        committed, seeded from the root's so shared packages keep their versions
  .gitignore        /target
  src/lib.rs        the module list (as benches/orbit.rs) + the exports (§2.3)
  index.html        the page (markup and style)
  assets/           goose-mark.svg, the owner's mark in the page header (a verbatim copy,
                    served from the same directory: the page makes no external request)
  bench.js          loads the wasm, times, aggregates, exports JSON
  README.md         build, serve, phone, protocol
```

One concern per file: `lib.rs` is "the scenes, as `extern "C"` functions"; `bench.js` is "time
those functions and report"; `index.html` is the page's skeleton. The pure statistics in
`bench.js` (percentile, per-minute buckets) are separate functions with no DOM access, so they
can be run from Node by anyone who wants to check them.

### 2.2 The scenes, in place (AC2)

`lib.rs` repeats `benches/orbit.rs`'s `#[path]` list verbatim (the same ten modules) and adds
`benches/common/mod.rs` for `Fingerprint`, so the hash is the bench's own code, not a copy.
Paths are relative to `src/`: `../../../crates/motoreel/examples/...`. The `include_str!` of the
props' `.obj` files resolves from the module file's own location, so it works under `#[path]`
unchanged. The modules that only the examples' `main` uses (`encode`, parts of `studio`) compile
for `wasm32-unknown-unknown` (`std::process`, `std::time::Instant` and `std::thread` exist as
stubs there) and are never called, so `#[allow(dead_code)]` as in the bench and no change to
them.

### 2.3 Exports (AC3, AC4, AC5)

All `extern "C"`, no `wasm-bindgen`, integers only. Returns are `i32` (so JS reads them as
the number they are: a `u32` above 2^31 would arrive negative) except the fingerprint,
a `u64`, which JS receives as a `BigInt` (Chrome 85+, 2020):

| Export | Meaning |
|--------|---------|
| `scene_init() -> i32` | builds both scenes now (the OBJ parse and the tracks), untimed, so no timed call pays for it; returns `scene_count()` |
| `scene_count() -> i32` | 2: `0` curl_orbit, `1` gym_orbit |
| `frames(id) -> i32` | `ceil(DURATION * 30)`, the bench's count |
| `phase(id, i) -> i32` | 0 faceted, 1 sweep, 2 x-ray (`timeline::at(t).xray`, as the bench) |
| `frame(id, i) -> i32` | **the timed call**: `orbit::frame(scene, framing, i / 30.0)`; returns the primitive count so the work cannot be optimised away |
| `fingerprint(id) -> u64` | stateless: every frame of the scene folded with the bench's own `Fingerprint`, untimed (bit-exact, AC5 a) |
| `prim_total(id) -> u64` | the primitives over the whole timeline, untimed (structural, AC5 b) |

`INVALID` (`-1`, and `0` for the two `u64`s) answers an out-of-range `id` or `i`; `bench.js`
names it once. Inside, `reel(id)` and `frame` return `Result<_, OutOfRange>`, and one
function at the boundary maps it to the sentinel: a C ABI has no `Result`, so a typed
error inside and a number at the edge is the whole of it (`CLAUDE.md` §6).

State is one `thread_local!` holding both reels in a `OnceCell` (the target is single-threaded:
no `unsafe`, no `static mut`, no leak); `scene_init` fills it, and any export reaching it
first fills it too, so the exports are total.

### 2.4 The page (AC4–AC7)

- **Loading.** `fetch` + `arrayBuffer` + `WebAssembly.instantiate` (not `instantiateStreaming`,
  which needs the server to send `application/wasm`), then `scene_init()`. Every export result
  is checked against `INVALID`.
- **Measure.** One sample is one `frame(id, i)` call between two `performance.now()` reads,
  stored in a preallocated `Float64Array` (no allocation in the loop). The **first pass**
  over each scene is kept apart as the *cold* figure (V8 starts wasm in its baseline tier and
  tiers up on another thread; the first drag of a session pays for it). **Warm-up** then
  repeats untimed passes until two consecutive pass medians agree within 5% (at most 20
  passes; the count is reported). Then timeline passes until each phase has ≥ 300 samples
  (`?min=` raises it; the page marks p99 "indicative" under 1000 samples, because over 300 it
  is the fourth-largest value). Statistics: p50, p95, p99 (nearest rank, the
  `common::percentile` definition: the `ceil(n·p)`-th smallest), min, max and `n`.
  The loop yields to the event loop (`setTimeout 0`) once every ~250 ms of work, not
  inside a timed call, so the page repaints without handing a phone's governor an idle
  gap every few frames.
- **Timer resolution.** Measured, not assumed: the smallest non-zero step between
  consecutive `performance.now()` reads over a 20 ms spin; a warning shows when it is above
  0.1 ms (Chrome rounds to 100 µs; Firefox and Safari to more).
- **Fingerprints.** Per scene, `fingerprint` and `prim_total` against the native values
  held in one constant in `bench.js` (`curl_orbit 5f809c71fd7cbd0d`, 151770 primitives;
  `gym_orbit 2a7c94c6e2178e61`, 179086; from `cargo bench -p motoreel --bench orbit` at the
  pinned garust rev, 2026-12-03). The same values are asserted by a native test (§6), the
  one that goes red if they ever move. Two rows, two verdicts (AC5).
- **Sustained.** A button runs the two scenes alternately, back to back, for 5 minutes (a
  scene's whole timeline per turn); each minute's p50 and p95, overall and per phase, with
  sample counts, go in the series. R-0026 OQ-3 settles the pacing; the default is back to
  back. `visibilitychange` is recorded: a run in which the page was ever hidden is marked
  `invalid` in the JSON. A Wake Lock would need a secure context, which an `http://` LAN page
  is not, so the README says to set the screen timeout to its maximum instead.
- **JSON.** One object: `schema`, `date`, `userAgent`, `hardwareConcurrency`, `deviceMemory`
  (null on an insecure page, where Chrome withholds it), `timerResolutionMs`, `build` (the
  wasm's byte length), `scenes[]` (per phase and overall: n, p50, p95, p99, min, max, cold;
  warm-up passes; primitives per frame), `fingerprints` (per scene: wasm, native, match, for
  both kinds), `sustained` (`valid`, series). Copy: `navigator.clipboard.writeText` when it
  exists, else select a `<textarea>` and `document.execCommand("copy")`; the textarea is
  always visible, so selecting by hand also works.

### 2.5 What is deliberately not here

No Web Worker, no threads, no SIMD, no raster, no scoring or thresholds: the page prints the
numbers, the owner decides. The p95 ≤ 16 ms goal is written in the README as the line to read
against, not enforced.

## 3. Code outline

```rust
// tools/wasm-bench/src/lib.rs  (not final)
#[path = "../../../crates/motoreel/benches/common/mod.rs"]
#[allow(dead_code)]
mod common;
#[path = "../../../crates/motoreel/examples/curl_orbit/encode.rs"]
#[allow(dead_code)]
mod encode;
// ... the bench's other modules, same names and attributes ...

const FPS: f64 = 30.0;
const INVALID: i32 = -1;

/// An `id` or frame index outside the two reels' ranges.
#[derive(Debug, PartialEq)]
pub struct OutOfRange;

struct Reel { scene: Scene, framing: &'static studio::Framing }

thread_local! { static REELS: OnceCell<[Reel; 2]> = const { OnceCell::new() }; }

/// One frame's primitive count; `OutOfRange` for an id or index with no frame.
pub fn frame_prims(id: i32, i: i32) -> Result<usize, OutOfRange> { /* REELS.with(..) */ }

#[no_mangle]
pub extern "C" fn frame(id: i32, i: i32) -> i32 {
    frame_prims(id, i).ok().and_then(|n| i32::try_from(n).ok()).unwrap_or(INVALID)
}
```

The `pub` Rust-level functions (`frame_prims`, `fingerprint_of`, `prim_total_of`) are what
`tests/native.rs` calls on the host; the `extern "C"` ones are one-line mappings of them.

```js
// bench.js (not final): pure, no DOM, runnable from Node
export function percentile(sorted, p) { return sorted[Math.max(1, Math.ceil(sorted.length * p)) - 1]; }
```

## 4. Non-goals

- Anything that is R-0026 §4's non-goals: raster, GPU, CI, regression thresholds, workers.
- A `Makefile`, a bundler, `wasm-bindgen`, `wasm-pack`, a JS test framework (alternative
  rejected for each: more tooling for two functions and a page).
- A third scene, or timing `anatomy` (the native bench has it; the Estudio does not draw it).

## 5. Open questions

- **OQ-1.** R-0026 OQ-1 (the second garust pin) and OQ-3 (pacing) are the owner's. The
  harness lock must move with the root's on a garust bump; the README says so.
- **OQ-2.** Whether the harness builds `motoreel` with `default-features = false` (≈ 12 KB
  and the `ab_glyph` stack less): only if the reels carry no text, which the compile settles;
  default features stay otherwise, to be the build the Estudio ships.

## 6. Acceptance criteria

Maps to R-0026 AC1–AC10.

- [x] AC1: `cargo metadata --no-deps` of the root has no `motoreel-wasm-bench`; `cargo tree -p motoreel --no-default-features` is unchanged; `git diff main -- crates` is empty.
- [x] AC2: `grep` shows no scene source in `tools/wasm-bench/src` beyond `#[path]` lines, the frame call and the constants.
- [x] AC3: `cargo build --release --target wasm32-unknown-unknown` is warning-free; `cargo tree` of the harness lists `motoreel`, `garust` and what `motoreel` itself brings; the profile equals the root's.
- [x] AC4–AC7: the page, run in desktop Chrome, fills the tables, the fingerprint row, the sustained series (a shortened run by query string `?sustained=10` seconds for the check) and a JSON that `JSON.parse` accepts.
- [x] AC5: `cargo test` in the crate pins the native fingerprints and primitive totals (and the rejected ids); in Chrome the structural row matches, and the bit-exact row either matches or the README explains it with the evidence.
- [x] AC8: the desktop run is recorded in the PR; **the phone run is not done and not claimed**: only the owner can run it.
- [x] AC9: the README's commands are executed as written from a clean clone path.
- [x] AC10: `cargo test --workspace`, clippy and fmt are green; `checks.yml` is byte-unchanged.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-03 | `extern "C"` exports, no wasm-bindgen | Two integer-in, integer-out functions do not earn a dependency or a generated glue file; wasm-bindgen is the alternative rejected |
| 2026-12-03 | Per-call samples, not the minimum of rounds | The bench's minimum of rounds estimates a frame's own cost on a quiet desktop; on a phone the spikes (GC, throttling, other apps) are the finding, so a p95 over single calls is what the Estudio would feel |
| 2026-12-03 | Fingerprint by the bench's own `common::Fingerprint`, read in place | One hash, so a mismatch is the platform and not a second implementation |
| 2026-12-03 | A second, structural check beside the bit-exact one (architect review) | wasm's libm differs from the host's in the last ulp, so the bit-exact row is expected to mismatch (measured: same primitive counts, other bits); a check that always fails says nothing |
| 2026-12-03 | `i32` returns and a `u64` fingerprint, not `u32` halves (architect review) | JS reads a `u32` above 2^31 as negative; `BigInt` interop is in every Chrome since 2020 |
| 2026-12-03 | The workspace release profile is copied into the crate (architect review) | A crate with its own `[workspace]` ignores the root's profile; measured ≈ 7% without it, so the phone and native figures would not be comparable |

## Changelog

- 2026-12-03: created (Draft).
- 2026-12-03: revised after the architect's review (i32/u64 exports, structural fingerprint, copied release profile, steady warm-up, cold pass, validity of the sustained run); implemented; acceptance list checked on desktop Chrome. Found while implementing: the native bit-exact fingerprint holds only in release builds (debug gives `38221d43a49b679b` for `curl_orbit`), so `tests/native.rs` pins it under `not(debug_assertions)` only. Still Draft: owner acceptance pending.
- 2026-12-04: the page header carries the owner's Goosethropic goose mark (`assets/goose-mark.svg`), a verbatim copy, referenced by a relative path (owner decision, relayed). Layout checked at 375 px, light and dark; the dark fill of the mark blends into the dark background and the red strokes carry the shape. The mark is the owner's brand, not under the repository's license (see the harness README).
