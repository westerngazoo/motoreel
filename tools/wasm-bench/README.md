# wasm-bench — motoreel's frame time in a phone's browser

Times the geometry of the two orbit reels (`curl_orbit`, `gym_orbit`) compiled to
`wasm32-unknown-unknown`: the same scenes and frame function as
`cargo bench -p motoreel --bench orbit`, read in place. Rasterising is **not** measured
(on the device, Flutter paints the `Prim2`). Requirement
[R-0026](../../requirements/0026-wasm-frame-bench.md), design
[SPEC-0026](../../specs/0026-wasm-frame-bench.md). Read **p95 against 16 ms** (30 fps = 33 ms
a frame).

This crate is not in the repository's workspace on purpose: the graph of `motoreel` stays
garust-only. Run its commands from this directory.

## Licence of the mark

`assets/goose-mark.svg` (the header logo) is the Goosethropic mark, a verbatim copy, and is a
brand of its owner: it is **not** covered by this repository's `MIT OR Apache-2.0`
licence, unless the owner says otherwise.

## Build

```bash
cd tools/wasm-bench
rustup target add wasm32-unknown-unknown   # once; check first: rustup target list --installed
cargo build --release --target wasm32-unknown-unknown
```

The page loads `target/wasm32-unknown-unknown/release/motoreel_wasm_bench.wasm` directly: no
copy step, no bundler.

## Serve it on the LAN

Any static server works; Python's ships with macOS (nothing to install, nothing to write):

```bash
cd tools/wasm-bench
python3 -m http.server 8000      # all interfaces
ipconfig getifaddr en0           # the computer's LAN address, e.g. 192.168.1.20
```

macOS may ask to allow incoming connections for Python: allow. Then, on the phone (same
Wi-Fi), open Chrome at `http://<that address>:8000/index.html`.

On `http://` Chrome offers no `navigator.clipboard` and withholds `deviceMemory` (it shows
as `null` in the JSON: that is not a bug). Copying works anyway (see *Copy the result*).
`adb reverse tcp:8000 tcp:8000` would give a `localhost` page with both, but the USB cable
charges the phone, which changes its heat: do not use it for the throttling run.

## Protocol (on the Ulefone)

Set up: battery saver **off**, screen timeout at its **maximum**, other apps closed, charger
unplugged (a charging phone is a warmer phone), phone at room temperature. Note the battery
level. Keep the screen on and the tab in front for every run: a hidden tab is throttled, and
the page marks a run that was ever hidden as invalid.

1. **Cold.** Force-stop Chrome, open the page, press **Run benchmark** (a minute or more on a
   slow phone). Press **Copy JSON** and paste it into a file named `cold.json`.
2. **Sustained.** Press **Sustained run** (5 minutes, the two scenes back to back: the worst
   case for heat). When it finishes, **Copy JSON** into `sustained.json`: it holds the p95 of
   each minute, overall and per phase. A p95 that climbs minute over minute is thermal
   throttling.
3. **Hot.** Straight after, without closing the page, press **Run benchmark** again and save
   `hot.json`: the figures after five minutes of continuous use.
4. Write down, next to the three files: **phone model, SoC, Chrome version**
   (`chrome://version`), **Android version**, battery level at the start of each run.

Query string options: `?min=1000` (samples per phase; the page flags p99 as indicative under
1000), `?sustained=60` (seconds), `?auto=bench|sustained|both` (run on load).

## Reading the page

- **Per phase** (faceted, sweep, x-ray) and **all**: `n`, p50, p95, p99, max, in milliseconds.
  Compare each p95 with 16 ms. During a drag the owner's decision is that quality may drop, so
  the facetas and rayos-x rows are the ones to read first; `barrido` is the sweep animation.
- **Cold first pass** is reported apart: V8 starts wasm in a baseline tier and compiles the
  optimised code on another thread, so the first frames of a session can be several times
  slower than the steady ones. It is what the first drag feels like.
- **Primitives per frame** let you reason about the other half of a real frame (painting them).
- **Fingerprints** (two checks, each against its native value):
  - *Primitives* (total over the timeline) must match. A mismatch means the harness is not
    drawing the native scenes: stop and report.
  - *Bit-exact* (the bench's own FNV over every primitive) is **expected to differ** on wasm.
    `sin`/`cos` come from a different libm there and differ in the last ulp
    (project-specifics.md); measured 2026-12-03 in desktop Chrome: `curl_orbit`
    `5d572208cc3a0777` against native `5f809c71fd7cbd0d`, `gym_orbit` `344a21532d02817b`
    against `2a7c94c6e2178e61`, with identical primitive counts. The native values hold only
    in an optimised build: an unoptimised native build gives `38221d43a49b679b` for
    `curl_orbit`. So the bit-exact check says "same shape, other last bits", never "same bits".
- **Timer step**: the browser coarsens `performance.now()` (Chrome: 0.1 ms). A frame of a few
  milliseconds is measured to a few percent; the page warns when the step is above 0.1 ms.

A desktop reference (Chrome on an M-series Mac, 2026-12-03, release wasm, 300+ samples per
phase): `curl_orbit` p50 4.0 ms, p95 5.2 ms; `gym_orbit` p50 4.5 ms, p95 5.7 ms; sustained
65 s flat (p95 5.7 ms in both minutes). Native on the same machine is about 2.0 and 2.2 ms,
so wasm costs about 2× native on V8, and a phone figure divided by this one is the factor
the Ulefone adds. Wasm times include building and dropping the `Vec<Prim2>`; the native
bench times the call and drops it after: not exactly like for like.

## Copy the result

**Copy JSON** uses the clipboard API where it exists and a text selection otherwise (an
`http://` LAN page has no clipboard API). The JSON is always visible in the box: if the button
says it could not copy, long-press the box, Select all, Copy. The JSON holds `userAgent`,
`hardwareConcurrency`, the timer step, every figure above and the sustained series.

## Tests and gates

```bash
cargo test --release     # native values of the fingerprints; --release matters (see above)
cargo clippy --all-targets -- -D warnings
cargo fmt --check
node stats.test.mjs      # the page's pure statistics
```

None of these is part of `cargo test --workspace`, and CI does not run them (owner decision,
2026-12-03). Building the wasm with no warnings is checked by hand, as above.

## Keeping it in step with the repository

- **garust's rev** is repeated in this `Cargo.toml` (a crate outside the workspace cannot
  inherit `[workspace.dependencies]`). On a garust bump, change both revs and run
  `cargo update -p garust` here too. The `Cargo.lock` here was seeded from the root's so shared
  packages keep the same versions.
- **The native values** in `bench.js` and `tests/native.rs` change only if the scenes or the
  garust rev do; `cargo test --release` goes red if they do.
