# SPEC-0023 — The human figure

- **Status:** Approved by the architect (revision 5, on the PR review); the AC4 rewording awaits the owner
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
  `project-specifics.md` and `.github/workflows/checks.yml` (the format check names
  `motoreel-humano`, and the workflow also `motoreel-typeset`, which it had drifted from); the
  workspace `Cargo.toml`; new `crates/motoreel/tests/rig.rs`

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
already cover a workspace member for build, test and clippy; the format check gains
`-p motoreel-humano` in `project-specifics.md` and in `.github/workflows/checks.yml`.

### 2.2 The shared rig helpers (`motoreel::rig`, English, no feature)

R-0021's rig contract is read in two places today (the anatomy example and fbf). The helpers
move to the core so this crate is not a third copy:

```rust
pub struct Joint { pub segment: String, pub parent: Option<String>, pub at: [f64; 3] }
pub fn joints(tsv: &str) -> Result<Vec<Joint>, RigError>;      // `segment parent x y z`, header line
pub fn segment(part: &str) -> &str;                              // `forearm_r.radius` → `forearm_r`
pub fn first_materials(obj: &str) -> BTreeMap<String, String>;   // each object's first `usemtl`
pub fn recolor(mesh: &Mesh, choose: impl Fn([f64; 3]) -> Material) -> Mesh;
pub enum RigError { Row { number: usize, line: String } }
```

`recolor`'s `[f64; 3]` is the face's centroid (documented). `crates/motoreel/tests/rig.rs` has a
correct use and a rejected one of each fallible function. The anatomy example switches to them;
the PR shows the md5 of each of its frames before and after the switch, equal.

### 2.3 Loading (`cuerpo.rs`)

```rust
pub struct Cuerpo { /* piel, musculo, hueso: Obj; nombres; juntas: BTreeMap<String, [f64; 3]> */ }
impl Cuerpo {
    pub fn parse(piel: &str, musculo: &str, hueso: &str, juntas: &str) -> Result<Cuerpo, ErrorCuerpo>;
    pub fn junta_en_reposo(&self, seg: &str) -> Option<[f64; 3]>;   // asset frame
}
pub fn cuerpo() -> &'static Cuerpo;   // the embedded files, parsed once
```

**One body.** Every function of the crate works on the embedded body, `cuerpo()`: none takes a
`&Cuerpo`, so a caller cannot fit one body and draw another. `Cuerpo::parse` is public for the
adversarial tests and for reading the rig (`junta_en_reposo`); that is its documented use.

```rust
pub enum ErrorCuerpo { Obj { archivo: &'static str, error: ObjError }, Rig(RigError), FaltaJunta { segmento: &'static str } }
```

