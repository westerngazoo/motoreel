# The human figure (`motoreel-humano`)

The contract of R-0023 / SPEC-0023: what the figure is, how it is fitted and posed, what its
layers may say and what they may not, and its limits. The crate's API is in Spanish (R-0023
OQ-2); this document is in English, as the rest of the docs.

## 1. What it is

A faceted body of real proportions (a heroic build, faceless), 1.75 m tall at rest, in rigid
convex segments, with two layers under its skin: its muscle groups and a shaped skeleton. The
four files are in `crates/motoreel-humano/assets/`, embedded in the crate, with their origin in
its `LICENSES.md` (MakeHuman, CC0). Every function works on that one body, `cuerpo()`.

## 2. The rig

R-0021's contract: every object is `segment.part`, it rides its segment's track, every muscle
and bone part lies 4 mm or more inside one skin part of its segment, and every part is wound
outward. `joints.tsv` has one row per segment, `segment parent x y z` (asset frame: metres,
y up, the figure facing +x, its right toward +z, the arms hanging):

| Segment | Parent | Its joint |
|---|---|---|
| `pelvis` | (root) | the hips' middle |
| `torso` | `pelvis` | the hips' middle (the trunk is pelvis and torso) |
| `neck` | `torso` | the neck's base |
| `head` | `neck` | the head's base |
| `upper_arm_l`, `upper_arm_r` | `torso` | the shoulder |
| `forearm_l`, `forearm_r` | `upper_arm_*` | the elbow |
| `hand_l`, `hand_r` | `forearm_*` | the wrist |
| `grip_l`, `grip_r` | `hand_*` | the point of the closed fist a held bar passes through (no parts) |
| `thigh_l`, `thigh_r` | `pelvis` | the hip |
| `shin_l`, `shin_r` | `thigh_*` | the knee |
| `foot_l`, `foot_r` | `shin_*` | the ankle |

Each hand comes open (`hand_*.hand`) and closed (`hand_*.fist`); a pose's `puno` chooses.

**The world** is y up, the figure facing +z, its left toward +x, the floor at y = 0, the
shoulders' joints in the plane z = 0.

## 3. The fit (`Ajuste`)

With `H` and `G` the rest joints of `upper_arm_l` and `grip_l` (asset frame):

**Stage 1, `Base { alto_hombro, hombro_agarre }`** (required):

```
escala  = alto_hombro / H.y
k_brazo = hombro_agarre / (escala · (H.y − G.y))
y = escala · p.y;  on upper_arm_*, forearm_*, hand_*, grip_*:  y = yh + k_brazo · (y − yh), yh = escala · H.y
world = [−escala · p.z, y, escala · (p.x − H.x)]
```

**Stage 2, `TramosBrazo { brazo, antebrazo }`** (optional), per side, from the heights after
stage 1 of the shoulder `y_H`, the elbow `y_E` and the grip `y_G`:

```
k_superior = brazo / (y_H − y_E);   k_inferior = antebrazo / (y_E − y_G)
upper_arm:            y' = y_H + (y − y_H) · k_superior
Δ = (y_H + (y_E − y_H) · k_superior) − y_E
forearm, hand, grip:  y' = (y_E + (y − y_E) · k_inferior) + Δ
```

**Stage 3, `Medidas { muslo, espinilla, tronco, tobillo }`** (optional), from the heights after
stages 1–2 of the hip `c`, the knee `r`, the shoulder `h` and the ankle `t`:

```
k_muslo = muslo / (c − r);  k_espinilla = espinilla / (r − t);  k_pie = tobillo / t;  k_tronco = tronco / (h − c)
thigh:          y' = c + (y − c) · k_muslo
shin:           y' = r + (y − r) · k_espinilla
foot:           y' = y · k_pie
pelvis, torso:  y' = h + (y − h) · k_tronco
```

`tronco` is the **vertical** distance from the hip's joint to the shoulder's (they are 25 mm
apart front to back at rest, which the fit keeps). Stage 3 stretches each segment about its own
joint: at rest the segments no longer meet. A sagittal pose places each joint on the model's
point, and a pose by angles carries each joint to where its parent's stretch puts it (§4), so a
posed figure is one chain.

Each length is checked: finite, positive, and within 0.5× to 2× the asset's own (stage 2's
against what stage 1 gives); a rejected one is an `ErrorMedidas` naming its field. The stretch
of stage 3 over a scaled base can therefore exceed 2×. `Base::del_cuerpo()`,
`TramosBrazo::de(&base)` and `Medidas::de(&base)` give the identity up to rounding.

**Where the wrist falls.** Stage 2 sets the elbow-to-**grip** length; the wrist keeps the asset's
share of it (elbow→wrist 0.2699 m of elbow→grip 0.3828 m at rest, 70.5 %).
`Ajuste::codo_muneca(lado)` is the fitted elbow-to-wrist length: a model with its own forearm
length states the wrist's offset from it, `|codo_muneca − forearm|` (for a 1.75 m body with stage
2 set to Winter's elbow-to-grip, forearm plus wrist-to-grip, about 8 mm).

