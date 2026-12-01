# SPEC-0023 — The human figure

- **Status:** Draft (revision 2, after the architect's review of revision 1)
- **Realizes:** R-0023
- **Author:** Claude (main session) with owner
- **Created:** 2026-12-01
- **Depends on:** SPEC-0020 (`Obj`, `Axes::ZUp`), SPEC-0021 (`Peel`, `Material::mix`, the rig
  contract, the enclosure rule), SPEC-0018 (`Mesh`, `Object`, depth groups)
- **Module(s):** new crate `crates/motoreel-humano/` (`src/lib.rs`, `cuerpo.rs`, `ajuste.rs`,
  `postura.rs`, `sagital.rs`, `angulos.rs`, `capas.rs`, `error.rs`; `assets/` with its
  `LICENSES.md`; `tests/r0023_human_figure.rs`, `tests/common/mod.rs`,
  `tests/golden/r0023_human_figure.ppm`, `tests/golden/r0023_fbf_reference.txt`); new
  `crates/motoreel/src/rig.rs` (the R-0021 rig helpers, shared); `crates/motoreel/examples/
  anatomy_peel/body.rs` switched to it (output unchanged); new `docs/human-figure.md`;
  `project-specifics.md` (the format-check command names the new package); the workspace
  `Cargo.toml`

## 1. Motivation

R-0023: the fbf reels' human figure (rotorf-sico, `fbf/motor/src/tres_d/humano*.rs` and
`fbf/motor/assets/humano/`), reviewed and approved, becomes the engine's, so a reel, an app or
another account fits it to a person and poses it without copying it.

The code moves **as it is**, so that the fbf reels, once they read it from here (R-0023 OQ-3),
render the same bytes. A test pins that (2.8), so no clean-up during the port can break it
silently.

## 2. Design

### 2.1 The crate and the asset

`motoreel-humano` depends on `motoreel` (default features off) and `garust`, nothing else. The
four files live in the package (`assets/`, 173 KB) and are embedded with
`include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/…"))`: no feature flag, no runtime
loading (a wasm consumer carries the meshes in the binary, which is what it needs). The gates
in `project-specifics.md` already cover a workspace member for build, test and clippy; the
format-check command gains `-p motoreel-humano`.

### 2.2 The shared rig helpers (`motoreel::rig`, English, no feature)

R-0021's rig contract is read in two places today (the anatomy example and fbf). The helpers
move to the core so this crate is not a third copy:

```rust
pub struct Joint { pub segment: String, pub parent: Option<String>, pub at: [f64; 3] }
pub fn joints(tsv: &str) -> Result<Vec<Joint>, RigError>;      // `segment parent x y z`, header line
pub fn segment(part: &str) -> &str;                              // `forearm_r.radius` → `forearm_r`
pub fn first_materials(obj: &str) -> BTreeMap<String, String>;   // each object's first `usemtl`
pub fn recolor(mesh: &Mesh, choose: impl Fn([f64; 3]) -> Material) -> Mesh;
pub enum RigError { Row { line: String } }
```

The anatomy example switches to them; its frames are byte-identical (its md5 check).

### 2.3 Loading (`cuerpo.rs`)

```rust
pub struct Cuerpo { /* piel, musculo, hueso: Obj; nombres; juntas: BTreeMap<String, [f64; 3]> */ }
impl Cuerpo {
    pub fn parse(piel: &str, musculo: &str, hueso: &str, juntas: &str) -> Result<Cuerpo, ErrorCuerpo>;
    pub fn junta_en_reposo(&self, seg: &str) -> Option<[f64; 3]>;   // asset frame
}
pub fn cuerpo() -> &'static Cuerpo;   // the embedded files, parsed once
pub enum ErrorCuerpo { Obj { archivo: &'static str, error: ObjError }, Fila { linea: String }, FaltaJunta { segmento: &'static str } }
```

`parse` requires the segments the module reads by name (`upper_arm_l`, `upper_arm_r`, `grip_l`,
`grip_r`, `thigh_l`, `shin_l`, `foot_l`, `neck`, `head`). `cuerpo()` calls `parse` on the
embedded bytes and panics on an error, with a justifying message: those bytes are a compile-time
constant that the crate's own tests parse, so the panic is unreachable in a build that passed
its tests (§6, «genuinely unreachable»). `parse` has its adversarial tests (a rig without a
shoulder, a bad row, a broken OBJ).

### 2.4 The frames

The **asset frame** is R-0021's (metres, y up, the figure facing +x, its right toward +z, arms
hanging). The **world** is fbf's: y up, the figure facing +z, its left toward +x, the floor at
y = 0, the shoulders' joints in the plane z = 0.

### 2.5 The fit (`ajuste.rs`): three stages, the fbf operations written out

