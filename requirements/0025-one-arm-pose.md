# R-0025 — The one-arm sagittal pose («un brazo»)

- **Status:** Met (QA signed off 2026-12-03; the PR awaits the owner)
- **Milestone:** MC (the creator pipeline)
- **Owner:** Gustavo Delgadillo (westerngazoo)
- **Created:** 2026-12-03
- **Depends on:** R-0023 (the human figure: `Sagital`, the fit, `Postura::lado`)
- **Realized by:** SPEC-0025
- **QA:** `qa` agent run scoped to this requirement

## 1. Statement

`motoreel-humano` must draw a sagittal pose in which **one arm works and the other does not**:
the working arm at a given **upper-arm angle** and **elbow flexion**, in its own shoulder's
sagittal plane, the other arm as the pose's `brazos` leave it (hanging, for the exercises that
ask for this), and the pose **naming its working side**, so that a lit muscle group lights on
that side only.

Today `Sagital` cannot: `Brazos::Agarre` and `Brazos::Rectos` move both arms alike, and
`Sagital::lado()` is `None`. A scene that needs a curl or a pushdown writes its own rig code
(`human-figure.md` §4 allows it), and every scene would write the same code.

## 2. Rationale

**Consumers.** fitAI's Estudio (R-0069, SPEC-0069 slice 69-k: the curl and the pushdown) and
rotorf-sico's ＠fisicobuenfisico reels (the same exercises). The owner chose a motoreel
requirement over rig code in fitAI (fitAI SPEC-0069 S-OQ-2, 2026-12-02: «the proposal»).

**What fitAI serves** for an arm exercise (fitai-core `exercise/arm.rs`, SPEC-0066 §2.5): one
arm rooted at a fixed shoulder, standing; per frame the angles `upper_arm` (degrees from
hanging, forward positive) and `elbow_flexion` (degrees, the forearm turning the same way), and
the points `shoulder`, `elbow`, `wrist`, `hand`, all on two straight lines: the elbow at
`upper_arm` length along the upper arm's direction `(sin a, −cos a)`, the wrist at `forearm`
length along `(sin(a + φ), −cos(a + φ))`, the grip further along that same line.

**A conflict found while drafting (OQ-2).** fitAI's 69-k test wants the drawn elbow *and wrist*
on the served points within 1e-6 m. The elbow can be exact. The wrist cannot, with today's fit:
stage 2 (`TramosBrazo`) sets the elbow-to-**grip** length, and the wrist falls where the asset's
proportions put it, 70.5 % of the way (rest joints: elbow→wrist 0.2699 m of elbow→grip
0.3828 m). fitAI's wrist is at `forearm / (forearm + wrist_to_grip)`, about 72.8 % from
Winter's table (forearm 0.146 H; grip at the hand's centre of mass, ≈0.506 × 0.108 H). For a
1.75 m body that is ≈8 mm, the same for every frame.

## 3. Acceptance criteria

Angles are radians, as everywhere in motoreel (fitAI's degrees are converted by the caller).
"Forward" and "up" are the sagittal plane's, as in `PoseSagital`.

- **AC1. Nothing existing moves.** `PoseSagital`, `Brazos`, `Sagital::new` and their behaviour
  are unchanged: rotorf-sico's code and its bit-for-bit reference keep compiling, and every
  existing R-0023 golden is byte-identical.
- **AC2. The working arm by its two angles.** Given the side, the upper arm's angle `a` from
  hanging and the elbow's flexion `φ`: the shoulder is where the trunk carries it (as today);
  the drawn elbow is `shoulder + brazo · (sin a, −cos a)` to 1e-9 m, `brazo` the fit's upper
  arm; the forearm's axis points along `(sin(a + φ), −cos(a + φ))` to 1e-9 rad; the shoulder's,
  elbow's and wrist's joints share one x to 1e-9 m (the arm's sagittal plane; the grip keeps the
  asset's small offset from the forearm's axis).
- **AC3. On fitAI's points.** With `TramosBrazo::brazo` set to the served `upper_arm` length and
  the trunk placed so the drawn shoulder is the served shoulder, the drawn elbow is the served
  elbow to 1e-6 m over a whole served sweep (a curl and a pushdown, synthetic frames built with
  fitAI's formulas, not fitAI's code).
- **AC4. The wrist** (OQ-2 (b)). The drawn wrist lies on the served elbow→wrist ray (its
  direction to 1e-9 rad), and its distance from the served wrist is
  `|fitted elbow→wrist − served forearm|` to 1e-9 m, the same in every frame of the sweep. The
  crate exposes the fitted elbow→wrist length, so a caller can state the offset.
- **AC5. The other arm.** It is posed exactly as `Sagital::new` poses it from the pose's
  `brazos` (`Rectos { hacia: (0.0, -1.0) }` hangs it), unchanged by the working arm.
- **AC6. The working side lights alone.** `lado()` is the working side: with a group lit
  (e.g. `Biceps`), its part on the working side takes the level and the other side's does not.
- **AC7. The hands.** The working hand is drawn closed (it holds the load); the other open
  (OQ-4 (a)).
- **AC8. Refusals.** A non-finite angle is `ErrorPose::NoFinito` naming it, and so is a forearm
  angle (`brazo + flexion`) that overflows, naming `flexion`. Any other angle draws: anatomical
  range is the caller's (fitAI's sweeps are within it).
