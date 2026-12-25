//! A pose (`Postura`), the skin's parts posed by one, and the fitted mesh (SPEC-0023 §2.6).

use garust::pga::Point;
use motoreel::{rig, Mesh, MeshError, Track};

use crate::capas::Ropa;
use crate::cuerpo::Variante;

/// A side of the figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lado {
    /// The figure's left (+x in the world).
    Izquierdo,
    /// The figure's right (−x).
    Derecho,
}

impl Lado {
    /// The rig's suffix for this side (`l`, `r`).
    pub(crate) fn sufijo(self) -> &'static str {
        match self {
            Lado::Izquierdo => "l",
            Lado::Derecho => "r",
        }
    }
}

/// How a figure stands: where each segment's rest points go (the fit) and the motor that poses
/// the segment. [`crate::Sagital`] and [`crate::Angulos`] are the crate's; a scene may write its
/// own, building its `al_mundo` on [`crate::Ajuste::al_mundo`] so its joints are the fitted ones.
pub trait Postura {
    /// The motor track of segment `seg`; a segment the pose does not name keeps the identity.
    fn pista(&self, seg: &str) -> Track;
    /// A rest point `p` of segment `seg` (asset frame), fitted, in the world, before `pista`.
    fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3];
    /// Whether the hand of segment `seg` is drawn closed (it holds something).
    fn puno(&self, seg: &str) -> bool;
    /// The side whose limbs work, or `None` when both do.
    fn lado(&self) -> Option<Lado>;
    /// Whether the skin's pelvis (the shorts' top) is painted after the rest of the body, as a
    /// batch of its own: a trunk leaning over its hips can have the torso and the shorts swap
    /// order as the camera turns. False by default.
    fn pelvis_encima(&self) -> bool {
        false
    }
    /// The body this pose draws (R-0029): the heroic one by default, so a pose written before
    /// the variants keeps drawing it. [`crate::Sagital`] and [`crate::Angulos`] answer with their
    /// fit's; a scene's own pose answers with the variant its `al_mundo` was fitted for.
    fn variante(&self) -> Variante {
        Variante::Heroico
    }
}

/// `malla` with every vertex moved by `f`.
///
/// # Errors
/// The [`MeshError`] of the moved vertices: `f` not affine (a face no longer planar or convex)
/// or not finite.
pub fn mover(malla: &Mesh, f: impl Fn([f64; 3]) -> [f64; 3]) -> Result<Mesh, MeshError> {
    let vs = malla
        .vertices()
        .iter()
        .map(|v| {
            let (x, y, z) = v.to_euclidean();
            let q = f([x, y, z]);
            Point::new(q[0], q[1], q[2])
        })
        .collect();
    Mesh::new(vs, malla.faces().to_vec(), malla.materials().to_vec())
}

/// The skin's parts (`tinta` false) or their ink hulls (`tinta` true), each with its segment and
/// its segment's track, fitted by `p`: a hand drawn open or closed as `p.puno` says. The skin's
/// names bind to `ropa`: `skin_blue` → `piel`, `skin_shorts` → `short`, `skin_shoe` → `tenis`,
/// `skin_ink` → `tinta`.
///
/// # Errors
/// The [`MeshError`] of a part moved by `p.al_mundo` (see [`mover`]).
///
/// # Panics
/// Never: `ropa` covers every name of the embedded skin, the only one this reaches (tested).
pub fn piel(
    ropa: &Ropa,
    p: &dyn Postura,
    tinta: bool,
) -> Result<Vec<(String, Mesh, Track)>, MeshError> {
    let viste = |nombre: &str| match nombre {
        "skin_blue" => Some(ropa.piel),
        "skin_shorts" => Some(ropa.short),
        "skin_shoe" => Some(ropa.tenis),
        "skin_ink" => Some(ropa.tinta),
        _ => None,
    };
    let mut out = Vec::new();
    for (parte, malla) in p
        .variante()
        .cuerpo()
        .piel
        .meshes(viste)
        .unwrap_or_else(|e| panic!("the embedded skin binds every name: {e}"))
    {
        let seg = rig::segment(&parte);
        let forma = parte
            .rsplit('.')
            .next()
            .unwrap_or("")
            .trim_end_matches("_ink");
        let sobra = if p.puno(seg) { "hand" } else { "fist" };
        if parte.ends_with("_ink") != tinta || (seg.starts_with("hand_") && forma == sobra) {
            continue;
        }
        out.push((
            seg.to_string(),
            mover(&malla, |q| p.al_mundo(seg, q))?,
            p.pista(seg),
        ));
    }
    Ok(out)
}