## 4. The poses (`Postura`)

**`Sagital`**, from a `PoseSagital`: the hip, the knee and the ankle as (forward, up) points,
the trunk's, the head's and the foot's angles, and the arms (`Agarre` at a point, or `Rectos`
along a direction). Exactly:

- the drawn hip, knee and ankle are the given points, to 1e-9 m;
- the trunk turns by `torso − atan2(dz, tronco)`, `dz` the fitted rest offset of the shoulder's
  joint ahead of the hip's, so the drawn shoulder is `cadera + L·(sin torso, cos torso)`, with
  `L = hypot(tronco, dz)`, to 1e-9 m;
- the arms reach the grip by two links, the elbow down and back; the grip is within 0.02 m of the
  given point (it is 8 mm and 11.5 mm off the wrist's axis);
- the four lengths are the fit's `Medidas`, or, without them, those stages 1–2 give.

A pose that is not finite, has two of its hip, knee and ankle within 1 mm, straight arms along
zero, or a grip within 1 mm of its shoulder is an `ErrorPose`.

**One working arm: `Sagital::con_un_brazo(lado, brazo, flexion)`** (R-0025). It re-poses the arm
on side `lado` by two angles, radians, forward positive: the upper arm `brazo` from hanging and the
forearm `flexion` further: the upper arm along `(sin brazo, −cos brazo)` in the (forward, up)
plane, the forearm along `(sin(brazo + flexion), −cos(brazo + flexion))`, the convention of fitAI's served arm (its degrees convert with `to_radians` and
nothing else). Exactly:

- the shoulder is where the trunk carries it (unchanged);
- the drawn elbow is `shoulder + brazo_ajustado · (sin brazo, −cos brazo)`, to 1e-9 m, with
  `brazo_ajustado` the fit's upper arm (`TramosBrazo::brazo` when given); each segment's far end
  is the next joint, to 1e-9 m;
- the forearm points along `(sin(brazo + flexion), −cos(brazo + flexion))` and the drawn wrist is
  on that line at `Ajuste::codo_muneca` from the elbow (§3): a model's wrist is on the same ray,
  `|codo_muneca − forearm|` away, in every frame;
- the shoulder's, elbow's and wrist's joints share one x: the arm's own sagittal plane (the grip
  keeps the asset's small offset from the forearm's axis).

