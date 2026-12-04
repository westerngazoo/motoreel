# SPEC-0025 — The one-arm sagittal pose

- **Status:** Accepted (revision 3: the outline approved by the owner, `flexion`, the overflow refusal)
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
    /// hanging, the forearm `flexion` rad further, both forward positive, in the arm's own
    /// sagittal plane. The other arm keeps what `PoseSagital::brazos` gave it. The pose then
    /// names `lado` as its working side: that hand is drawn closed and the other open, and a
    /// lit limb group (arm or leg) lights on that side only.
    ///
    /// Called again, the last call's side is the working one; an arm a call posed keeps that
    /// call's angles (§2.3).
    ///
    /// # Errors
    /// [`ErrorPose::NoFinito`] naming `brazo` or `flexion` when it is NaN or infinite, or naming
    /// `flexion` when `brazo + flexion` overflows. Any other angle draws.
    pub fn con_un_brazo(self, lado: Lado, brazo: f64, flexion: f64) -> Result<Sagital, ErrorPose>;
}

impl Ajuste {
    /// The fitted distance from the elbow's joint to the wrist's on side `lado`, m: where the
    /// fit (stages 1–2) puts the wrist along the forearm. Stage 3 does not change it.
    #[must_use]
    pub fn codo_muneca(&self, lado: Lado) -> f64;

    /// The fitted joint of a segment `Cuerpo::parse` requires (crate-internal).
    pub(crate) fn junta_requerida(&self, seg: &str) -> [f64; 3];
}
```

A method, not a `Brazos` variant nor a `PoseSagital` field (R-0025 OQ-3): rotorf-sico matches
`Brazos` exhaustively and builds `PoseSagital` by literal, and AC1 forbids breaking either. It
reads as the existing `con_pelvis_encima`, and the two compose in either order.

`codo_muneca` lives on `Ajuste` because the length is the fit's, the same for every pose; a
caller computes AC4's offset (`|codo_muneca − served forearm|`) before drawing a frame.

`junta_requerida` is the one lookup for a joint the rig always has: `junta(seg)` with the
justified panic of SPEC-0023 §2.9 ("`Cuerpo::parse` requires `{seg}`"). It replaces the two
copies in `sagital.rs` (the closure in `new`, the lookup in `agarre`) and serves the three new
callers. It takes `&str`, because the new callers build names with `format!`
(`Cuerpo::requerida` takes `&'static str`).

### 2.2 The arm, shared

