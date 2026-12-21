# R-0029 — The feminine variant of the human figure

- **Status:** Accepted (owner's order, 2026-12-20; In progress: implemented, PR open)
- **Milestone:** MC (the creator pipeline)
- **Owner:** Gustavo Delgadillo (westerngazoo)
- **Created:** 2026-12-21
- **Depends on:** R-0023 (the human figure and its rig contract)
- **Realized by:** none (no spec: an additive selector, designed in §4; the precedent is R-0027)
- **QA:** `qa` agent run scoped to this requirement

## 1. Statement

`motoreel-humano` must carry a **second body**, a feminine figure, that lives beside the
heroic one: the same rig contract, the same fit, poses and layers, chosen per figure. Nothing
that draws the heroic body changes by a bit.

## 2. Rationale

fbf's reels will show women lifting (hip and glute work first). The heroic body (huge shoulders,
a V-taper) is not that figure. The owner asked for a higher waist-to-hip ratio, a narrower waist,
better defined legs and a V that does not come from hypertrophied shoulders, without touching the
figure the packaged reels use.

## 3. Acceptance criteria

- **AC1. Selection, without breaking anything.** `Variante { Heroico (default), Femenina }`;
  every existing public item keeps its signature and, for the heroic body, its output bit for bit
  (R-0023's golden and fbf reference still pass unchanged). A `Postura` written before the
  variants draws the heroic body (`Postura::variante` has a default).
- **AC2. The asset.** `assets/femenina/` holds the four files in the R-0021 rig contract; R-0023's
  contract tests (parts 4 mm inside their skin, wound outward, hands open and closed, a plane
  between each landmark bone and muscle, at most 4 000 triangles a layer) run on both variants.
  Their SHA-256 are pinned and `LICENSES.md` has a row for each, naming the script commit.
- **AC3. The shape, fixed.** The waist-to-hip ratio of the feminine skin hulls is 0.70 to 0.72,
  measured as a tape measure does (convex hull of the section) on the committed `skin.obj`:
  waist = the narrowest circumference between 0.58 H and 0.72 H; hips = the circumference at the
  buttocks' greatest backward reach, between 0.46 H and 0.56 H; H = 1.75 m. A test measures it
  (the heroic build's is 0.88 to 0.89).
- **AC4. Fit and poses on either body.** `Base::para` / `Base::del_cuerpo_de` / `Medidas::para`
  check lengths against the chosen body; its own lengths are the identity; a sagittal pose puts
  its hip, knee and ankle on the model's points to 1e-9 m.
- **AC5. Determinism.** Two renders, and a render on four threads, of the feminine figure are
  byte-identical; a golden frame matches.

## 4. Constraints & non-goals

Design: the variant travels in `Base` (so in every `Ajuste`, `Sagital` and `Angulos`); a pose
reports it through `Postura::variante`, and `figura_en`, `contornos` and `piel` read the body from
it. `cuerpo()` stays the heroic body. The arms still hang straight down at rest (the pose code
turns them from straight down), so the feminine hips and shoulders are chosen so the hanging hands
do not meet the thighs. Not covered: other builds, a continuous body-shape parameter, moving the
Blender scripts here.

## 5. Open questions

None.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-21 | Number R-0029 | R-0028 may be reserved for `motoreel-kit`'s second PR. |
| 2026-12-21 | Variant in `Base`, not a global | A figure's fit already travels with its pose; no hidden state. |
| 2026-12-21 | No spec | An additive selector over R-0023's design. |

## Changelog

- 2026-12-21: created.