Let `H = junta_en_reposo("upper_arm_l")` and `G = junta_en_reposo("grip_l")` (asset frame).

**Stage 1, the base** (`Base { alto_hombro, hombro_agarre }`, metres; fbf's `humano::Ajuste`):

```
escala = alto_hombro / H.y
k_brazo = hombro_agarre / (escala · (H.y − G.y))
al_mundo_base(seg, p):
    y = escala · p.y
    if seg starts with upper_arm_ | forearm_ | hand_ | grip_:
        yh = escala · H.y
        y  = yh + k_brazo · (y − yh)
    return [−escala · p.z, y, escala · (p.x − H.x)]
```

**Stage 2, the arm in two** (`TramosBrazo { brazo, antebrazo }`, optional; new): on top of stage 1,
with `E`, `W` the fitted elbow and grip of each side, the upper arm's points stretched along y
about the shoulder by `brazo / (H'.y − E'.y)`, and the forearm's, the hand's and the grip's by
`antebrazo / (E'.y − G'.y)` about the elbow and then moved with the elbow. Absent, none of these
operations run, so a figure without it is fbf's to the bit.

**Stage 3, the segments** (`Medidas { muslo, espinilla, tronco, tobillo }`; fbf's
`humano_sagital::Ajuste`), from the fitted heights `c = cadera.y`, `r = rodilla.y`,
`h = hombro.y`, `t = tobillo.y` of stages 1–2:

```
k_muslo = muslo / (c − r);  k_espinilla = espinilla / (r − t);
k_pie = tobillo / t;         k_tronco = tronco / (h − c)
thigh:          y' = c + (y − c) · k_muslo
shin:           y' = r + (y − r) · k_espinilla
foot:           y' = y · k_pie
pelvis, torso:  y' = h + (y − h) · k_tronco
```

`tronco` is therefore the **vertical** rest distance from the hip's joint to the shoulder's
(they are 25 mm apart front to back at rest, which the fit keeps). The identity values
(`Base::del_cuerpo()`, `Medidas::de(&Base)`) give the identity **up to rounding**: `a + (q − a)·1`
is not always `q` to the bit, and no special case is added for 1.

Validation: `Base::new`, `TramosBrazo::new`, `Medidas::new` return `ErrorMedidas::{NoFinito,
NoPositivo, FueraDeRango} { campo: &'static str, valor: f64 }`; the range is 0.5× to 2× the
asset's own length (so the effective stretch of stage 3 over a scaled base can exceed 2×:
documented).

### 2.6 Poses (`postura.rs`, `sagital.rs`, `angulos.rs`)

```rust
pub trait Postura {
    /// The motor that poses segment `seg`.
    fn pista(&self, seg: &str) -> Track;
    /// A rest point `p` of segment `seg` (asset frame), fitted, in the world, before `pista`.
    fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3];
    fn puno(&self, seg: &str) -> bool;
    fn lado(&self) -> Option<Lado>;
    fn pelvis_encima(&self) -> bool { false }
}
pub enum Lado { Izquierdo, Derecho }
pub struct Ajuste { pub base: Base, pub tramos: Option<TramosBrazo>, pub medidas: Option<Medidas> }
impl Ajuste { pub fn al_mundo(&self, c: &Cuerpo, seg: &str, p: [f64; 3]) -> [f64; 3]; pub fn junta(&self, c: &Cuerpo, seg: &str) -> Option<[f64; 3]>; }
pub fn piel(ropa: &Ropa, p: &dyn Postura, tinta: bool) -> Vec<(String, Mesh, Track)>;
pub fn mover(malla: &Mesh, f: impl Fn([f64; 3]) -> [f64; 3]) -> Mesh;
```