The other arm keeps what `PoseSagital::brazos` gave it: `Rectos { hacia: (0.0, -1.0) }` hangs it.
`Sagital::new` validates `brazos` for both arms, the one replaced too. The pose names `lado` its
working side: that hand is drawn closed and the other open, and a lit limb group lights on that
side only, **legs included** (a lit `Cuadriceps` lights that side's thigh). A non-finite angle is
`ErrorPose::NoFinito` naming it, and a `brazo + flexion` that overflows is too, naming `flexion`; any other angle
draws, its anatomical range being the caller's. Called again, the last call's side works and an
arm a call posed keeps that call's angles. The shoulder does not move, nothing leaves the plane,
and nothing checks the forearm against the trunk or the thigh.

**`Angulos`**, from a rotor per segment (radians, garust's convention; axes the world's at the
fitted rest pose), applied at the segment's joint relative to its parent, composed root to leaf
by the rig's `parent` column, then placed by `lugar`: `G(seg) = G(parent) · T(e) · R · T(−j)`,
with `j` the segment's fitted joint and `e` where its parent's stretch puts that joint (`e = j`
without stage 3). An unknown segment, one named twice, a grip, or a motor that moves the origin is
an `ErrorPose`.

With stage 3 an `Angulos` figure hangs from its shoulders, kept at the base's height: its soles are
on the floor only when `alto_hombro = tronco + muslo + espinilla + tobillo` (vertically); otherwise
`lugar` places it. The hip–shoulder length is vertical, as in §3.

A scene's own `Postura` builds its `al_mundo` on `Ajuste::al_mundo`, so its joints are the fitted
ones. With stage 3 it must place each segment's joint itself, as `Sagital` does, or chain it to its
parent's stretch, as `Angulos` does: `Ajuste::junta` is each segment's own joint, and at rest the
stretched segments do not meet. In `Sagital` and in a scene's own pose, a segment the pose does not
name keeps the identity motor; in `Angulos` it keeps its parent's motion.

## 5. The layers (`Capas`)

- **The skin** (`piel`): whole at 0, peeled at `u` (its ink hulls fade over the first
  `TINTA_SE_VA` = 0.14, then the facets lift and fade, head first), gone at 1 or `None`.
- **The muscles** (`musculo`, an opacity): bound as skin, so under the x-ray they are glass.
- **The bones** (`Huesos`): `Ninguno`; `Vistos`, the landmarks only, as any surface; `Rayos`, the
  whole skeleton as `Layer::Inner`, lit under the x-ray only.
- **Up to three lit groups** (`enciende`), each with a level in [0, 1], toward `Carne::carga`. The
  others follow `fondo`: `Fondo::Apaga`, toward `Carne::sombra` by `APAGA` = 0.25 times the
  brightest level; `Fondo::Sombra(f)`, by a level `f` that figures side by side share; or
  `Fondo::SinDato(a)`, when a scale colours the lit groups and the others carry no data: in
  `Carne::neutro` at opacity `a`, so they never read as the scale's 0 and the lit groups show
  through them (the lit ones then go from `Carne::musculo` to `Carne::carga`).
  A limb's group lights the working side when the pose has one (`Postura::lado`), both otherwise;
  a trunk's group (the glutes ride the pelvis) lights both. Out-of-range levels are clamped.

### The groups a scene can light

| `Grupo` | Material | The region it covers |
|---|---|---|
| `Deltoides` | `muscle_deltoid` | the cap of the shoulder, on the upper arm |
| `Pectoral` | `muscle_pec` | the front of the chest, each side |
| `Dorsal` | `muscle_lat` | the side of the back under the armpit, down to the waist |
| `Trapecio` | `muscle_traps` | the top of the back and the base of the neck (one part, the trunk's) |
| `Biceps` | `muscle_biceps` | the front of the upper arm (the elbow's flexors) |
| `Triceps` | `muscle_triceps` | the back of the upper arm |
| `Antebrazo` | `muscle_forearm` | the forearm, its flexors and its extensors |
| `Abdomen` | `muscle_abs` | the front of the belly, in blocks, from the pelvis up |
| `Gluteo` | `muscle_glutes` | the buttocks, on the pelvis |
| `Cuadriceps` | `muscle_quads` | the front of the thigh, up to the groin |
| `Isquiotibiales` | `muscle_hamstrings` | the back of the thigh |
| `Pantorrilla` | `muscle_calves` | the back of the shank |

Two materials are drawn and never lit: `muscle_shin` (the front of the shank, beside the tibia's
face) and `muscle_other` (the filling cores and the remaining volumes).

### The landmark bones

`inner_landmark` marks a bone no muscle covers, and none touches but the head's (below), so it shows with the muscles on: the
skull and the jaw (`head.skull`, `head.jaw`), the humerus' lower end, the wrist, the hand, the
femur's lower end, the kneecap, the tibia's head, its face and its lower end, and the foot, on
each side. On the body, a face plane separates each from every neighbouring muscle, so motoreel
orders them exactly from any camera. The head's two (the skull and the jaw) touch the neck's
muscle and no plane separates them: they are ordered by batch instead, the head painted after the
neck (§6), which holds for a camera in front of the figure and above its waist (§7). Every other
bone is `inner_bone`: it crosses a muscle's hull, and is drawn under the x-ray only.

### What a lit level may mean, and what it may not

A level may be, and nothing else:

- **a fade**, to say «this is the group the scene is about»; or
- **the moment at the joint the group extends, over one scale for the whole piece** (N·m over the
  largest shown), when the piece says so on screen: the colour is then what that joint asks of
  its extensors, calculated.

It is never **activation**, nor a muscle's force: nothing here computes a muscle's force, and how
a joint's moment is shared among its muscles is not in it. A group that crosses two joints has no
single joint to take its colour from.

## 6. The composition contract

A scene adds, in this order:

1. `contornos(&ropa, &postura, capas.piel)`: the ink hulls, a batch of their own;
2. **one empty edges object** (`Object::edges(Vec::new())`), which ends their depth group;
3. its own set, and `figura_en(&ropa, &carne, &postura, capas, con)`, whose output is the inside
   (bones per `Huesos`, then muscles), the skin, `con` (what the figure holds or leans on); then,
   each after an empty edges object, the skin's pelvis (when `pelvis_encima`), the neck and the
   head.

The skin's materials bind by the asset's names (`Ropa`): `skin_blue` → `piel`, `skin_shorts` →
`short`, `skin_shoe` → `tenis`, `skin_ink` → `tinta`. No palette is in the crate.

## 7. Limits

- **Rigid segments.** A joint turns; nothing bulges, stretches or slides. A deep hip angle shows
  the thighs entering the trunk's skin.
- **Not anatomy to the millimetre.** Where each group and bone sits, to the eye's scale; nothing
  about fibres, origins or insertions.
- **Widths are not fitted** (shoulders, hips): only lengths.
- **Stage 3 stretches each segment about its own joint**: a pose places or chains the joints
  (§4); a figure fitted with it and drawn at rest without either shows its legs apart.
- **Muscle–muscle pairs have no order rule**, and two skin parts cross at each joint: a new pose
  or camera needs its own blink check.
- **Hold the camera** while the skin starts to open, until every part's facets are lifting: a
  part's order changes when its first facet lifts.
- **The neck and the head are painted after the body**: right for a camera in front of the figure
  and above its waist; a hand raised in front of the face would be painted under it.
