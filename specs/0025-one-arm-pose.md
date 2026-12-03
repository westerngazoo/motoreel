# SPEC-0025 — The one-arm sagittal pose

- **Status:** Draft
- **Realizes:** R-0025
- **Author:** Claude (main session) with owner
- **Created:** 2026-12-03
- **Depends on:** SPEC-0023 (`Sagital`, `Ajuste`, `Postura`, `figura_en`)
- **Module(s):** `crates/motoreel-humano/src/sagital.rs`, `crates/motoreel-humano/src/ajuste.rs`;
  new `crates/motoreel-humano/tests/r0025_one_arm.rs`; `docs/human-figure.md` §3 and §4

## 1. Motivation

R-0025: a `Sagital` pose with one working arm, placed by two angles, naming its side. fitAI's
Estudio (SPEC-0069 slice 69-k) and rotorf-sico's reels draw the curl and the pushdown with it.

## 2. Design

### 2.1 The API: two additions, nothing changed

```rust
impl Sagital {
    /// The same pose with the arm on side `lado` working: the upper arm `brazo` rad from
    /// hanging, the forearm `codo` rad further, both forward positive, in the arm's own
    /// sagittal plane. The other arm keeps what `PoseSagital::brazos` gave it. The pose then
    /// names `lado` as its working side; that hand is drawn closed and the other open.
    pub fn con_un_brazo(self, lado: Lado, brazo: f64, codo: f64) -> Result<Sagital, ErrorPose>;
}

impl Ajuste {
    /// The fitted distance from the elbow's joint to the wrist's on side `lado`, m: where the
    /// fit (stages 1–2) puts the wrist along the forearm.
    pub fn codo_muneca(&self, lado: Lado) -> f64;
}
```

A method, not a `Brazos` variant nor a `PoseSagital` field (R-0025 OQ-3): rotorf-sico matches
`Brazos` exhaustively and builds `PoseSagital` by literal, and AC1 forbids breaking either. It
reads as the existing `con_pelvis_encima`, and the two compose in either order.

`codo_muneca` lives on `Ajuste` because the length is the fit's, the same for every pose; a
caller computes AC4's offset (`|codo_muneca − served forearm|`) before drawing a frame.

### 2.2 The arm, shared