An implementation outside the crate (fbf's lateral raise) builds its `al_mundo` on
`Ajuste::al_mundo`: that is what makes its joints the fitted ones. A segment the pose does not
name keeps the identity motor (documented).

**`PoseSagital` and `Sagital`** (fbf's `humano_sagital`, its helpers untouched, including the
sign probe of the turns): `Sagital::new(&PoseSagital, Ajuste) -> Result<Sagital, ErrorPose>`
rejects, **before any arithmetic**, a point that is not finite and two consecutive joints
(hip–knee, knee–ankle, shoulder–grip) closer than 1 mm (`ErrorPose::{NoFinito, Coinciden}`),
so no NaN reaches a motor. `articulacion(seg) -> Option<[f64; 3]>`, `agarre(Lado) -> [f64; 3]`,
`con_pelvis_encima()`. **What AC6 (a) means exactly:** the drawn hip, knee and ankle are the
given points to 1e-9 m; the drawn shoulder is `cadera + R(torso)·(H − C)` with `H − C` the fitted
rest offset from the hip's joint to the shoulder's, to 1e-9 m; the grip is within 0.02 m of the
given grip point (the grip is 8 mm and 11.5 mm off the wrist's axis).

**`Angulos`** (new): `Angulos::new(ajuste: Ajuste, giros: &[(&str, Motor3)], lugar: Motor3,
manos: Manos, lado: Option<Lado>) -> Result<Angulos, ErrorPose>`. Each `Motor3` is a rotor about
the origin (its angle in radians, garust's convention), applied at the segment's **fitted**
joint as `T(j)·R·T(−j)`, relative to its parent, composed root to leaf by the `parent` column of
`joints.tsv` (one source, not a chain written by hand), then placed by `lugar`. An unknown
segment is `ErrorPose::Segmento`. `Manos::{Abiertas, Cerradas}` sets `puno`. It shares no helper
with `Sagital`.

### 2.7 Layers (`capas.rs`)

fbf's `humano_capas`, the materials from the caller (the palette is the account's):

```rust
/// The skin's materials, by the asset's names: `skin_blue` → `piel`, `skin_shorts` → `short`,
/// `skin_shoe` → `tenis`, `skin_ink` → `tinta`; and the x-ray's bone.
pub struct Ropa { pub piel: Material, pub short: Material, pub tenis: Material, pub tinta: Material, pub hueso_rayos: Material }
/// The muscles' looks: at rest, its shadow tone, the load colour, the bone seen with the muscles.
pub struct Carne { pub musculo: Material, pub sombra: Material, pub carga: Material, pub hueso: Material }
pub enum Grupo { Deltoides, Pectoral, Dorsal, Trapecio, Biceps, Triceps, Antebrazo, Abdomen, Gluteo, Cuadriceps, Isquiotibiales, Pantorrilla }
pub enum Huesos { Ninguno, Vistos, Rayos }
pub struct Capas { pub piel: Option<f64>, pub musculo: f64, pub enciende: [Option<(Grupo, f64)>; 3], pub hueso: Huesos, pub fondo: Option<f64> }
pub const APAGA: f64 = 0.25;
pub const TINTA_SE_VA: f64 = 0.14;
pub fn contornos(ropa: &Ropa, p: &dyn Postura, piel: Option<f64>) -> Vec<Object>;
pub fn figura_en(ropa: &Ropa, carne: &Carne, p: &dyn Postura, c: Capas, con: Vec<Object>) -> Vec<Object>;
```

**The composition contract** (rustdoc and `docs/human-figure.md`): a scene adds
`contornos(…)`, then **one empty edges object** (which ends their depth group), then its own set
and `figura_en(…)`. `figura_en`'s output: the inside (bones per `Huesos`, then muscles), the
skin (peeled at `u` once its hulls are gone), `con`; then, each after an empty edges object, the
pelvis' skin (when `pelvis_encima`), the neck, the head. A test checks the order on a sequence
composed this way.

### 2.8 Byte identity with fbf

`tests/golden/r0023_fbf_reference.txt` is exported from rotorf-sico at the commit of its merge
of 2026-12-01 by a small test there: for the fbf inputs (`Base { 0.818 · 1.75, 0.372 · 1.75 }`,
`Medidas` = Winter's lengths for 1.75 m, as `f64` literals), the `to_bits` of `Sagital`'s motors
for a squat and a leg press at k ∈ {0, 0.5, 1}, and a hash of the vertices and materials of
`figura_en` and `contornos` for `Capas::PIEL`, `MUSCULO` and `RAYOS`. This crate's test computes
the same and compares bit for bit.

### 2.9 Panics

One reachable by design: none. Unreachable, each with its message: `cuerpo()` on the embedded
bytes (2.3); `Mesh::new` in `mover` (an affine map of a valid convex mesh keeps it valid);
binding the asset's names in `piel` (`Ropa` covers every name the asset uses, tested);
`Peel::new` with constant arguments; `with_opacity` on values clamped to [0, 1];
`Peel::apply` on valid meshes.

### 2.10 Naming

The API is in Spanish (R-0023 OQ-2), identifiers in ASCII (`puno`, `musculo`), every public
item documented in English. Nothing is re-exported into `motoreel`'s root; a consumer that has
its own `Cuerpo` or `Capas` (fbf does) uses the path `motoreel_humano::…`.

### 2.11 The contract (`docs/human-figure.md`)

As R-0023 AC8, plus the three stages' formulas, the composition contract (2.7) and the poses'
precise meaning (2.6).

## 3. Code outline

```rust
// crates/motoreel-humano/src/lib.rs
//! The human figure (R-0023): a faceted body in rigid segments, fitted, posed, drawn by layers.
mod ajuste; mod angulos; mod capas; mod cuerpo; mod error; mod postura; mod sagital;
pub use ajuste::{Ajuste, Base, Medidas, TramosBrazo};
pub use angulos::{Angulos, Manos};
pub use capas::{contornos, figura_en, Capas, Carne, Grupo, Huesos, Ropa, APAGA, TINTA_SE_VA};
pub use cuerpo::{cuerpo, Cuerpo};
pub use error::{ErrorCuerpo, ErrorMedidas, ErrorPose};
pub use postura::{mover, piel, Lado, Postura};
pub use sagital::{Brazos, PoseSagital, Sagital};

// crates/motoreel-humano/src/ajuste.rs (stage 1, as fbf writes it)
impl Ajuste {
    pub fn al_mundo(&self, c: &Cuerpo, seg: &str, p: [f64; 3]) -> [f64; 3] {
        let h = c.hombro();
        let (escala, k_brazo) = self.base.factores(c);
        let mut y = escala * p[1];
        if es_brazo(seg) {
            let yh = escala * h[1];
            y = yh + k_brazo * (y - yh);
        }
        let q = [-escala * p[2], y, escala * (p[0] - h[0])];
        let q = self.tramos.map_or(q, |t| t.estira(c, &self.base, seg, q));
        self.medidas.map_or(q, |m| m.estira(c, self, seg, q))
    }
}
```

## 4. Non-goals

- Widths (shoulders, hips) fitted to a person.
- Any reel's drawing (meters, labels, sets, cameras), any palette, any model of the body's
  physics; fbf's lateral raise pose and its simple x-ray bones (they stay in fbf, on `Postura`).
- Generating the asset here (it is regenerated in rotorf-sico, R-0023 OQ-1).

## 5. Open questions

None.

## 6. Acceptance criteria

| R-0023 | Test (`crates/motoreel-humano/tests/r0023_human_figure.rs`) |
|---|---|
| AC1 | `ac1::the_asset_is_the_reviewed_bytes` (SHA-256 of the four files) |
| AC2 | `ac2::every_asset_file_has_a_licence_row` |
| AC3 | `ac3::every_part_rides_a_segment_inside_its_skin`, `ac3::every_part_is_wound_outward`, `ac3::each_hand_comes_open_and_closed`, `ac3::a_rig_without_a_shoulder_is_an_error` (helpers in `tests/common`; R-0021's are in another crate's tests and cannot be shared) |
| AC4 | `ac4::a_plane_separates_each_landmark_from_each_muscle`, `ac4::the_layers_stay_low_poly`, `ac4::muscles_are_glass_and_bones_inner` |
| AC5 | `ac5::the_fit_puts_the_joints_at_the_lengths` (each stage), `ac5::the_arm_in_two_puts_the_elbow_and_the_grip_at_their_lengths`, `ac5::bad_lengths_are_typed_errors_naming_the_field`, `ac5::the_assets_own_lengths_are_the_identity` (1e-15 relative) |
| AC6 | `ac6::a_sagittal_pose_puts_the_joints_on_its_points` (three depths: hip, knee, ankle, shoulder to 1e-9 m), `ac6::the_arm_reaches_its_grip` (0.02 m), `ac6::coincident_or_non_finite_points_are_rejected`, `ac6::turning_the_thigh_moves_knee_and_ankle_rigidly` (1e-12), `ac6::turning_the_shank_leaves_hip_and_knee`, `ac6::no_turn_is_the_fitted_rest`, `ac6::an_unknown_segment_is_an_error` |
| AC7 | `ac7::layers_give_the_parts_asked_for`, `ac7::batches_come_in_order` (on the composed sequence), `ac7::a_limb_group_lights_the_working_side` (with a local `Postura` whose `lado` is `Some`), `ac7::levels_are_clamped` |
| AC8 | `ac8::the_contract_names_every_segment_and_group` |
| AC9 | `ac9::two_renders_and_four_threads_are_byte_identical`, `ac9::the_golden_matches`, `ac9::the_fbf_reference_matches_bit_for_bit` (2.8) |
| AC10 | `cargo tree -p motoreel-humano` shows `motoreel` and `garust` only; `motoreel`'s own frames and the anatomy example unchanged |

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-01 | A crate of its own; the arm in two stages | The owner, on the architect's review of revision 1 |
| 2026-12-01 | The rig helpers move to `motoreel::rig`, the anatomy example switches to them | The architect (finding 9): this crate would have been the third copy |
| 2026-12-01 | `Cuerpo::parse` fallible, `cuerpo()` with one justified panic; `Sagital::new` and `Angulos::new` validate before computing; joints by name return `Option` | The architect (findings 5, 6): no caller-reachable panic or silent NaN |
| 2026-12-01 | A bit-for-bit reference exported from fbf | The architect (finding 4): the reason to port the code as it is, made a test |

## Changelog

- 2026-12-01: drafted; revision 2 after the architect's review (all 14 findings addressed).