- **AC9. Deterministic.** The same inputs give the same bytes: two renders and four threads of a
  curl frame are byte-identical (as R-0023's).
- **AC10. The contract.** `docs/human-figure.md` §4 states the one-arm pose: its inputs, the
  conventions of AC2, what is exact (AC2–AC4) and what is not.

## 4. Constraints & non-goals

- **The shoulder does not move**: no shrug, protraction or rotation of the shoulder girdle. The
  served model roots the arm at a fixed shoulder; so does this pose.
- **Not out of the plane**: no lateral raise, no rotation about the upper arm's axis. A scene
  that needs one uses `Angulos`.
- **Not both arms working differently** (an alternating curl); one working side only.
- **No collision**: an angle that puts the forearm through the thigh or the trunk is drawn as
  given.
- **No new dependency**, and the kernel untouched: the change is in `motoreel-humano`.

## 5. Open questions

- ~~**OQ-1. Input: angles or points.**~~ Settled 2026-12-03: (a). (a) **Recommended:** the two angles, as fitAI serves them.
  They cannot disagree with the fit's lengths, so the pose is always well defined; the points
  follow (AC3). (b) The elbow and wrist points: a caller-side length mismatch then has to be an
  error or be resolved silently.
- ~~**OQ-2. The wrist's exactness**~~ Settled 2026-12-03: (b). (§2's conflict.) (a) Stage 2 gains an optional third length
  per side, the hand's (wrist to grip), so elbow→wrist is set by the caller: wrist and grip both
  exact; a change to the fit, byte-identical when the length is absent. (b) **Recommended:**
  the elbow exact, the wrist on the right ray, its constant offset exposed (AC4 (b)); fitAI's 69-k
  then tests the wrist's direction to 1e-9 rad and its position within the stated offset, as its
  squat already tests the grip within 0.02 m. Reason: fitAI's own frame says the hand's lengths
  are table-derived (`TableDerivedLengths`), so a 1e-6 m wrist would be precision the data does
  not have. This changes fitAI SPEC-0069's 69-k criterion, so it is the owner's call for both
  repositories.
- ~~**OQ-3. The API's shape.**~~ Settled 2026-12-03: as recommended. Constraint AC1 rules out a new `Brazos` variant (rotorf-sico
  matches `Brazos` exhaustively) and a new `PoseSagital` field (it is built by literal).
  **Recommended:** a method on `Sagital` that re-poses one arm, `Sagital::new(q, ajuste)?
  .con_un_brazo(lado, a, φ)`, in the style of `con_pelvis_encima`. The spec settles the names.
- ~~**OQ-4. The idle hand.**~~ Settled 2026-12-03: (a). (a) **Recommended:** open (it holds nothing). (b) Closed, as every
  `Sagital` hand is today.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-03 | **The code outline approved; the flexion parameter is named `flexion`** (not `codo`, which names the elbow's point); **AC8 amended: an overflowing forearm angle is refused**, naming `flexion` (found by `qa`: two finite angles whose sum is ∞ drew a NaN wrist) | The owner: «apruebo, usa flexion». The overflow refusal was the recommendation put to the owner with the outline |
| 2026-12-03 | **Accepted, with every recommendation**: OQ-1 the two angles; OQ-2 (b) the elbow exact, the wrist on its ray with a stated constant offset (fitAI SPEC-0069's 69-k wrist test changes accordingly, in fitAI); OQ-3 a non-breaking method on `Sagital`; OQ-4 the idle hand open | The owner: «acepto las recomendaciones 1 2 3 4» |

## Changelog

- 2026-12-03: drafted, at fitAI's request (SPEC-0069 slice 69-0b, S-OQ-2).
- 2026-12-03: accepted with OQ-1 to OQ-4 as recommended; AC4 and AC7 resolved.
- 2026-12-03: AC8 amended (an overflowing forearm angle is refused); the parameter is `flexion`.
- 2026-12-03: implemented; `architect` approved the PR; `qa` signed off every AC (16 of 17 mutants
  killed, the survivor equivalent on this asset).