`Sagital::new` places each arm, once the link directions `du` (upper arm) and `df` (forearm)
are known, with this tail (today's code, unchanged):

```
codo   = hombro + lu · du
muneca = codo + lw · df
upper_arm_x ← motor(hr, hombro, hacia(du))
forearm_x   ← motor(er, codo,   hacia(df))
hand_x      ← motor(wr, muneca, hacia(df))
```

with `hr`, `er`, `wr` the fitted joints of `upper_arm_x`, `forearm_x`, `hand_x`,
`lu = hr.y − er.y`, `lw = er.y − wr.y`, and `hombro` the shoulder's joint carried by the trunk's
motor.

**The arm hangs vertically in the fit**, so `lu` and `lw` are true lengths: the crate's
`assets/joints.tsv` has the three joints at one x and z per side, stage 1 maps x and z by the
same arithmetic, stage 2 changes only y, and stage 3 does not touch the arms. A test pins it
(§2.7, "vertical"), so an asset change breaks a test, not the exactness.

The tail moves, unchanged, into a private `pon_brazo(motores, ajuste, lado, hombro, du, df)`
that both `Sagital::new` and `con_un_brazo` call; `lw` is `ajuste.codo_muneca(lado)` (the same
two joints, the same subtraction, so the same bits), which makes "the drawn elbow→wrist distance
is `codo_muneca`" structural. `new`'s loop runs over `[(Lado::Izquierdo, 1.0),
(Lado::Derecho, −1.0)]` and takes the suffix from `Lado::sufijo`. Same expressions, same order
of operations: no operation changes, so `new`'s output is bit-identical (AC1).

### 2.3 `con_un_brazo`

1. **Refuse** a non-finite `brazo` or `flexion`, or a non-finite `brazo + flexion` (the
   forearm's angle: two finite angles can overflow), as `NoFinito { campo: "brazo" }` /
   `"flexion"`, before any other arithmetic. Nothing else is refused (R-0025 AC8).
2. `hombro = aplica(&self.tronco, ajuste.junta_requerida("upper_arm_" + s))`, exactly as `new`
   computes it. `Sagital` keeps the trunk's motor in a field, `tronco: Motor3`, set by `new`; no
   lookup, no panic path.
3. `du = [0, −cos brazo, sin brazo]`, `df = [0, −cos(brazo + flexion), sin(brazo + flexion)]`, in
   the world's `[x, up, forward]` (`new`'s `en` maps the plane's (forward, up) the same way).
   Their x is 0, so the shoulder's, elbow's and wrist's joints share the shoulder's x exactly.
4. `pon_brazo` for `lado`: it overwrites that side's three motors.
5. `self.lado = Some(lado)`; return `self`.

fitAI's convention is the same (R-0025 §2: hanging is −y, a direction `(sin a, −cos a)`, the
forearm at `a + φ`), so its degrees convert with `to_radians` and nothing else.

**Called twice.** The same side: the result equals one call with the last angles. The other side:
both arms are posed, the second call's side works, and the first arm keeps its angles with its
hand open and its groups unlit. That state is outside R-0025's scope (one working side); it is
documented and pinned by a test rather than refused, because refusing needs a new `ErrorPose`
variant, a change to a public enum for a misuse that draws something sensible.

### 2.4 The side and the hands

`Sagital` gains two private fields: `lado: Option<Lado>` (`None` from `new`, so every existing
pose behaves as today) and `tronco: Motor3`. It is only built inside the crate; its `Debug`
output grows, nothing else is visible.

- `Postura::lado` returns `lado`. `figura_en` already lights a limb's group on the working side
  only (`capas.rs`, R-0023 AC7), **legs included**: with a working side, a lit `Cuadriceps`
  lights that side's thigh only. No change in `capas.rs`; `human-figure.md` §4 says so.
- `Postura::puno(seg)`: `true` when `lado` is `None` (today); otherwise true only for the working
  side's segments, by the same test as `capas::lado_de`:
  `seg.strip_suffix(l.sufijo()).is_some_and(|s| s.ends_with('_'))`. `piel` asks it for
  `hand_l`/`hand_r` and draws the fist or the open hand.

### 2.5 `codo_muneca`

`junta_requerida("forearm_" + s).y − junta_requerida("hand_" + s).y`.

### 2.6 Exactness, written out

"Drawn" means what the pose returns: the drawn elbow is `articulacion("forearm_s")`, the drawn
wrist `articulacion("hand_s")`, the drawn shoulder `articulacion("upper_arm_s")`.

- **Elbow on its angle** (AC2): `hombro + lu · du`, rounding only: 1e-9 m.
- **The links join** (AC2): `posado("upper_arm_s", junta("forearm_s"))` is the drawn elbow and
  `posado("forearm_s", junta("hand_s"))` the drawn wrist, to 1e-9 m. A joint is its own motor's
  fixed point, so the elbow and wrist checks alone test only translations; these two check that
  each segment's turn carries its far end onto the next joint, i.e. the mesh follows the link
  (a wrong sign in `hacia` fails here).
- **Forearm direction** (AC2): the wrist is `codo + lw · df`, so `(wrist − elbow)/lw = df` to
  1e-9.
- **On fitAI's points** (AC3, AC4). Two elbows are in play: the drawn one, `S_d + lu · du`, and
  the served one, `S_s + U · du` (the same `du`: the same angle). With `lu = U`
  (`TramosBrazo::brazo` = the served upper arm) they differ by `S_d − S_s` only, which is the
  rounding of placing the trunk by `human-figure.md` §4's shoulder formula: ~1e-15 m. So the
  drawn elbow is the served one to 1e-9 m (the test asserts 1e-9; fitAI's contract keeps 1e-6).
  The wrists: `E_d + lw · df` and `E_s + F · df`, the same `df`, so the drawn wrist lies on the
  served elbow→wrist ray and `|W_d − W_s| = |lw − F|` up to `|E_d − E_s|`, i.e. to 1e-9 m, in
  every frame (AC4).

### 2.7 Tests (`tests/r0025_one_arm.rs`), by acceptance criterion

Fits under test: the identity (`Base::del_cuerpo()`), stage 1–2 (`TramosBrazo` 10 % longer and
5 % shorter than the base's), and **stages 1–2–3** (`Medidas` from Winter's fractions for a
1.75 m body, the consumer's configuration; stage 3 changes the trunk's motor that carries the
shoulder). A test needing the trunk's length reads it as
`ajuste.medidas().unwrap_or_else(|| Medidas::de(&ajuste.base()))`.

| AC | Test |
|----|------|
| AC1 | The R-0023 suite unchanged and green, its goldens byte-identical: **run on macOS aarch64** (the reference platform: on CI's Linux the goldens compare motors to 1e-12 and skip the hashes, `LIBM_DE_LA_REFERENCIA`), recorded in the PR. Plus: a `Sagital::new` pose has `lado() == None` and both hands closed |
| vertical | For both sides and every fit: `upper_arm`, `forearm`, `hand`'s fitted joints share x and z bit for bit |
| AC2 | Both sides × the three fits × angles across (−π, 2π), 0 included: elbow = shoulder + `lu`(sin a, −cos a) to 1e-9 m; the links join (§2.6) to 1e-9 m; `(wrist − elbow)/lw` against (sin(a+φ), −cos(a+φ)) to 1e-9; the three joints' x equal to 1e-9 m |
| AC3 | Synthetic fitAI frames (R-0025 §2's formulas, written in the test): a curl (a = 0, φ 0→145°) and a pushdown (a = 0, φ 100°→0) on the 1–2–3 fit with `TramosBrazo::brazo` = `upper_arm`; the trunk placed so the drawn shoulder is the served one; elbow to 1e-9 m in every frame |
| AC4 | Same frames: the wrist on the served ray (1e-9), its distance to the served wrist `|codo_muneca − forearm|` to 1e-9 m in every frame; `codo_muneca` equals the drawn elbow→wrist distance |
| AC5 | The idle arm's three motors bit-equal (`to_matrix`) to `Sagital::new`'s for the same `PoseSagital` |
| AC6 | `Capas::MUSCULO.con(Grupo::Biceps, 1.0)`: exactly one lit mesh, on the working side (its vertices' mean x has the side's sign: left is +x); both sides tried |
| AC7 | `puno("hand_" + working)` true, the other false; `piel` returns one fist and one open hand |
| AC8 | NaN, +∞ and −∞ for `brazo` and for `flexion`: `NoFinito` naming each; `(f64::MAX, f64::MAX)` and its negative: `NoFinito` naming `flexion`; `brazo = 10.0`, `flexion = −3.0` draw |
| AC9 | A curl frame rendered twice and on four threads: byte-identical PPMs |
| AC10 | `docs/human-figure.md` names `con_un_brazo` and `codo_muneca` |
| twice | Same side twice = one call with the last angles (motors bit-equal); the other side second: the first arm keeps its angles, its hand opens, `lado()` is the second side |

## 3. Code outline

```rust
// ajuste.rs
impl Ajuste {
    /// The fitted joint of a segment the rig always has (SPEC-0023 §2.9's justified panic).
    pub(crate) fn junta_requerida(&self, seg: &str) -> [f64; 3] {
        self.junta(seg)
            .unwrap_or_else(|| panic!("`Cuerpo::parse` requires `{seg}`"))
    }

