# The human figure's asset: where each file comes from

Every file in this folder has a row here: its origin, its author and its licence. A file with no
row does not belong here. None is edited by hand, and none is generated in this repository: they
are the output of two Blender scripts kept outside it (R-0023 OQ-1), copied byte for byte
(`ac1::the_asset_is_the_reviewed_bytes` pins their SHA-256).

| File | Origin | Author | Licence |
|---|---|---|---|
| `skin.obj` | MakeHuman's base mesh with its targets (the macros, and the muscle, shoulder, neck and waist targets the script sets), generated with the MPFB 2.0.18 add-on in Blender 5.3.0 on 2026-11-30; cut into rigid segments, straightened and reduced to convex hulls, each part preceded by its ink hull (`…_ink`); each hand open (`.hand`) and closed (`.fist`) | The mesh and the targets: the MakeHuman team (MakeHuman Community), fetched 2026-11-30. The cut and the reduction: the owner of this repository | The base mesh and the targets: **CC0** (the header of the add-on's `data/3dobjs/base.obj`: released as CC0 in September 2020). The result: MIT OR Apache-2.0, as the repository |
| `muscle.obj` | The muscle groups: each a convex volume cut from that same body's surface (the patch of skin the group shows under), sunk under the skin with its floor toward its segment's axis; the limbs' filling cores are prisms on the axis. Each part's material names its group (`muscle_quads`) | The surface: `skin.obj`'s (MakeHuman, CC0). Which groups there are, their bounds and shapes: the owner of this repository | As `skin.obj` |
| `bone.obj` | The skeleton: long bones (a shaft and a knob at each end), skull and jaw cut from the head, a spine in blocks, ribs in tilted rings with a sternum, collarbones, shoulder blades, a pelvis, hands and feet in blocks; built from the rig's joints with fixed sizes. Each bone's material is its kind: `inner_landmark` (no muscle covers it, and none touches it but the skull and the jaw against the neck's muscle: it shows with the muscles on) or `inner_bone` (the x-ray only) | The owner of this repository (the skull and the hand and foot blocks start from `skin.obj`'s surface) | As `skin.obj` |
| `joints.tsv` | The heads of the bones of MPFB's `game_engine` rig fitted to that mesh, the arms and legs straightened by the script, and the point of each fist a held bar passes through (`grip_r`, `grip_l`) | As `skin.obj` | As `skin.obj` |
| `femenina/skin.obj` | The feminine variant (R-0029): MakeHuman's base mesh with its female macro (`gender` 0) and the detail targets `humano.py` sets for it (waist, V shape, shoulders, buttocks, legs), generated as `skin.obj` is (same add-on, Blender and steps), run with `humano.py … femenina` | As `skin.obj` | As `skin.obj` |
| `femenina/muscle.obj` | The muscle groups of that body, cut as `muscle.obj`'s are (the shin's filling core is thinner: 9 mm) | As `muscle.obj` | As `skin.obj` |
| `femenina/bone.obj` | The skeleton of that body, built as `bone.obj` | As `bone.obj` | As `skin.obj` |
| `femenina/joints.tsv` | The rig of that body, as `joints.tsv` | As `skin.obj` | As `skin.obj` |

- **MakeHuman:** <http://www.makehumancommunity.org/>; its licence:
  <https://static.makehumancommunity.org/about/license.html>.
- **Regenerated** in the owner's repository `westerngazoo/rotorf-sico`, at commit `a807fee`, by
  `fbf/tools/blender/humano.py` (the skin and the rig) and `fbf/tools/blender/humano_dentro.py`
  (the muscles and the bones), run with Blender 5.3.0 and the MPFB add-on 2.0.18; the `femenina/` files at commit `89ca0c6a` of the same repository (the `femenina` argument of `humano.py`). With the same
  versions the scripts write the same bytes (fixed parameters, no randomness).
- **MPFB** (the add-on the scripts drive) is **GPL-3.0-or-later**
  (<https://extensions.blender.org/add-ons/mpfb/>). It is only run, to model: none of its code,
  nor the scripts that import it, is in this repository or travels with a render.
- **Only CC0** for third-party meshes, as `assets/LICENSES.md` at the repository's root requires.

What the layers mean, and what they do not, is the contract in `docs/human-figure.md`: where each
group and bone sits, to the eye's scale; not anatomy to the millimetre, nothing about fibres,
origins or insertions.
