# SPEC-0023 — The human figure

- **Status:** Draft
- **Realizes:** R-0023
- **Author:** Claude (main session) with owner
- **Created:** 2026-12-01
- **Depends on:** SPEC-0020 (`Obj`, `Axes::ZUp`), SPEC-0021 (`Peel`, `Material::mix`, the rig
  contract, the enclosure rule), SPEC-0018 (`Mesh`, `Object`, depth groups)
- **Module(s):** new `crates/motoreel/src/humano/` (`mod.rs`, `cuerpo.rs`, `ajuste.rs`,
  `postura.rs`, `sagital.rs`, `angulos.rs`, `capas.rs`), behind a new cargo feature `humano`
  (off by default); new `assets/humano/` (four files); `assets/LICENSES.md`; new
  `docs/human-figure.md`; new `tests/r0023_human_figure.rs` and golden
  `tests/golden/r0023_human_figure.ppm`; CI builds the feature on and off

## 1. Motivation

R-0023: the fbf reels' human figure (rotorf-sico, `fbf/motor/src/tres_d/humano*.rs` and
`fbf/motor/assets/humano/`), reviewed and approved, becomes the engine's, so a reel, an app or
another account fits it to a person and poses it without copying it.

The code moves **as it is**, renamed only where it named a reel, so that the fbf reels, once
they read it from here (R-0023 OQ-3), render the same bytes.

## 2. Design

### 2.1 The feature and the asset

`humano` (off by default) compiles the module and embeds the four files with `include_str!`
from `concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/humano/…")`, about 160 KB: off, a
binary carries none of it and the kernel stays garust-only (AC10). The crate is not published,
so a path outside the package is fine; publishing would move the files into the crate.

`cuerpo()` parses the three OBJ files and `joints.tsv` once (`OnceLock`) into `Cuerpo`:
`piel`, `musculo`, `hueso` (`Obj`), `nombres` (each part's first `usemtl`) and `juntas`
(segment → rest joint, asset frame). A committed file that does not parse is a broken checkout:
`cuerpo()` panics with the file and the parse error, the single panic of the module, documented
and exercised by a test that parses the committed files (`Cuerpo::cargar` is the fallible form
and returns `ErrorCuerpo`).

### 2.2 The frames

The **asset frame** is R-0021's (metres, y up, the figure facing +x, its right toward +z,
1.75 m tall, arms hanging). The **world** the module draws in is fbf's, unchanged: y up, the
figure facing +z, its left toward +x, the floor at y = 0, the shoulders' joints in the plane
z = 0. `al_mundo` maps one to the other (2.3).

### 2.3 The fit (`ajuste.rs`)

Two stages, as the fbf code does them, so the floating-point operations are the same:

1. **The base** (`Base { alto_hombro, brazo }`, metres): the whole figure scaled until the
   shoulder's joint is at `alto_hombro` (`escala`), and each arm's points stretched along y about
   the shoulder until the closed fist's grip point is `brazo` below it. `Base::del_cuerpo()` is
   the identity. This is fbf's `humano::Ajuste`.
2. **The segments** (`Medidas { muslo, espinilla, tronco, tobillo }`, metres): on top of the
   base, the thigh, the shank, the trunk (hip joint to shoulder joint) and the foot's height
   stretched along y about their upper joint (the foot from the floor) until their lengths are
   these. `Medidas::de_base(&Base)` returns the lengths the base already gives, the identity.
   This is fbf's `humano_sagital::Ajuste`.

`Base::new` and `Medidas::new` return `Result<_, ErrorMedidas>`: `ErrorMedidas::NoFinito`,
`NoPositivo` and `FueraDeRango` each carry the field's name (`&'static str`) and the value; the
range is 0.5× to 2× the asset's own length (AC5). The upper arm and the forearm are fitted
together (the base's `brazo`); fitting them apart is not in this spec (§4).

### 2.4 Poses (`postura.rs`, `sagital.rs`, `angulos.rs`)

```rust
/// How a figure stands: each segment's fitted rest points and its motor.
pub trait Postura {
    fn pista(&self, seg: &str) -> Track;
    fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3];
    fn puno(&self, seg: &str) -> bool;          // the hand drawn closed
    fn lado(&self) -> Option<&'static str>;     // the working side, if one
    fn pelvis_encima(&self) -> bool { false }   // the skin's pelvis as its own batch
}
```

- **`Sagital`** (fbf's `humano_sagital`, verbatim): built from a `Pose` (hip, knee, ankle in the
  plane, the trunk's, the head's and the foot's angles, `Brazos::Agarre { en, abre }` or
  `Brazos::Rectos { hacia }`), a `Base` and `Medidas`; each segment's motor puts its fitted rest
  joint on the pose's point and turns it to the pose's direction; the arm reaches its grip by
  two links, the elbow toward down and back. `con_pelvis_encima()`, `posado`, `articulacion`,
  `agarre`.
- **`Angulos`** (new, AC6 (b)): forward kinematics as R-0021's toy (`examples/anatomy_peel`):
  each segment turned about its fitted joint by a `Motor3` rotor, composed root to leaf
  (pelvis → torso → neck → head; torso → upper arm → forearm → hand; pelvis → thigh → shank →
  foot), then placed by one motor. A segment with no turn keeps its parent's motor.
- fbf's lateral raise (`humano::Pistas`) stays in fbf, implementing `Postura` (it is the reel's
  pose, not a general one).

### 2.5 Layers (`capas.rs`)

fbf's `humano_capas`, verbatim except that the materials come in from the caller, since the
palette is the account's (AC10):

```rust
pub struct Ropa { pub piel, pub short, pub tenis, pub tinta, pub hueso_rayos: Material }
pub struct Carne { pub musculo, pub sombra, pub carga, pub hueso: Material }
pub enum Grupo { Deltoides, Pectoral, Dorsal, Trapecio, Biceps, Triceps, Antebrazo, Abdomen,
                 Gluteo, Cuadriceps, Isquiotibiales, Pantorrilla }
