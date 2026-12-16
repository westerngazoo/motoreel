# R-0023 — The human figure («la figura humana»)

- **Status:** Accepted
- **Milestone:** MC (the creator pipeline)
- **Owner:** Gustavo Delgadillo (westerngazoo)
- **Created:** 2026-12-01
- **Depends on:** R-0020 (meshes from OBJ, layer tags), R-0021 (layers, the peel, the rig
  contract, the enclosure rule), R-0018 (meshes, the object order)
- **Realized by:** <spec ids — filled when specs exist>
- **QA:** `qa` agent run scoped to this requirement

## 1. Statement

motoreel must ship a **human figure** that any scene, reel or app can use: a faceted body of
real proportions in rigid segments, with two layers under its skin (its muscle groups and its
skeleton), **fitted to a person's own segment lengths** and **posed from joint positions or
joint angles**, drawn by layers, with up to three muscle groups lit, each to its own level.

Concretely:

1. **The asset:** `crates/motoreel-humano/assets/` (`skin.obj`, `muscle.obj`, `bone.obj`,
   `joints.tsv`), in the rig contract of R-0021. Only the generated files and their provenance come in: the Blender
   scripts that make them stay where they are (OQ-1).
2. **The library:** a crate of its own in the workspace, `motoreel-humano`, on top of
   `motoreel`, that loads the asset once, fits it to given lengths, poses it, and returns the
   objects of a frame for given layers. Its API is in Spanish, as the fbf code it comes from
   (OQ-2).
3. **The contract:** a document (`docs/human-figure.md`) that names the segments, the joints,
   the muscle groups a scene can light, the bones that show with the muscles on, what a lit
   level may mean and what it may not, and the limits (rigid segments, no muscle forces).

## 2. Rationale

The figure was built for one account's reels (fbf, rotorf-sico, 2026-11-30 and 2026-12-01):
the body, its layers, the fit to a model's lengths and two poses. It is reviewed (physics and
design, several rounds) and approved by the owner. Kept there, every other user copies it:
the owner wants an app that poses a person from their own measurements to reuse it, and the
other accounts' reels will. A library in the engine has one source, its own tests, and a
written contract; the reels consume it (as they already consume `assets/anatomy/`).

## 3. Acceptance criteria

- **AC1. The asset, the reviewed bytes.** The four files are byte-identical to those the fbf
  reels were reviewed with (rotorf-sico, `fbf/motor/assets/humano/` at its merge of
  2026-12-01), so the move changes no packaged reel. A test pins their SHA-256.
- **AC2. Its origin, recorded.** The crate's `assets/LICENSES.md` has a row per file: the MakeHuman base
  mesh and targets (CC0, with the source URL, the author and the date fetched), what was added
  to them, and where they are regenerated (rotorf-sico's `fbf/tools/blender/humano.py` and
  `humano_dentro.py` at a named commit, run with Blender 5.3.0 and the MPFB add-on 2.0.18, GPL,
  run only). No GPL code is in this repository.
- **AC3. The rig contract.** Every object is `segment.part`; every segment has a row in
  `joints.tsv` (and the grips `grip_l`, `grip_r`); every muscle and bone part lies at least
  4 mm inside one skin part of its segment; every part is wound outward; each hand comes open
  and closed. Tests check all of it on the committed files.
- **AC4. The layers.** Muscles bind as skin (glass under the x-ray); each bone is tagged
  `inner_landmark` (no muscle covers it, and none touches it but the head's against the neck's
  muscle: it shows with the muscles on) or
  `inner_bone` (x-ray only). A face plane separates every landmark of the body from every
  neighbouring muscle (a test); the head's landmarks (skull, jaw), which touch the neck's muscle,
  are ordered by batch, the head after the neck (a test). Each layer stays at or under 4 000
  triangles.
