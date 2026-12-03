//! R-0026 AC5: the values the page compares against, pinned on the host, and
//! the exports' answers to ids and indices that name no frame.
//!
//! The native values are what `cargo bench -p motoreel --bench orbit` prints
//! (`curl_orbit fingerprint 5f809c71fd7cbd0d`, `gym_orbit ... 2a7c94c6e2178e61`,
//! 2026-12-03, garust 5aae4a9); the primitive totals were counted in the same
//! run. If one of these moves, `bench.js`'s constants move with it.
//!
//! Run it as `cargo test --release`. The *bit-exact* fingerprint is a property
//! of an optimised build: an unoptimised host build draws the same shape (same
//! primitive totals) with other last bits (curl_orbit `38221d43a49b679b`,
//! 2026-12-03), so that one test is compiled only without debug assertions.

use motoreel_wasm_bench::{
    fingerprint_of, frame, frame_count, frame_prims, phase_of, prim_total_of, scene_count,
    OutOfRange, Phase, INVALID,
};

const CURL: i32 = 0;
const GYM: i32 = 1;

#[cfg(not(debug_assertions))]
#[test]
fn ac5_native_fingerprints_are_the_benchs() {
    assert_eq!(fingerprint_of(CURL), Ok(0x5f80_9c71_fd7c_bd0d));
    assert_eq!(fingerprint_of(GYM), Ok(0x2a7c_94c6_e217_8e61));
}

#[test]
fn ac5_native_primitive_totals() {
    assert_eq!(prim_total_of(CURL), Ok(151_770));
    assert_eq!(prim_total_of(GYM), Ok(179_086));
}

#[test]
fn ac2_both_reels_run_the_benchs_150_frames_and_three_phases() {
    assert_eq!(scene_count(), 2);
    for id in [CURL, GYM] {
        assert_eq!(frame_count(id), Ok(150));
        let phases: Vec<Phase> = (0..150).map(|i| phase_of(id, i).unwrap()).collect();
        for p in [Phase::Facetas, Phase::Barrido, Phase::RayosX] {
            assert!(phases.contains(&p), "{p:?} appears in scene {id}");
        }
        assert_eq!(phases[0], Phase::Facetas);
    }
}

#[test]
fn a_frame_returns_its_primitive_count() {
    let n = frame_prims(CURL, 0).unwrap();
    assert!(n > 0);
    assert_eq!(frame(CURL, 0), i32::try_from(n).unwrap());
}

#[test]
fn rejected_ids_and_indices_are_typed_errors_and_the_sentinel_at_the_edge() {
    assert_eq!(frame_prims(2, 0), Err(OutOfRange));
    assert_eq!(frame_prims(-1, 0), Err(OutOfRange));
    assert_eq!(frame_prims(CURL, 150), Err(OutOfRange));
    assert_eq!(frame_prims(CURL, -1), Err(OutOfRange));
    assert_eq!(frame_count(7), Err(OutOfRange));
    assert_eq!(phase_of(CURL, 150), Err(OutOfRange));
    assert_eq!(fingerprint_of(2), Err(OutOfRange));
    assert_eq!(prim_total_of(-1), Err(OutOfRange));
    assert_eq!(frame(2, 0), INVALID);
    assert_eq!(frame(CURL, 150), INVALID);
    assert_eq!(INVALID, -1);
}