pub enum Huesos { Ninguno, Vistos, Rayos }
pub struct Capas { pub piel: Option<f64>, pub musculo: f64,
                   pub enciende: [Option<(Grupo, f64)>; 3], pub hueso: Huesos,
                   pub fondo: Option<f64> }
pub const APAGA: f64 = 0.25;
pub const TINTA_SE_VA: f64 = 0.14;
pub fn contornos(ropa: &Ropa, p: &dyn Postura, piel: Option<f64>) -> Vec<Object>;
pub fn figura(ropa: &Ropa, carne: &Carne, p: &dyn Postura, c: Capas, con: Vec<Object>) -> Vec<Object>;
```

The order of `figura`'s output (AC7): the inside (bones per `Huesos`, then muscles), the skin
(peeled at `u` after its hulls are gone), then `con`; and, each after an empty edges object that
ends the depth group, the pelvis' skin (when `pelvis_encima`), the neck, the head. `contornos`
is the ink hulls, fading together over the first `TINTA_SE_VA` of the opening. The skin's
material names (`skin_blue`, `skin_shorts`, `skin_shoe`, `skin_ink`) bind to `Ropa`; a bone's
material (`inner_landmark`, `inner_bone`) decides whether it shows with `Huesos::Vistos`.

### 2.6 The contract (`docs/human-figure.md`)

Tables of the segments and their parents, the joints, the parts per segment, the groups and the
region each covers, the landmark bones; what `Capas::enciende`'s level may mean (a fade, or a
joint's moment on one scale) and may not (activation, a muscle's force); the limits (rigid
segments; muscle–muscle pairs with no order rule; hold the camera while the skin starts to
open); the fit's ranges; the provenance (pointer to `assets/LICENSES.md`).

## 3. Code outline

```rust
// crates/motoreel/src/lib.rs
#[cfg(feature = "humano")]
pub mod humano;

// crates/motoreel/src/humano/mod.rs
//! The human figure (R-0023): a faceted body in rigid segments, fitted, posed, drawn by layers.
mod ajuste; mod angulos; mod capas; mod cuerpo; mod postura; mod sagital;
pub use ajuste::{Base, ErrorMedidas, Medidas};
pub use angulos::Angulos;
pub use capas::{contornos, figura, Capas, Carne, Grupo, Huesos, Ropa, APAGA, TINTA_SE_VA};
pub use cuerpo::{cuerpo, Cuerpo, ErrorCuerpo};
pub use postura::Postura;
pub use sagital::{Brazos, Pose, Sagital};

// crates/motoreel/src/humano/ajuste.rs
impl Medidas {
    pub fn new(muslo: f64, espinilla: f64, tronco: f64, tobillo: f64) -> Result<Medidas, ErrorMedidas> {
        let propias = Medidas::de_base(&Base::del_cuerpo());
        for (campo, v, propio) in [("muslo", muslo, propias.muslo), /* … */] {
            if !v.is_finite() { return Err(ErrorMedidas::NoFinito { campo, valor: v }); }
            if v <= 0.0 { return Err(ErrorMedidas::NoPositivo { campo, valor: v }); }
            if !(0.5 * propio..=2.0 * propio).contains(&v) { return Err(ErrorMedidas::FueraDeRango { campo, valor: v }); }
        }
        Ok(Medidas { muslo, espinilla, tronco, tobillo })
    }
}
```

## 4. Non-goals

- The upper arm and the forearm fitted apart; widths (shoulders, hips) fitted to a person.
- Any reel's drawing (meters, labels, sets, cameras), any palette, any model of the body's
  physics.
- Generating the asset here (it is regenerated in rotorf-sico, R-0023 OQ-1).

## 5. Open questions

- **OQ-1. The feature's name and default.** Proposal: `humano`, off by default (160 KB of
  meshes stay out of binaries that do not draw a person).

## 6. Acceptance criteria

| R-0023 | Test (`tests/r0023_human_figure.rs`, feature `humano`) |
|---|---|
| AC1 | `ac1::the_asset_is_the_reviewed_bytes` (SHA-256 of the four files) |
| AC2 | `ac2::every_asset_file_has_a_licence_row` |
| AC3 | `ac3::every_part_rides_a_segment_inside_its_skin`, `ac3::every_part_is_wound_outward`, `ac3::each_hand_comes_open_and_closed` |
| AC4 | `ac4::a_plane_separates_each_landmark_from_each_muscle`, `ac4::the_layers_stay_low_poly`, `ac4::muscles_are_glass_and_bones_inner` |
| AC5 | `ac5::the_fit_puts_the_joints_at_the_lengths`, `ac5::bad_lengths_are_typed_errors_naming_the_field`, `ac5::the_assets_own_lengths_are_the_identity` |
| AC6 | `ac6::a_sagittal_pose_puts_the_joints_on_its_points` (three depths, 1e-9 m), `ac6::the_arm_reaches_its_grip`, `ac6::joint_angles_compose_root_to_leaf` |
| AC7 | `ac7::layers_give_the_parts_asked_for`, `ac7::batches_come_in_order`, `ac7::a_limb_group_lights_the_working_side`, `ac7::levels_are_clamped` |
| AC8 | `ac8::the_contract_names_every_segment_and_group` (the document against the asset) |
| AC9 | `ac9::two_renders_and_four_threads_are_byte_identical`, `ac9::the_golden_matches` |
| AC10 | `cargo tree -p motoreel --no-default-features --features humano` shows garust only; nothing named after an account |

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| | | |

## Changelog

- 2026-12-01: drafted.