- **AC5. The fit.** Given lengths (thigh, shank, trunk from hip to shoulder, upper arm, forearm
  to the grip, ankle height; metres) fit each segment along its length so that the drawn joints
  are at those lengths. The upper arm and the forearm are an optional stage of their own: a
  figure fitted without it is drawn exactly as the fbf reels draw it. Rejected input (a length not finite, zero or negative, or
  outside 0.5× to 2× the asset's own) is a typed error naming the field. With the asset's own
  lengths the fit is the identity.
- **AC6. The poses.** The figure is posed (a) **in the sagittal plane** from the hip, the knee,
  the ankle, the trunk's lean, the head's lean, the foot's pitch and where the hands go (a
  grip point or a direction), and (b) **by joint angles** per segment about its joint. For
  (a), the drawn hip, knee, ankle and shoulder are the given points to 1e-9 m (a test at three
  depths of a squat). The arms reach a grip point by two links, the elbow down and back, or
  (`AgarreCodoBajo`) with **the elbow under the grip seen from the side**: at the grip's forward
  coordinate (to 1e-9 m), out to its side and, of the two elbows that join the links, the one
  on the larger `s·x − y` side (`s` the side: "down" is this branch rule, not an absolute
  position), the upper arm and the forearm at their fitted lengths; a grip no such elbow can join
  is a typed error. Or (`AgarreHacia`) with **the elbow on the side of the shoulder-to-grip line
  that a given direction names** (a row's elbow up and back), the upper arm and the forearm at
  their fitted lengths to 1e-9 m; a grip the two cannot join, or a direction that names no side,
  is a typed error.
- **AC7. Drawn by layers.** For a pose and `Capas` (skin whole, opening at `u` or gone; muscle
  opacity; up to three lit groups, each with a level in [0, 1]; bones none, landmarks or x-ray;
  the groups not lit: toward the shadow by a level shared by several figures, or, when a scale
  colours the lit groups and the others carry no data, in a neutral of their own at an opacity
  so they never read as a level of the scale and the lit groups show through them), the module
  returns the frame's objects: the
  ink hulls as a batch of their own before the body; the body; then, as batches of their own,
  the pelvis (when the pose asks), the neck and the head. A lit limb group lights the working
  side when the pose has one, both otherwise. Out-of-range levels are clamped, never an error.
- **AC8. The contract written.** `docs/human-figure.md` lists the segments, the joints, the
  groups a scene can light and the region each name covers (e.g. `quads` is the front of the
  thigh up to the groin), the landmark bones, what a lit level may mean (a fade, or the moment
  at the joint the group extends on one scale) and what it may not (activation, a muscle's
  force), and the limits (rigid segments; muscle–muscle pairs without an order rule, so a new
  pose or camera needs its own blink check; hold the camera while the skin starts to open).
- **AC9. Determinism.** Two renders of a posed, layered figure, and a render on four threads,
  are byte-identical. A golden frame of the figure standing, by layers, matches.
- **AC10. The kernel stays thin.** `motoreel` gains nothing but a small rig module shared with
  its anatomy example; `motoreel-humano` depends on `motoreel` and `garust` only. Nothing
  account-specific moves in:
  no palette, no brand materials, no reel's model; a scene binds its own materials by the
  asset's names.

## 4. Constraints & non-goals

- **Not anatomy to the millimetre, not soft tissue.** Convex faceted volumes on rigid segments;
  nothing bulges, stretches or slides when a joint turns.
- **No muscle forces, no activation.** The module draws what a scene asks; it computes nothing
  about muscles.
- **No skinning, no inverse kinematics beyond the two-link arm.** A pose is given.
- **Not the fbf reels' drawing.** Meters, labels, the set and the camera stay in the reels.
- **The asset is regenerated in Blender, outside this repository, never at build time.** The
  build reads committed files.
- **The API is in Spanish** (`Capas`, `Medidas`, `Huesos`, `Grupo`, `figura_en`…), unlike the
  rest of motoreel's: the owner's choice (OQ-2). Its documentation is in English.

## 5. Open questions

- ~~OQ-1. The generator's licence.~~ Settled 2026-12-01: the scripts stay out of the
  repository; only their output and its provenance come in.
- ~~OQ-2. The API's language.~~ Settled 2026-12-01: Spanish, as the fbf code.
- ~~OQ-3. Where the fbf reels read it from.~~ Settled 2026-12-01: the fbf motor depends on
  `motoreel-humano` by path (as it depends on `motoreel`), and the fbf code is replaced by the
  library in a follow-up PR in rotorf-sico, with every packaged reel's video stream unchanged.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-01 | Move the human figure from rotorf-sico to motoreel, in three steps: the asset, the fit and the poses as a library, the written contract | The owner: «ok dale con el plan» (the plan proposed after «¿Prensa o sentadilla?») |
| 2026-12-01 | **The Blender scripts stay out of the repository** (OQ-1) | The owner. They import the MPFB add-on (GPL); this repository is public and MIT OR Apache-2.0. Only the CC0-derived output and its provenance come in |
| 2026-12-01 | **The module's API is in Spanish** (OQ-2) | The owner, against the recommendation (English, as the rest of motoreel). It keeps the names of the reviewed fbf code |
| 2026-12-01 | **Accepted**, with OQ-3 as proposed | The owner: «Aceptado» |
| 2026-12-01 | **The upper arm and the forearm fitted apart**, as an optional third stage of the fit (AC5 amended to say so) | The owner, on the architect's review of SPEC-0023: the fbf code fits the arm as one; the stage keeps the reels' bytes and lets an app fit each person |
| 2026-12-01 | **A crate of its own, `motoreel-humano`**, instead of a feature-gated module in `motoreel` (§1, AC1, AC2, AC10 amended) | The owner, on the architect's suggestion: the meshes live in the package, no feature flag, the kernel untouched, dependencies pointing to the core |
| 2026-12-01 | **AC4: the head's landmarks ordered by batch**, not by a separating plane (AC4 reworded) | `qa` at sign-off: the asset's skull and jaw touch the neck's muscle (its bytes are pinned by AC1). The neck and the head are already batches after the body (AC7). **Pending the owner's approval on the PR** |
| 2026-12-02 | **AC7: the groups without data, neutral and translucent** (AC7 amended) | The owner («sí, hazlo»), on `designer`'s review of the fbf app teaser: toward the shadow, the groups without data read as the scale's 0, and the press's arm and trunk hid its quadriceps. The prototype at 50 % shown to the owner |
| 2026-12-15 | **AC6: the elbow under the bar** (`Brazos::AgarreCodoBajo`; it and `ErrorPose::SinCodoBajo` break exhaustive matches on `Brazos` and `ErrorPose` (rotorf-sico #227 was the companion); `ErrorPose::SinCodoBajo`) | The owner, through the rotorf-sico coordinator: fbf's overhead press models the elbow under the bar (fisico's review), and the drawn figure must match it; `Agarre`'s elbow down and back cannot |
| 2026-12-15 | **AC6: the elbow toward a direction** (`Brazos::AgarreHacia`; it and `ErrorPose::SinCodoHacia` break exhaustive matches on `Brazos` and `ErrorPose`, as `AgarreCodoBajo` and `SinCodoBajo` did (rotorf-sico #228 is the companion); `ErrorPose::SinCodoHacia`) | The owner, through the rotorf-sico coordinator: fbf's barbell row closes with the elbow up and back, over the back; `Agarre`'s fixed hint (down and back) draws it under the chest and `AgarreCodoBajo`'s branch picks the lower elbow |

## Changelog

- 2026-12-01: drafted; accepted; amended (the arm in two stages, a crate of its own).
- 2026-12-01: AC4 states how the head's landmarks are ordered (by batch), found by `qa` at
  sign-off: the asset's skull and jaw touch the neck's muscle. For the owner's approval on the PR.
- 2026-12-02: AC7 amended: the groups not lit can carry no data, in a neutral at an opacity.
- 2026-12-15: AC6 amended: the arms may reach the grip with the elbow under it, seen from the side.
- 2026-12-15: AC6 amended again: the arms may reach the grip with the elbow toward a given direction.
