//! The body: the four embedded files, parsed once (SPEC-0023 §2.3).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use motoreel::{rig, Axes, Obj};

use crate::error::ErrorCuerpo;

const PIEL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/skin.obj"));
const MUSCULO: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/muscle.obj"));
const HUESO: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/bone.obj"));
const JUNTAS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/joints.tsv"));

/// The segments the crate reads by name: a rig without one of them is rejected.
const REQUERIDAS: [&str; 16] = [
    "upper_arm_l",
    "upper_arm_r",
    "forearm_l",
    "forearm_r",
    "hand_l",
    "hand_r",
    "grip_l",
    "grip_r",
    "thigh_l",
    "thigh_r",
    "shin_l",
    "shin_r",
    "foot_l",
    "foot_r",
    "neck",
    "head",
];

/// A parsed body: its three layers, each part's material name, and its rig.
pub struct Cuerpo {
    pub(crate) piel: Obj,
    pub(crate) musculo: Obj,
    pub(crate) hueso: Obj,
    /// Each muscle's and bone's first material (its group, its kind).
    pub(crate) nombres: BTreeMap<String, String>,
    juntas: BTreeMap<String, [f64; 3]>,
    /// The rig's rows in file order, `(segment, parent)`.
    pub(crate) filas: Vec<(String, Option<String>)>,
    /// The segments with a skin part (a grip has none).
    pub(crate) con_partes: BTreeSet<String>,
}

impl Cuerpo {
    /// Parses a body from its files' text: `skin.obj`, `muscle.obj`, `bone.obj` (Z up) and
    /// `joints.tsv`, in R-0021's rig contract. Its documented uses are the crate's adversarial
    /// tests and reading the rig ([`Cuerpo::junta_en_reposo`]); every drawing works on [`cuerpo`].
    ///
    /// # Errors
    /// [`ErrorCuerpo::Obj`] naming the file that does not parse (skin, muscle, bone, in that
    /// order); [`ErrorCuerpo::Rig`] for a bad row; [`ErrorCuerpo::FaltaJunta`] for a missing
    /// segment the crate reads by name.
    pub fn parse(
        piel: &str,
        musculo: &str,
        hueso: &str,
        juntas: &str,
    ) -> Result<Cuerpo, ErrorCuerpo> {
        let leer = |archivo: &'static str, t: &str| {
            Obj::parse(t, Axes::ZUp).map_err(|error| ErrorCuerpo::Obj { archivo, error })
        };
        let (piel_obj, musculo_obj, hueso_obj) = (
            leer("skin.obj", piel)?,
            leer("muscle.obj", musculo)?,
            leer("bone.obj", hueso)?,
        );
        let filas = rig::joints(juntas).map_err(ErrorCuerpo::Rig)?;
        if let Some(falta) = REQUERIDAS
            .into_iter()
            .find(|s| !filas.iter().any(|j| j.segment == *s))
        {
            return Err(ErrorCuerpo::FaltaJunta { segmento: falta });
        }
        let mut nombres = rig::first_materials(musculo);
        nombres.extend(rig::first_materials(hueso));
        let con_partes = rig::first_materials(piel)
            .keys()
            .map(|p| rig::segment(p).to_string())
            .collect();
        Ok(Cuerpo {
            piel: piel_obj,
            musculo: musculo_obj,
            hueso: hueso_obj,
            nombres,
            juntas: filas.iter().map(|j| (j.segment.clone(), j.at)).collect(),
            filas: filas.into_iter().map(|j| (j.segment, j.parent)).collect(),
            con_partes,
        })
    }

    /// The joint of segment `seg` at rest (m, asset frame: y up, facing +x, its right toward
    /// +z), or `None` when the rig has no such segment.
    #[must_use]
    pub fn junta_en_reposo(&self, seg: &str) -> Option<[f64; 3]> {
        self.juntas.get(seg).copied()
    }

    /// A joint the crate requires ([`REQUERIDAS`]), present by `parse`'s check.
    pub(crate) fn requerida(&self, seg: &'static str) -> [f64; 3] {
        // `parse` rejected a rig without it, and no `Cuerpo` is built any other way
        self.juntas
            .get(seg)
            .copied()
            .unwrap_or_else(|| panic!("a parsed body has `{seg}`"))
    }
}

/// The embedded body, parsed on first use.
///
/// # Panics
/// Never in a build whose tests passed: the embedded files are compile-time constants that the
/// crate's tests parse (`ac3::a_rig_without_a_shoulder_is_an_error`), so the panic, kept with its
/// message, is unreachable (SPEC-0023 §2.3).
#[must_use]
pub fn cuerpo() -> &'static Cuerpo {
    static C: OnceLock<Cuerpo> = OnceLock::new();
    C.get_or_init(|| {
        Cuerpo::parse(PIEL, MUSCULO, HUESO, JUNTAS)
            .unwrap_or_else(|e| panic!("motoreel-humano's embedded body: {e}"))
    })
}