`parse` requires the segments the module reads by name: `upper_arm_*`, `forearm_*`, `hand_*`,
`grip_*`, `thigh_*`, `shin_*`, `foot_*` (both sides), `neck`, `head` (revision 5: the arms' and
the right leg's segments added, read by stage 2 and by `Sagital`). `cuerpo()` calls `parse` on the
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

**Stage 2, the arm in two** (`TramosBrazo { brazo, antebrazo }`, optional; new). On each side,
with `y_H`, `y_E`, `y_G` the shoulder's, the elbow's and the grip's heights after stage 1:

```
k_superior = brazo / (y_H − y_E);   k_inferior = antebrazo / (y_E − y_G)
upper_arm:              y' = y_H + (y − y_H) · k_superior
Δ = (y_H + (y_E − y_H) · k_superior) − y_E           (where the elbow went)
forearm, hand, grip:    y' = (y_E + (y − y_E) · k_inferior) + Δ
```

Absent, none of these operations run, so a figure without it is fbf's to the bit. Its range
(0.5× to 2×) is against the lengths stage 1 gives (`y_H − y_E`, `y_E − y_G`).

**Stage 3, the segments** (`Medidas { muslo, espinilla, tronco, tobillo }`; fbf's
`humano_sagital::Ajuste`), from the heights `c = cadera.y`, `r = rodilla.y`, `h = hombro.y`,
`t = tobillo.y` **after stages 1–2 only** (stage 3 never reads its own output):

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
documented). Their fields are private, read by getters: a value that skipped `new` could divide
by zero. The factors are computed once, in `Ajuste::new` (same operations, so the same bits).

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
pub struct Ajuste { /* base, tramos, medidas and the factors computed from them: private, read by getters (a field changed after `new` would leave the factors stale) */ }
impl Ajuste { pub fn new(base: Base, tramos: Option<TramosBrazo>, medidas: Option<Medidas>) -> Ajuste; pub fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3]; pub fn junta(&self, seg: &str) -> Option<[f64; 3]>; }
pub fn piel(ropa: &Ropa, p: &dyn Postura, tinta: bool) -> Result<Vec<(String, Mesh, Track)>, MeshError>;
pub fn mover(malla: &Mesh, f: impl Fn([f64; 3]) -> [f64; 3]) -> Result<Mesh, MeshError>;
```

An implementation outside the crate (fbf's lateral raise) builds its `al_mundo` on
`Ajuste::al_mundo`: that is what makes its joints the fitted ones. A segment the pose does not
name keeps the identity motor (documented).

**`PoseSagital` and `Sagital`** (fbf's `humano_sagital`, its helpers untouched, including the
sign probe of the turns): `Sagital::new(&PoseSagital, Ajuste) -> Result<Sagital, ErrorPose>`
validates in two places so no NaN reaches a motor: **before any arithmetic**, every number of
the pose finite (the points, `torso`, `cabeza`, `pie`, and `Brazos`' fields), the hip, knee and
ankle 1 mm or more apart in turn, and `Brazos::Rectos { hacia }` and `Brazos::AgarreHacia`'s
`codo` not zero; **after the trunk's motor and before the arms**, each grip 1 mm or more from its
shoulder (the shoulder is computed).
Errors: `ErrorPose::{NoFinito { campo }, Coinciden { de, a }, SinDireccion, SinCodoBajo,
SinCodoHacia}`.
**`Brazos::AgarreCodoBajo { en, abre }`** (R-0023 AC6, amended 2026-12-15): the hand as
`Agarre` places it (the same 1 mm check from the shoulder, shared); the elbow at the grip's
forward coordinate `z`, where a circle about the shoulder's foot in the plane `z` = the grip's
(radius `r = √(lu² − Δz²)`, the upper arm shortened by the forward reach) meets one about the grip
(the forearm `lf`): `garust::twolink::two_link_joint(foot, grip, r, lf, (s, −1, 0))`, which puts it
on the side the hint names, the larger `s·x − y` (`s` the side). "Down" is that branch rule, not
an absolute position. `ErrorPose::SinCodoBajo`, checked before the call because
`two_link_joint` clamps: `Δz ≥ lu`; the grip within 1e-9 of the shoulder's foot in its plane
(`d < 1e-9`, where the elbow's place along the axis, `a = d/2 + (r² − lf²)/(2d)`, is
ill-conditioned; it decides only when `r ≈ lf`, e.g. `r = lf = 0.375` and `d = 1e-10`, and
otherwise `d < |r − lf|` also rejects it, as it does `abre = 0` with the grip straight ahead at
shoulder height); the circles apart, `d > r + lf` (e.g. a grip 1.5 m above the shoulder) or
`d < |r − lf|` (tangent, `d = r + lf`, is joined); and a grip along the hint, where two elbows
tie (`TwoLinkError::HintAlongAxis`). No clamping, unlike `Agarre`, because a silent fallback
would draw the elbow somewhere the caller did not ask for.
**`Brazos::AgarreHacia { en, abre, codo }`** (R-0023 AC6, amended again 2026-12-15): the hand as
`Agarre` places it (the same shared 1 mm check); the elbow by
`garust::twolink::two_link_joint(shoulder, grip, lu, lf, (0, codo.1, codo.0) / |codo|)`: on the
side of the shoulder-to-grip line that `codo` (a direction in the plane: forward, up) names,
normalized so a tiny direction is not lost to garust's absolute tolerance. With
`codo = (−0.5, −1)`, `Agarre`'s own hint, it draws `Agarre`'s elbow wherever `Agarre` does not
clamp. `ErrorPose::SinCodoHacia`, checked before the call because `two_link_joint` clamps: the grip
farther than `lu + lf` or nearer than `|lu − lf|` (both edges joined: the arm straight, or folded
flat); and `codo` naming no side, along the line (`TwoLinkError::HintAlongAxis`). `codo` zero is
`SinDireccion` and not finite `NoFinito { campo: "codo" }`, both before any arithmetic. No
clamping, as `AgarreCodoBajo`.
`articulacion(seg) -> Option<[f64; 3]>`, `agarre(Lado) -> [f64; 3]`, `con_pelvis_encima()`, and
`posado(seg, p) -> [f64; 3]` (where a fitted point of `seg` is in the pose; revision 5, the tests
and the docs' shoulder formula use it). `P2 = (f64, f64)` is the plane's (forward, up) point type,
public with the pose's fields.
The joints `Sagital` uses come from `Ajuste::junta`; the four lengths its motors use are those of
the `Ajuste`'s `Medidas`, or, when it has none, `Medidas::de(&Base)` (the lengths stages 1–2
give). For fbf's inputs both are the same bits (the reference of 2.8 checks it).

**What AC6 (a) means exactly.** The drawn hip, knee and ankle are the given points to 1e-9 m. The
trunk turns by `torso − atan2(dz, tronco)`, with `dz` the fitted rest offset of the shoulder's
joint ahead of the hip's, so the hip→shoulder line is exactly at `torso`: the drawn shoulder is
`cadera + L·(sen torso, cos torso)` in (forward, up), with `L = hypot(tronco, dz)`, to 1e-9 m.
The grip is within 0.02 m of the given grip point (it is 8 mm and 11.5 mm off the wrist's axis).
The same expressions are in the tests and in `docs/human-figure.md`.

**`Angulos`** (new): `Angulos::new(ajuste: Ajuste, giros: &[(&str, Motor3)], lugar: Motor3,
manos: Manos, lado: Option<Lado>) -> Result<Angulos, ErrorPose>`. Each `Motor3` is a rotor about
the origin (its angle in radians, garust's convention), applied at the segment's **fitted**
joint as `T(j)·R·T(−j)`, relative to its parent, composed root to leaf by the `parent` column of
`joints.tsv` (one source, not a chain written by hand), then placed by `lugar`. The rotor's axes
are the world's at the fitted rest pose. Rejected, each as an `ErrorPose`: an unknown segment
(`Segmento`), a segment named twice (`Repetido`), a grip (`SinPartes`: it has no parts to
turn), and a motor that moves the origin (`NoEsRotor`: the origin, transformed by the motor, must lie
within 1e-12 m of itself, and finite). `Manos::{Abiertas, Cerradas}` sets `puno`. It shares
no helper with `Sagital`.

**The chain (revision 5).** Stage 3 stretches each segment about its own joint, so with
`Medidas` the segments do not meet at rest (the thigh's lower end is not the shank's joint;
`Sagital` hides it by placing every joint on the model's point). `Angulos` therefore carries each
segment's joint to where its parent's stretch puts it: `G(seg) = G(parent) · T(e) · R · T(−j)`,
`j = Ajuste::al_mundo(seg, rest joint)`, `e = Ajuste::al_mundo(parent, rest joint)` (`e = j` at the
root). Stages 1 and 2 are continuous at every joint, so without stage 3 `e = j` and the chain is
the fitted rest. With stage 3 the posed figure is one chain whose hip–knee, knee–ankle and
hip–shoulder (vertical) distances are the given lengths, hanging from the shoulders (kept at the base's
height); `lugar` places it. `Angulos::articulacion` is the chained joint. No fbf byte is at stake:
`Angulos` is new.

### 2.7 Layers (`capas.rs`)

fbf's `humano_capas`, the materials from the caller (the palette is the account's):

```rust
/// The skin's materials, by the asset's names: `skin_blue` → `piel`, `skin_shorts` → `short`,
/// `skin_shoe` → `tenis`, `skin_ink` → `tinta`; and the x-ray's bone.
pub struct Ropa { pub piel: Material, pub short: Material, pub tenis: Material, pub tinta: Material, pub hueso_rayos: Material }
/// The muscles' looks: at rest, its shadow tone, the load colour, the bone seen with the muscles,
/// and the neutral of the groups without data.
pub struct Carne { pub musculo: Material, pub sombra: Material, pub carga: Material, pub hueso: Material, pub neutro: Material }
pub enum Grupo { Deltoides, Pectoral, Dorsal, Trapecio, Biceps, Triceps, Antebrazo, Abdomen, Gluteo, Cuadriceps, Isquiotibiales, Pantorrilla }
pub enum Huesos { Ninguno, Vistos, Rayos }
/// The groups not lit while others are: toward the shadow (by `APAGA` × the brightest level, or
/// by a level figures side by side share), or carrying no data: `Carne::neutro` at an opacity
/// (times the muscles'), so they never read as a level of the scale and the lit ones show through.
pub enum Fondo { Apaga, Sombra(f64), SinDato(f64) }
pub struct Capas { pub piel: Option<f64>, pub musculo: f64, pub enciende: [Option<(Grupo, f64)>; 3], pub hueso: Huesos, pub fondo: Fondo }
impl Capas { pub const PIEL: Capas; pub const MUSCULO: Capas; pub const RAYOS: Capas; pub fn con(self, g: Grupo, k: f64) -> Capas; }
pub const APAGA: f64 = 0.25;
pub const TINTA_SE_VA: f64 = 0.14;
pub fn contornos(ropa: &Ropa, p: &dyn Postura, piel: Option<f64>) -> Result<Vec<Object>, MeshError>;
pub fn figura_en(ropa: &Ropa, carne: &Carne, p: &dyn Postura, c: Capas, con: Vec<Object>) -> Result<Vec<Object>, MeshError>;
```

**The composition contract** (rustdoc and `docs/human-figure.md`): a scene adds
`contornos(…)`, then **one empty edges object** (which ends their depth group), then its own set
and `figura_en(…)`. `figura_en`'s output: the inside (bones per `Huesos`, then muscles), the
skin (peeled at `u` once its hulls are gone), `con`; then, each after an empty edges object, the
pelvis' skin (when `pelvis_encima`), the neck, the head. A test checks the order on a sequence
composed this way.

### 2.8 Byte identity with fbf

`tests/golden/r0023_fbf_reference.txt` is exported from rotorf-sico by a test there, at the
commit of its merge of 2026-12-01, **before** this crate's red test is written (the loop's
order: the exporter lands in rotorf-sico first). It holds:

- **the inputs as bits**: `Base`'s two numbers as fbf computes them (`monito::alto_hombro()`,
  `lateral::brazo()`) and `Medidas`' four (Winter's for 1.75 m), each `f64::to_bits` in hex; this
  crate's test reads them from the file, never rewrites them in decimal;
- **neutral looks**: `Ropa` and `Carne` built in both repos from the same literal RGB triples
  (none of fbf's palette), so the hash depends on geometry and order, not on a brand;
- **the outputs**: the `to_bits` of each `Sagital` motor's `to_matrix()` (the 4 × 4 it poses
  with, which is what a render reads) for a squat and a leg press at
  k ∈ {0, 0.5, 1}, and an FNV-1a 64-bit hash (written out in `tests/common`, no dependency) of
  each object's vertices' bits and materials, in order, for `contornos` and `figura_en` with
  `Capas::PIEL`, `MUSCULO` and `RAYOS`.

This crate's test computes the same and compares bit for bit **on the reference's platform**
(macOS on Apple silicon, where the fbf reels render). `atan2`, `asin` and a rotor's sines and
cosines are not correctly rounded, and glibc's differ in the last bit (the CI, after the merge of
R-0023): elsewhere the motors are compared to 1e-12 and the hashes skipped.

### 2.9 Panics

Reachable by a caller: none. `mover`, `piel`, `contornos` and `figura_en` return the
`MeshError` a pose's `al_mundo` can cause (a `Postura` from outside the crate may not be affine
or finite); the fbf binaries `expect` it, which changes no byte. Unreachable, each with its
message: `cuerpo()` on the embedded bytes (2.3); a joint read by name (`Cuerpo::parse` requires
it) or along the embedded rig's `parent` column (`Angulos`); binding the embedded asset's names in `piel`
(`Ropa` covers every name it uses, tested; no other body can reach `piel`, 2.3);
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
pub use capas::{contornos, figura_en, Capas, Carne, Fondo, Grupo, Huesos, Ropa, APAGA, TINTA_SE_VA};
pub use cuerpo::{cuerpo, Cuerpo};
pub use error::{ErrorCuerpo, ErrorMedidas, ErrorPose};
pub use postura::{mover, piel, Lado, Postura};
pub use sagital::{Brazos, PoseSagital, Sagital};

// crates/motoreel-humano/src/ajuste.rs (stage 1, as fbf writes it)
impl Ajuste {
    pub fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3] {
        let (h, escala, k_brazo) = (self.hombro, self.escala, self.k_brazo);   // computed in `Ajuste::new`
        let mut y = escala * p[1];
        if es_brazo(seg) {
            let yh = escala * h[1];
            y = yh + k_brazo * (y - yh);
        }
        let q = [-escala * p[2], y, escala * (p[0] - h[0])];
        let q = self.tramos.map_or(q, |t| t.estira(&self.factores_tramos, seg, q));
        self.medidas.map_or(q, |m| m.estira(&self.factores_medidas, seg, q))   // heights of stages 1–2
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
| AC1 | `ac1::the_asset_is_the_reviewed_bytes` (SHA-256 of the four files, by a FIPS 180-4 helper of about 60 lines in `tests/common` with its own test vectors; no dependency: `sha2` was rejected to keep the graph at `motoreel` and `garust`) |
| AC2 | `ac2::every_asset_file_has_a_licence_row` |
| AC3 | `ac3::every_part_rides_a_segment_inside_its_skin`, `ac3::every_part_is_wound_outward`, `ac3::each_hand_comes_open_and_closed`, `ac3::a_rig_without_a_shoulder_is_an_error` (helpers in `tests/common`; R-0021's are in another crate's tests and cannot be shared) |
| AC4 | `ac4::a_plane_separates_each_landmark_from_each_muscle` (the body's), `ac4::the_head_is_ordered_by_batch`, `ac4::the_layers_stay_low_poly`, `ac4::muscles_are_glass_and_bones_inner` |
| AC5 | `ac5::the_fit_puts_the_joints_at_the_lengths` (each stage; stage 3 on the rest chain of `Angulos`), `ac5::the_arm_in_two_puts_the_elbow_and_the_grip_at_their_lengths`, `ac5::bad_lengths_are_typed_errors_naming_the_field`, `ac5::the_assets_own_lengths_are_the_identity` (1e-15 relative) |
| AC6 | `ac6::a_sagittal_pose_puts_the_joints_on_its_points` (three depths: hip, knee, ankle and the shoulder of 2.6, to 1e-9 m), `ac6::the_arm_reaches_its_grip` (0.02 m), `ac6::bad_poses_are_rejected` (non-finite, coincident, `Rectos` of zero, a grip on its shoulder), `ac6::the_elbow_under_the_bar_sits_under_it` (a press's grips, both sides: the elbow's z to 1e-9 m, out to its side, below the grip on the branch's side, the upper arm and the forearm to the given grip at their lengths to 1e-9 m, the drawn grip to 0.02 m), `ac6::the_elbow_under_the_bar_rejects_what_it_cannot_reach` (too far ahead, out of both links' reach, the circles nested, the asset's own split, on its shoulder, not finite), `sagital::tests::codo_bajo_at_its_edges` (Δz = lu, tangent, the 1e-9 guard at `r = lf`, the tie), `ac6::the_elbow_toward_a_direction_sits_on_its_side` (a row's grips, both sides, up and back and down and forward: on the named side, both links to 1e-9 m), `ac6::the_elbow_toward_agarres_hint_is_agarres` (to 1e-12 where `Agarre` does not clamp), `ac6::the_elbow_toward_a_direction_rejects_what_it_cannot_join` (too far, too near, along the line: `SinCodoHacia`; zero: `SinDireccion`; `codo`, `en` and `abre` not finite, each naming its field; on its shoulder), `sagital::tests::codo_hacia_at_its_edges` (straight and folded flat joined, a hair past refused, a 1e-13 and an `f64::MAX` direction still name their side), `ac6::turning_the_thigh_moves_knee_and_ankle_rigidly` (1e-12), `ac6::turning_the_shank_leaves_hip_and_knee`, `ac6::a_fitted_person_turned_stays_one_chain` (stage 3, turned), `ac6::no_turn_is_the_fitted_rest` (stages 1–2), `ac6::bad_turns_are_rejected` (unknown, repeated, a grip, a translation) |
| AC7 | `ac7::layers_give_the_parts_asked_for`, `ac7::batches_come_in_order` (on the composed sequence), `ac7::a_limb_group_lights_the_working_side` (with a local `Postura` whose `lado` is `Some`), `ac7::without_a_working_side_a_limb_group_lights_both`, `ac7::a_shared_background_and_levels_of_their_own`, `ac7::levels_are_clamped`, `ac7::groups_without_data_are_neutral_and_translucent` (the lit ones keep their shadow-to-load tone; the opacity clamped) |
| AC8 | `ac8::the_contract_names_every_segment_and_group` |
| AC9 | `ac9::two_renders_and_four_threads_are_byte_identical`, `ac9::the_golden_matches`, `ac9::the_fbf_reference_matches_bit_for_bit` (2.8) |
| AC10 | `cargo tree -p motoreel-humano -e normal` shows `motoreel` and `garust` only; `motoreel`'s own frames and the anatomy example's (md5 before and after) unchanged; `crates/motoreel/tests/rig.rs`: `joints_reads_the_rig`, `a_bad_row_is_an_error_with_its_number`, `segment_of_a_part`, `first_materials_by_object`, `recolor_by_centroid` |

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-01 | A crate of its own; the arm in two stages | The owner, on the architect's review of revision 1 |
| 2026-12-01 | The rig helpers move to `motoreel::rig`, the anatomy example switches to them | The architect (finding 9): this crate would have been the third copy |
| 2026-12-01 | `Cuerpo::parse` fallible, `cuerpo()` with one justified panic; `Sagital::new` and `Angulos::new` validate before computing; joints by name return `Option` | The architect (findings 5, 6): no caller-reachable panic or silent NaN |
| 2026-12-01 | A bit-for-bit reference exported from fbf | The architect (finding 4): the reason to port the code as it is, made a test |
| 2026-12-01 | One embedded body: no function takes a `&Cuerpo` | The architect (revision 2, finding 3, option a): a caller cannot fit one body and draw another, and the binding stays unreachable |
| 2026-12-01 | SHA-256 and FNV-1a written in `tests/common`, no dependency | `sha2` rejected: the crate's graph stays `motoreel` and `garust` (AC10) |
| 2026-12-01 | **Revision 5.** `Angulos` chains each joint to its parent's stretch (§2.6); `TramosBrazo::de(&Base)` (the identity, as `Medidas::de`) and getters on `Ajuste` (`base`, `tramos`, `medidas`); `NoEsRotor` also for a non-finite motor | Found in the red/green loop: with stage 3, joint angles about each segment's own joint left the legs apart at rest, the case an app fitting a person needs. To review by the architect on the PR |
| 2026-12-01 | Revision 5, after the PR review: the required segments complete; `posado` and `P2` listed; the head's landmarks ordered by batch (R-0023 AC4 worded so); the reference compares matrices | The architect (findings 2, 3, 6) and `qa` (the skull and jaw touch the neck's muscle) |
| 2026-12-01 | `piel`, `contornos`, `figura_en` return `Result<_, MeshError>`; `Ajuste`'s fields private; `Sagital` without `Medidas` uses `Medidas::de(&Base)`; `ErrorCuerpo::Rig(RigError)` | The architect (revision 3): no panic a foreign `Postura` can reach, no stale cache, a defined default, the row number kept. Approved on these changes |
| 2026-12-02 | **`Fondo` replaces `fondo: Option<f64>`**: `Apaga` (was `None`), `Sombra(f)` (was `Some(f)`), `SinDato(a)` new; `Carne::neutro` | R-0023 AC7 amended (the owner). One enum, not a second field that would override the first; the old two keep their arithmetic, so the reference and the golden are unchanged |
| 2026-12-15 | **`Brazos::AgarreCodoBajo`** and `ErrorPose::SinCodoBajo` (R-0023 AC6 amended); the new variants break exhaustive matches on `Brazos` and `ErrorPose` (rotorf-sico #227 was the companion), and `Brazos` stays without `#[non_exhaustive]` | The owner, for fbf's overhead press: its model's elbow is under the bar. An error instead of `Agarre`'s clamp: with the asset's own split (its forearm to the grip longer than its upper arm) a grip at shoulder height has no elbow under it, and a caller must fit the arm (stage 3) to the model's |
| 2026-12-15 | **`Brazos::AgarreHacia`** and `ErrorPose::SinCodoHacia` (R-0023 AC6 amended again); it and the new `ErrorPose::SinCodoHacia` break exhaustive matches on `Brazos` and `ErrorPose` (rotorf-sico #228 is the companion); still no `#[non_exhaustive]` | The owner, for fbf's barbell row: its model's elbow closes up and back, over the back, and the drawn one must match it. A direction rather than a fixed rule (`Agarre`'s down and back, `AgarreCodoBajo`'s lower branch): the caller's model knows where its elbow goes. A zero `codo` is `SinDireccion`, as `Rectos`; `SinCodoHacia` is reach and a direction along the line only; `codo` is normalized before garust's absolute tolerance. **Expressing `AgarreCodoBajo` through it is not feasible:** `AgarreCodoBajo` constrains the elbow to the grip's forward coordinate, which a hint cannot, and the hint that would pick its elbow depends on that elbow (circular). **The opposite is a follow-up**, in a PR of its own: `Agarre` as its clamp plus `codo_hacia` with `(−0.5, −1)`, with ac9's reference matched to 1e-12, or regenerated (the summation order and the normalization differ), and the golden checked |

## Changelog

- 2026-12-01: drafted; revision 2 after the architect's review (all 14 findings addressed);
  revision 3 (the shoulder's formula, `mover` fallible, one body, the fbf reference's inputs and
  looks, stage 2 written out, validation, `Angulos`' rejections, the test helpers, `rig`'s tests,
  private fields, the CI workflow); revision 4 (fallible drawing, private `Ajuste`, `Sagital`'s
  default lengths, `ErrorCuerpo::Rig`). Architect: APPROVE. Revision 5 (the chain of `Angulos`,
  `TramosBrazo::de`, `Ajuste`'s getters).
- 2026-12-02: `Fondo` (`Apaga`, `Sombra`, `SinDato`) and `Carne::neutro` (R-0023 AC7 amended).
- 2026-12-15: `Brazos::AgarreCodoBajo` and `ErrorPose::SinCodoBajo` (R-0023 AC6 amended);
  after the architect's and qa's review, the elbow by `two_link_joint`, its rejections named.
- 2026-12-15: `Brazos::AgarreHacia` and `ErrorPose::SinCodoHacia` (R-0023 AC6 amended again).