    #[must_use]
    pub fn codo_muneca(&self, lado: Lado) -> f64 {
        let l = lado.sufijo();
        self.junta_requerida(&format!("forearm_{l}"))[1]
            - self.junta_requerida(&format!("hand_{l}"))[1]
    }
}

// sagital.rs
pub struct Sagital {
    motores: BTreeMap<String, Motor3>,
    ajuste: Ajuste,
    pelvis_encima: bool,
    tronco: Motor3,
    lado: Option<Lado>,
}

/// One arm's three motors from its link directions (SPEC-0025 §2.2): `new`'s former tail.
fn pon_brazo(
    motores: &mut BTreeMap<String, Motor3>,
    a: &Ajuste,
    lado: Lado,
    hombro: V3,
    du: V3,
    df: V3,
) {
    let l = lado.sufijo();
    let j = |seg: &str| a.junta_requerida(&format!("{seg}_{l}"));
    let (hr, er, wr) = (j("upper_arm"), j("forearm"), j("hand"));
    let (lu, lw) = (hr[1] - er[1], a.codo_muneca(lado));
    let codo = [hombro[0] + lu * du[0], hombro[1] + lu * du[1], hombro[2] + lu * du[2]];
    let muneca = [codo[0] + lw * df[0], codo[1] + lw * df[1], codo[2] + lw * df[2]];
    motores.insert(format!("upper_arm_{l}"), motor(hr, hombro, &hacia(du)));
    motores.insert(format!("forearm_{l}"), motor(er, codo, &hacia(df)));
    motores.insert(format!("hand_{l}"), motor(wr, muneca, &hacia(df)));
}

