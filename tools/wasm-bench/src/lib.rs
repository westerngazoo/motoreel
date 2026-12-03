//! R-0026 / SPEC-0026: the two orbit reels' geometry as `extern "C"`
//! functions, for a static page to time in a browser.
//!
//! The scenes are the examples' own sources, read in place exactly as
//! `crates/motoreel/benches/orbit.rs` reads them (prior art: that file), so
//! the reels, the native bench and this harness cannot drift apart. Only
//! geometry is exposed (`orbit::frame`: evaluation, depth order, finish, down
//! to `Vec<Prim2>`); rasterising is not part of what the Estudio runs.

use std::cell::OnceCell;

use motoreel::Scene;

use crate::studio::Framing;
use crate::timeline::Xray;

#[path = "../../../crates/motoreel/benches/common/mod.rs"]
#[allow(dead_code)]
mod common;
#[path = "../../../crates/motoreel/examples/curl_orbit/encode.rs"]
#[allow(dead_code)]
mod encode;
#[path = "../../../crates/motoreel/examples/curl_orbit/kit.rs"]
mod kit;
#[path = "../../../crates/motoreel/examples/curl_orbit/orbit.rs"]
#[allow(dead_code)]
mod orbit;
#[path = "../../../crates/motoreel/examples/curl_orbit/palette.rs"]
mod palette;
#[path = "../../../crates/motoreel/examples/gym_orbit/props.rs"]
mod props;
#[path = "../../../crates/motoreel/examples/curl_orbit/rig.rs"]
mod rig;
#[path = "../../../crates/motoreel/examples/curl_orbit/set.rs"]
mod set;
#[path = "../../../crates/motoreel/examples/curl_orbit/studio.rs"]
#[allow(dead_code)]
mod studio;
#[path = "../../../crates/motoreel/examples/curl_orbit/timeline.rs"]
mod timeline;

// The two examples' `scene.rs`, under names that tell them apart.
#[path = "../../../crates/motoreel/examples/curl_orbit/scene.rs"]
mod curl;
#[path = "../../../crates/motoreel/examples/gym_orbit/scene.rs"]
mod gym;

/// The reels' frame rate (`studio.rs`), as in the bench.
const FPS: f64 = 30.0;

/// What an `extern "C"` export answers for an id or index that names nothing.
/// A C ABI has no `Result`, so the typed error stays inside and this number
/// is its edge form; `bench.js` names it once.
pub const INVALID: i32 = -1;

/// An id or frame index outside the two reels' ranges.
#[derive(Debug, PartialEq, Eq)]
pub struct OutOfRange;

/// The x-ray phase of a frame, in the order `bench.js` indexes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Facetas = 0,
    Barrido = 1,
    RayosX = 2,
}

struct Reel {
    scene: Scene,
    framing: Framing,
}

thread_local! {
    // wasm32-unknown-unknown is single-threaded: a thread-local is the safe
    // way to hold the scenes (no `unsafe`, no `static mut`, no leak).
    static REELS: OnceCell<[Reel; 2]> = const { OnceCell::new() };
}

fn build() -> [Reel; 2] {
    [
        Reel {
            scene: curl::scene(),
            framing: curl::FRAMING,
        },
        Reel {
            scene: gym::scene(),
            framing: gym::FRAMING,
        },
    ]
}

/// Runs `f` on reel `id`, building both scenes first if nobody has yet.
///
/// Errors: `OutOfRange` when `id` is not 0 (curl_orbit) or 1 (gym_orbit).
fn with_reel<T>(id: i32, f: impl FnOnce(&Reel) -> T) -> Result<T, OutOfRange> {
    let index = usize::try_from(id).map_err(|_| OutOfRange)?;
    REELS.with(|reels| reels.get_or_init(build).get(index).map(f).ok_or(OutOfRange))
}

/// The number of reels: ids `0..scene_count()` are valid.
pub fn scene_count() -> usize {
    2
}

/// The frames of a reel's timeline: `ceil(DURATION * 30)`, as the bench.
///
/// Errors: `OutOfRange` for an `id` that names no reel.
pub fn frame_count(id: i32) -> Result<usize, OutOfRange> {
    with_reel(id, |_| (timeline::DURATION * FPS).ceil() as usize)
}

