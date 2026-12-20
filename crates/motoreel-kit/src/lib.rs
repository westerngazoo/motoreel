//! The generic 3D pieces that scenes built on motoreel share (R-0027), extracted from the
//! house's reels so no consumer keeps its own copy. Nothing here knows a figure (a human, a
//! machine) or a brand: figures stay with their authors and are passed in as meshes.
//!
//! - [`kit`]: the low-poly generators (capsule, sphere, prism, band, box, ink hull);
//! - [`tiempo`]: the speed-ramp clock (one scene clock) and the camera's soft ease;
//! - [`particulas`]: suspended beads in the scene (dust, drops).
//!
//! Determinism: the code moved without changing; the frames of the scenes that consume it hash
//! the same before and after (see the PR that introduced this crate).

pub mod kit;
pub mod particulas;
pub mod tiempo;