`Sagital::new` places each arm, after the two link directions `du` (upper arm) and `df`
(forearm) are known, with this tail (today's code, unchanged):

```
codo   = hombro + lu · du
muneca = codo + lw · df
upper_arm_x ← motor(hr, hombro, hacia(du))
forearm_x   ← motor(er, codo,   hacia(df))
hand_x      ← motor(wr, muneca, hacia(df))
```

with `hr`, `er`, `wr` the fitted joints of `upper_arm_x`, `forearm_x`, `hand_x`,
`lu = hr.y − er.y`, `lw = er.y − wr.y` (the fitted arm hangs vertically: its joints share x and
z, so these are the true lengths), and `hombro` the shoulder's joint carried by the trunk's
motor. The tail moves, unchanged, into a private function `pon_brazo` that both
`Sagital::new` and `con_un_brazo` call. Same expressions, same order of operations: AC1's bytes
do not depend on a re-derivation.

### 2.3 `con_un_brazo`

1. **Refuse** a non-finite `brazo` or `codo`: `ErrorPose::NoFinito { campo: "brazo" }` /
   `"codo"`, before any arithmetic. Nothing else is refused (R-0025 AC8).
2. The trunk's motor is the pose's `torso` entry (set by `new`); `hombro = aplica(tronco, hr)`,
   exactly as `new` computes it.
3. `du = [0, −cos brazo, sin brazo]`, `df = [0, −cos(brazo + codo), sin(brazo + codo)]` (world
   `[x, up, forward]`; `en` maps the plane's (forward, up) to `[x, up, forward]`). x = 0 in both,
   so the shoulder, elbow and wrist share the shoulder's x.
4. `pon_brazo` for side `lado`: it overwrites that side's three motors.
5. `self.lado = Some(lado)`; return `self`.

`fitAI`'s convention is the same (fitai-core `exercise/arm.rs`: hanging is −y, a direction
`(sin a, −cos a)`, the forearm at `a + φ`), so its degrees convert with `to_radians` and nothing
else.

**Called twice** (both sides), the second call re-poses its arm and its side becomes the working
one; the first arm stays where the first call put it. Documented, not refused: one working side
is R-0025's scope, and this is the least surprising outcome of a builder.

### 2.4 The side and the hands

`Sagital` gains `lado: Option<Lado>` (`None` from `new`, so every existing pose behaves as
today).

- `Postura::lado` returns it. `figura_en` already lights a limb's group on the working side only
  (`capas.rs`, R-0023 AC7): no change there.
- `Postura::puno(seg)`: `true` when `lado` is `None` (today's behaviour); otherwise `true` only
  for the working side's segments (`seg` ends in `_` + its suffix). `piel` asks it for
  `hand_l`/`hand_r` and draws the fist or the open hand accordingly.

### 2.5 `codo_muneca`

`junta("forearm_" + s).y − junta("hand_" + s).y`: the fitted rest joints, which hang vertically.
Stage 3 does not touch the arms, so this holds with or without it.

### 2.6 Exactness, written out

- Elbow: `hombro + lu · du`, with `lu` the fitted upper arm (`TramosBrazo::brazo` when stage 2
  is given). Rounding only: AC2's 1e-9 m.
- Forearm direction: the hand's and the forearm's motors both use `hacia(df)`, and the wrist is
  `codo + lw · df`: the elbow→wrist direction is `df` to rounding (AC2's 1e-9 rad).
- Wrist against fitAI's point: both on the ray from the same elbow along the same direction, at
  `lw` and at fitAI's `forearm`: apart by `|lw − forearm|` (AC4), the same in every frame.
- AC3's elbow within 1e-6 m needs the drawn shoulder on the served one: the caller places the
  trunk (`cadera`, `torso`) by `human-figure.md` §4's shoulder formula, as fitAI's §2.6 already
  does for the squat.

### 2.7 Tests (`tests/r0025_one_arm.rs`), by acceptance criterion

| AC | Test |
|----|------|
| AC1 | Existing R-0023 suite green and goldens byte-identical (unchanged files); a `Sagital::new` pose has `lado() == None` and every hand closed |
| AC2 | For both sides, stage-2 fits and the identity fit, angles across `(−π, 2π)` incl. 0: elbow = shoulder + `lu`(sin a, −cos a) to 1e-9 m; `(wrist − elbow)` normalized against `(sin(a+φ), −cos(a+φ))` to 1e-9; shoulder, elbow, wrist x equal to 1e-9 m |
| AC3 | Synthetic fitAI frames (its formulas, written in the test): a curl (a = 0, φ 0→145°) and a pushdown (a = 0, φ 100°→0) for a 1.75 m body with `TramosBrazo::brazo` = `upper_arm`; trunk placed so the drawn shoulder is the served one; elbow within 1e-6 m in every frame |
| AC4 | Same frames: wrist on the ray (1e-9 rad), distance to the served wrist = `|codo_muneca − forearm|` to 1e-9 m in every frame; `codo_muneca` equals the drawn elbow→wrist distance |
| AC5 | The idle arm's elbow, wrist and grip bit-equal to `Sagital::new`'s for the same `PoseSagital` |
| AC6 | `Capas::MUSCULO.con(Grupo::Biceps, 1.0)`: exactly one lit mesh, on the working side (its vertices' mean x has the side's sign: left is +x) |
| AC7 | `puno("hand_" + working)` true, the other false; `piel` draws one fist and one open hand |
| AC8 | NaN and ±∞ for `brazo` and for `codo`: `NoFinito` naming each; `brazo = 10.0`, `codo = −3.0` draw |
| AC9 | A curl frame rendered twice and on four threads: byte-identical PPMs |
| AC10 | `docs/human-figure.md` names `con_un_brazo` and `codo_muneca` |

## 3. Code outline

```rust
// sagital.rs
pub struct Sagital {
    motores: BTreeMap<String, Motor3>,
    ajuste: Ajuste,
    pelvis_encima: bool,
    lado: Option<Lado>,
}

/// One arm's three motors from its link directions (SPEC-0025 §2.2): today's tail of `new`.
fn pon_brazo(motores: &mut BTreeMap<String, Motor3>, a: &Ajuste, l: &str, hombro: V3, du: V3, df: V3) {
    let j = |seg: &str| junta(a, &format!("{seg}_{l}"));
    let (hr, er, wr) = (j("upper_arm"), j("forearm"), j("hand"));
    let (lu, lw) = (hr[1] - er[1], er[1] - wr[1]);
    let codo = [hombro[0] + lu * du[0], hombro[1] + lu * du[1], hombro[2] + lu * du[2]];
    let muneca = [codo[0] + lw * df[0], codo[1] + lw * df[1], codo[2] + lw * df[2]];
    motores.insert(format!("upper_arm_{l}"), motor(hr, hombro, &hacia(du)));
    motores.insert(format!("forearm_{l}"), motor(er, codo, &hacia(df)));
    motores.insert(format!("hand_{l}"), motor(wr, muneca, &hacia(df)));
}

impl Sagital {
    pub fn con_un_brazo(mut self, lado: Lado, brazo: f64, codo: f64) -> Result<Sagital, ErrorPose> {
        for (campo, v) in [("brazo", brazo), ("codo", codo)] {
            if !v.is_finite() {
                return Err(ErrorPose::NoFinito { campo });
            }
        }
        let l = lado.sufijo();
        let hr = junta(&self.ajuste, &format!("upper_arm_{l}"));
        let hombro = aplica(&self.motores["torso"], hr); // the entry `new` always sets
        let (b, c) = (brazo, brazo + codo);
        let du = [0.0, -b.cos(), b.sin()];
        let df = [0.0, -c.cos(), c.sin()];
        pon_brazo(&mut self.motores, &self.ajuste, l, hombro, du, df);
        self.lado = Some(lado);
        Ok(self)
    }
}

impl Postura for Sagital {
    fn puno(&self, seg: &str) -> bool {
        self.lado.is_none_or(|l| seg.ends_with(&format!("_{}", l.sufijo())))
    }
    fn lado(&self) -> Option<Lado> {
        self.lado
    }
    // pista, al_mundo, pelvis_encima unchanged
}

// ajuste.rs
impl Ajuste {
    pub fn codo_muneca(&self, lado: Lado) -> f64 {
        let l = lado.sufijo();
        self.junta_requerida(&format!("forearm_{l}"))[1] - self.junta_requerida(&format!("hand_{l}"))[1]
    }
}
```

`junta` / `junta_requerida` stand for the existing "every joint read here is one
`Cuerpo::parse` requires" lookup (a justified panic, SPEC-0023 §2.9), factored once if a second
caller needs it, not duplicated. `self.motores["torso"]` indexes an entry `new` always inserts;
the implementation uses the same justified-panic lookup rather than a bare index.

## 4. Non-goals

R-0025 §4: no shoulder motion, nothing out of the plane, one working side, no collision, no new
dependency, the kernel untouched.

## 5. Open questions

None: R-0025's four were settled by the owner on 2026-12-03.

## 6. Acceptance criteria

- [ ] §2.7's tests, written first and red, then green.
- [ ] The gates (`project-specifics.md`) green under CI's toolchain.
- [ ] `docs/human-figure.md` §3 (`codo_muneca`) and §4 (the one-arm pose, its conventions and its
  exactness) updated.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| | | |

## Changelog

- 2026-12-03: drafted.