fn time_of(i: usize) -> f64 {
    i as f64 / FPS
}

/// The x-ray phase of frame `i` of reel `id`.
///
/// Errors: `OutOfRange` for an `id` or `i` that names no frame.
pub fn phase_of(id: i32, i: i32) -> Result<Phase, OutOfRange> {
    let i = checked_index(id, i)?;
    Ok(match timeline::at(time_of(i)).xray {
        Xray::Off => Phase::Facetas,
        Xray::Sweep(_) => Phase::Barrido,
        Xray::On => Phase::RayosX,
    })
}

/// Draws frame `i` of reel `id` and returns how many primitives it holds:
/// the call the page times.
///
/// Errors: `OutOfRange` for an `id` or `i` that names no frame.
pub fn frame_prims(id: i32, i: i32) -> Result<usize, OutOfRange> {
    let i = checked_index(id, i)?;
    with_reel(id, |r| orbit::frame(&r.scene, &r.framing, time_of(i)).len())
}

fn checked_index(id: i32, i: i32) -> Result<usize, OutOfRange> {
    let index = usize::try_from(i).map_err(|_| OutOfRange)?;
    if index < frame_count(id)? {
        Ok(index)
    } else {
        Err(OutOfRange)
    }
}

/// Every frame of reel `id` folded with the bench's own `Fingerprint`: bit
/// for bit what `cargo bench -p motoreel --bench orbit` prints.
///
/// Errors: `OutOfRange` for an `id` that names no reel.
pub fn fingerprint_of(id: i32) -> Result<u64, OutOfRange> {
    with_reel(id, |r| {
        let mut print = common::Fingerprint::new();
        for i in 0..(timeline::DURATION * FPS).ceil() as usize {
            print.add(&orbit::frame(&r.scene, &r.framing, time_of(i)));
        }
        // `hex()` is the bench's only accessor; sixteen hex digits always parse.
        u64::from_str_radix(&print.hex(), 16).unwrap_or(0)
    })
}

/// The primitives over the whole timeline of reel `id`: a check on the
/// frames' shape that does not depend on the last bit of `sin`/`cos`.
///
/// Errors: `OutOfRange` for an `id` that names no reel.
pub fn prim_total_of(id: i32) -> Result<u64, OutOfRange> {
    with_reel(id, |r| {
        (0..(timeline::DURATION * FPS).ceil() as usize)
            .map(|i| orbit::frame(&r.scene, &r.framing, time_of(i)).len() as u64)
            .sum()
    })
}

/// Builds both scenes now, untimed, so no timed call pays for the OBJ parse
/// and the tracks. Returns the number of reels.
#[no_mangle]
pub extern "C" fn scene_init() -> i32 {
    REELS.with(|reels| {
        reels.get_or_init(build);
    });
    scene_count() as i32
}

/// Export of [`frame_prims`]: the primitive count, or [`INVALID`].
#[no_mangle]
pub extern "C" fn frame(id: i32, i: i32) -> i32 {
    frame_prims(id, i)
        .ok()
        .and_then(|n| i32::try_from(n).ok())
        .unwrap_or(INVALID)
}

/// Export of [`frame_count`]: the frame count, or [`INVALID`].
#[no_mangle]
pub extern "C" fn frames(id: i32) -> i32 {
    frame_count(id)
        .ok()
        .and_then(|n| i32::try_from(n).ok())
        .unwrap_or(INVALID)
}

/// Export of [`phase_of`]: 0 faceted, 1 sweep, 2 x-ray, or [`INVALID`].
#[no_mangle]
pub extern "C" fn phase(id: i32, i: i32) -> i32 {
    phase_of(id, i).map_or(INVALID, |p| p as i32)
}

/// Export of [`fingerprint_of`]; `0` (never a real FNV result) for a bad id.
#[no_mangle]
pub extern "C" fn fingerprint(id: i32) -> u64 {
    fingerprint_of(id).unwrap_or(0)
}

/// Export of [`prim_total_of`]; `0` for a bad id.
#[no_mangle]
pub extern "C" fn prim_total(id: i32) -> u64 {
    prim_total_of(id).unwrap_or(0)
}