impl Sagital {
    pub fn con_un_brazo(mut self, lado: Lado, brazo: f64, flexion: f64) -> Result<Sagital, ErrorPose> {
        let antebrazo = brazo + flexion;
        for (campo, v) in [("brazo", brazo), ("flexion", flexion), ("flexion", antebrazo)] {
            if !v.is_finite() {
                return Err(ErrorPose::NoFinito { campo });
            }
        }
        let hr = self.ajuste.junta_requerida(&format!("upper_arm_{}", lado.sufijo()));
        let hombro = aplica(&self.tronco, hr);
        let du = [0.0, -brazo.cos(), brazo.sin()];
        let df = [0.0, -antebrazo.cos(), antebrazo.sin()];
        pon_brazo(&mut self.motores, &self.ajuste, lado, hombro, du, df);
        self.lado = Some(lado);
        Ok(self)
    }
}

impl Postura for Sagital {
    fn puno(&self, seg: &str) -> bool {
        self.lado
            .is_none_or(|l| seg.strip_suffix(l.sufijo()).is_some_and(|s| s.ends_with('_')))
    }
    fn lado(&self) -> Option<Lado> {
        self.lado
    }
    // pista, al_mundo, pelvis_encima unchanged
}
```

`new` keeps its body up to the arm directions; its loop becomes
`for (lado, s) in [(Lado::Izquierdo, 1.0), (Lado::Derecho, -1.0)]` with `l = lado.sufijo()`,
computes `hombro`, `du`, `df` exactly as today, and calls `pon_brazo`. It stores `tronco`.

## 4. Non-goals

R-0025 §4: no shoulder motion, nothing out of the plane, one working side, no collision, no new
dependency, the kernel untouched.

## 5. Open questions

None: R-0025's four were settled by the owner on 2026-12-03.

## 6. Acceptance criteria

- [ ] §2.7's tests, written first and red, then green.
- [ ] The gates (`project-specifics.md`) green under CI's toolchain.
- [ ] The R-0023 suite run on macOS aarch64 (byte-identical goldens and the fbf reference's
  hashes), recorded in the PR: CI's Linux cannot see AC1's bytes.
- [ ] `docs/human-figure.md` §3 (`codo_muneca`) and §4 (the one-arm pose, its conventions and its
  exactness; that the working side also confines a lit leg group to that side; that `new`
  validates `brazos` for both arms, the replaced one too) updated.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-03 | Revision 3: the outline approved; the parameter is `flexion`; an overflowing `brazo + flexion` is refused (R-0025 AC8 amended) | The owner: «apruebo, usa flexion» |
| 2026-12-03 | Revision 2, on the architect's review: the links-join and full-fit tests, AC1 on macOS, `junta_requerida`, the exactness chain of §2.6 derived, a twice-called test, `lw` from `codo_muneca`, `tronco` stored, `# Errors`/`#[must_use]`, `puno` by `lado_de`'s test, the docs on legs and on `brazos` being validated for both arms | `architect`: approved with changes |

## Changelog

- 2026-12-03: drafted; revision 2 on the architect's review; revision 3 on the owner's approval.
