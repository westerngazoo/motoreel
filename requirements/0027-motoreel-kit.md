# R-0027 — `motoreel-kit`: the generic 3D pieces, shared

- **Status:** Accepted (owner: «Adelante», 2026-12-18; QA sign-off pending)
- **Milestone:** MC (the creator pipeline)
- **Owner:** Gustavo Delgadillo (westerngazoo)
- **Created:** 2026-12-18
- **Depends on:** R-0018 (the faceted meshes the generators build), R-0024 (garust by git rev)
- **Realized by:** none — a move with no design of its own; the PR carries it
- **QA:** `qa` agent run scoped to this requirement

## 1. Statement

The pieces of a 3D scene that know neither a figure nor a brand live in this workspace, in a
crate of their own, `motoreel-kit`: the low-poly generators (capsule, sphere, prism, band, box,
ink hull), the speed-ramp clock with the camera's soft ease, and the suspended particles. A
crate outside this repository takes them by `git` and `rev` like `motoreel-humano`.

## 2. Rationale

They were written inside one account's reels (`rotorf-sico/fbf`, then `brand/rf-3d`) and sit
on `rf-marca`'s side of the line only by accident: they import nothing from it. Every new
scene (a kart, a machine) needs the same generators; copying them per account is what the
owner called the structural gap (2026-12-17). `motoreel` itself stays the bare kernel with
`garust` as its single dependency, so the pieces go to a sibling crate, not to the core (as
`motoreel-humano` did).

## 3. Acceptance criteria

- **AC1.** `motoreel-kit` is a workspace member depending only on `motoreel` (without its
  `text` feature) and `garust`.
- **AC2.** Its public items, behaviour and tests are those of the modules it was moved from:
  the 17 tests of `kit`, `tiempo` and `particulas` pass unchanged.
- **AC3.** The gate is green for the workspace: test, clippy `-D warnings`, fmt check (the
  package is added to the scoped command and to CI).
- **AC4.** The first consumer (`rotorf-sico/brand/rf-3d`) re-exports the three modules and
  renders the same frames: sha256 of the review frames of a 3D reel is identical before and
  after.

## 4. Constraints & non-goals

Nothing is renamed or redesigned: names (Spanish included) stay, so no consumer path changes.
Not covered: `camara`, `vista`, `grafica`, `listones` and `escaner` (they take the canvas
frame from `rf-marca`; a later requirement parametrizes it) and everything with a palette
(`materiales`, `estudio`, `marcas`), which stays with the brand.

## 5. Open questions

None.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-18 | A sibling crate, not a module of `motoreel` | The core keeps `garust` as its single dependency (`project-specifics.md`). |
| 2026-12-18 | No spec: a move | Same as R-0024; the PR shows the diff is a rename of the path. |

## Changelog

- 2026-12-18: created.
