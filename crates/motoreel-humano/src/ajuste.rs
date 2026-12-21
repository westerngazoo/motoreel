//! The fit, in three stages (SPEC-0023 §2.5): the base (a whole scale and the arm to the grip),
//! the arm in two (optional) and the legs' and the trunk's segments (optional). Stages 1 and 3
//! are fbf's operations written out, so a figure fitted as fbf fits it is drawn to the bit.

use crate::cuerpo::{cuerpo_de, Variante};
use crate::error::ErrorMedidas;

/// The variant's rest joints the fit reads: the left shoulder and grip.
fn hombro_agarre_en_reposo(v: Variante) -> ([f64; 3], [f64; 3]) {
    let c = cuerpo_de(v);
    (c.requerida("upper_arm_l"), c.requerida("grip_l"))
}

/// A length checked: finite, positive and within 0.5× to 2× `propio`.
fn largo(campo: &'static str, valor: f64, propio: f64) -> Result<f64, ErrorMedidas> {
    if !valor.is_finite() {
        Err(ErrorMedidas::NoFinito { campo, valor })
    } else if valor <= 0.0 {
        Err(ErrorMedidas::NoPositivo { campo, valor })
    } else if valor < 0.5 * propio || valor > 2.0 * propio {
        Err(ErrorMedidas::FueraDeRango { campo, valor })
    } else {
        Ok(valor)
    }
}

/// Whether segment `seg` is part of an arm (stretched by stage 1's `hombro_agarre`).
fn es_brazo(seg: &str) -> bool {
    ["upper_arm_", "forearm_", "hand_", "grip_"]
        .iter()
        .any(|p| seg.starts_with(p))
}

/// Stage 1: the shoulder's height and the shoulder-to-grip length (m), of one body
/// [`Variante`] (the heroic one unless made with [`Base::para`] or [`Base::del_cuerpo_de`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Base {
    variante: Variante,
    alto_hombro: f64,
    hombro_agarre: f64,
}

impl Base {
    /// The figure scaled until its shoulder joint is `alto_hombro` above the floor, its arms
    /// stretched along their length until the fist's grip point is `hombro_agarre` below it.
    ///
    /// # Errors
    /// [`ErrorMedidas`] naming the field, for a value not finite, not positive, or outside
    /// 0.5× to 2× the asset's own.
    pub fn new(alto_hombro: f64, hombro_agarre: f64) -> Result<Base, ErrorMedidas> {
        Base::para(Variante::Heroico, alto_hombro, hombro_agarre)
    }

    /// [`Base::new`] for the body of `variante`: the lengths are checked against that body's own.
    ///
    /// # Errors
    /// As [`Base::new`].
    pub fn para(
        variante: Variante,
        alto_hombro: f64,
        hombro_agarre: f64,
    ) -> Result<Base, ErrorMedidas> {
        let (h, g) = hombro_agarre_en_reposo(variante);
        Ok(Base {
            variante,
            alto_hombro: largo("alto_hombro", alto_hombro, h[1])?,
            hombro_agarre: largo("hombro_agarre", hombro_agarre, h[1] - g[1])?,
        })
    }

    /// The heroic asset's own: the identity, up to rounding.
    #[must_use]
    pub fn del_cuerpo() -> Base {
        Base::del_cuerpo_de(Variante::Heroico)
    }

    /// The asset's own of `variante`: the identity, up to rounding.
    #[must_use]
    pub fn del_cuerpo_de(variante: Variante) -> Base {
        let (h, g) = hombro_agarre_en_reposo(variante);
        Base {
            variante,
            alto_hombro: h[1],
            hombro_agarre: h[1] - g[1],
        }
    }

    /// The body this base is of.
    #[must_use]
    pub fn variante(&self) -> Variante {
        self.variante
    }

    #[must_use]
    pub fn alto_hombro(&self) -> f64 {
        self.alto_hombro
    }

    #[must_use]
    pub fn hombro_agarre(&self) -> f64 {
        self.hombro_agarre
    }
}

/// Stage 2, optional: the upper arm (shoulder to elbow) and the forearm (elbow to grip), m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TramosBrazo {
    brazo: f64,
    antebrazo: f64,
}

impl TramosBrazo {
    /// The two lengths, each checked against the length stage 1 gives it with `base`.
    ///
    /// # Errors
    /// [`ErrorMedidas`] naming `brazo` or `antebrazo`.
    pub fn new(base: &Base, brazo: f64, antebrazo: f64) -> Result<TramosBrazo, ErrorMedidas> {
        let propios = TramosBrazo::de(base);
        Ok(TramosBrazo {
            brazo: largo("brazo", brazo, propios.brazo)?,
            antebrazo: largo("antebrazo", antebrazo, propios.antebrazo)?,
        })
    }

    /// The lengths stage 1 gives with `base` (the left arm's): the identity, up to rounding.
    #[must_use]
    pub fn de(base: &Base) -> TramosBrazo {
        let b = Base1::new(*base);
        let y = |seg: &str| {
            b.al_mundo(
                seg,
                cuerpo_de(base.variante)
                    .junta_en_reposo(seg)
                    .unwrap_or_else(|| panic!("`Cuerpo::parse` requires `{seg}`")),
            )[1]
        };
        TramosBrazo {
            brazo: y("upper_arm_l") - y("forearm_l"),
            antebrazo: y("forearm_l") - y("grip_l"),
        }
    }

    #[must_use]
    pub fn brazo(&self) -> f64 {
        self.brazo
    }

    #[must_use]
    pub fn antebrazo(&self) -> f64 {
        self.antebrazo
    }
}

/// Stage 3, optional: the thigh (hip to knee), the shank (knee to ankle), the trunk (the
/// vertical from the hip's joint to the shoulder's) and the ankle's height, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Medidas {
    muslo: f64,
    espinilla: f64,
    tronco: f64,
    tobillo: f64,
}

impl Medidas {
    /// The four lengths, each checked against the heroic asset's own.
    ///
    /// # Errors
    /// [`ErrorMedidas`] naming the first field that fails, in argument order.
    pub fn new(
        muslo: f64,
        espinilla: f64,
        tronco: f64,
        tobillo: f64,
    ) -> Result<Medidas, ErrorMedidas> {
        Medidas::para(Variante::Heroico, muslo, espinilla, tronco, tobillo)
    }

    /// [`Medidas::new`] checked against the body of `variante`.
    ///
    /// # Errors
    /// As [`Medidas::new`].
    pub fn para(
        variante: Variante,
        muslo: f64,
        espinilla: f64,
        tronco: f64,
        tobillo: f64,
    ) -> Result<Medidas, ErrorMedidas> {
        let c = cuerpo_de(variante);
        let y = |s: &'static str| c.requerida(s)[1];
        let (cad, rod, hom, tob) = (y("thigh_l"), y("shin_l"), y("upper_arm_l"), y("foot_l"));
        Ok(Medidas {
            muslo: largo("muslo", muslo, cad - rod)?,
            espinilla: largo("espinilla", espinilla, rod - tob)?,
            tronco: largo("tronco", tronco, hom - cad)?,
            tobillo: largo("tobillo", tobillo, tob)?,
        })
    }

    /// The lengths stages 1–2 give with `base` (stage 2 touches no leg nor the trunk): the
    /// identity, up to rounding.
    #[must_use]
    pub fn de(base: &Base) -> Medidas {
        let a = Alturas::de(&Base1::new(*base));
        Medidas {
            muslo: a.cadera - a.rodilla,
            espinilla: a.rodilla - a.tobillo,
            tronco: a.hombro - a.cadera,
            tobillo: a.tobillo,
        }
    }

    #[must_use]
    pub fn muslo(&self) -> f64 {
        self.muslo
    }

    #[must_use]
    pub fn espinilla(&self) -> f64 {
        self.espinilla
    }

    #[must_use]
    pub fn tronco(&self) -> f64 {
        self.tronco
    }

    #[must_use]
    pub fn tobillo(&self) -> f64 {
        self.tobillo
    }
}

/// Stage 1 with its factors (fbf's `humano::Ajuste`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Base1 {
    variante: Variante,
    hombro: [f64; 3],
    escala: f64,
    k_brazo: f64,
}

impl Base1 {
    fn new(b: Base) -> Base1 {
        let (hombro, agarre) = hombro_agarre_en_reposo(b.variante);
        let escala = b.alto_hombro / hombro[1];
        Base1 {
            variante: b.variante,
            hombro,
            escala,
            k_brazo: b.hombro_agarre / (escala * (hombro[1] - agarre[1])),
        }
    }

    fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3] {
        let (h, escala) = (self.hombro, self.escala);
        let mut y = escala * p[1];
        if es_brazo(seg) {
            let yh = escala * h[1];
            y = yh + self.k_brazo * (y - yh);
        }
        [-escala * p[2], y, escala * (p[0] - h[0])]
    }
}

/// Stage 2's factors for one side.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Brazo2 {
    y_hombro: f64,
    y_codo: f64,
    k_superior: f64,
    k_inferior: f64,
    /// Where the elbow went.
    delta: f64,
}

impl Brazo2 {
    fn new(b: &Base1, t: TramosBrazo, l: &str) -> Brazo2 {
        let c = cuerpo_de(b.variante);
        let y = |seg: String| {
            b.al_mundo(
                &seg,
                c.junta_en_reposo(&seg)
                    .unwrap_or_else(|| panic!("`Cuerpo::parse` requires `{seg}`")),
            )[1]
        };
        let (y_hombro, y_codo, y_agarre) = (
            y(format!("upper_arm_{l}")),
            y(format!("forearm_{l}")),
            y(format!("grip_{l}")),
        );
        let k_superior = t.brazo / (y_hombro - y_codo);
        let k_inferior = t.antebrazo / (y_codo - y_agarre);
        let delta = (y_hombro + (y_codo - y_hombro) * k_superior) - y_codo;
        Brazo2 {
            y_hombro,
            y_codo,
            k_superior,
            k_inferior,
            delta,
        }
    }

    fn estira(&self, superior: bool, y: f64) -> f64 {
        if superior {
            self.y_hombro + (y - self.y_hombro) * self.k_superior
        } else {
            (self.y_codo + (y - self.y_codo) * self.k_inferior) + self.delta
        }
    }
}

/// The heights after stages 1–2 that stage 3 reads.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Alturas {
    cadera: f64,
    rodilla: f64,
    tobillo: f64,
    hombro: f64,
}

impl Alturas {
    fn de(b: &Base1) -> Alturas {
        let c = cuerpo_de(b.variante);
        let y = |s: &'static str| b.al_mundo(s, c.requerida(s))[1];
        Alturas {
            cadera: y("thigh_l"),
            rodilla: y("shin_l"),
            tobillo: y("foot_l"),
            hombro: y("upper_arm_l"),
        }
    }
}

/// Stage 3's factors (fbf's `humano_sagital::Ajuste`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Piernas {
    a: Alturas,
    muslo: f64,
    espinilla: f64,
    pie: f64,
    tronco: f64,
}

/// The fit of an embedded body (its [`Base`]'s variant): stage 1, and stages 2 and 3 when given. Its factors are
/// computed once, in [`Ajuste::new`]; its fields are private so they cannot go stale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ajuste {
    base: Base,
    tramos: Option<TramosBrazo>,
    medidas: Option<Medidas>,
    uno: Base1,
    dos: Option<[Brazo2; 2]>,
    tres: Option<Piernas>,
}

impl Ajuste {
    /// The fit of `base`, with the arm in two (`tramos`) and the segments (`medidas`) when
    /// given. Without them, none of their operations run: a figure fitted with the base alone
    /// is drawn as fbf's reels draw it.
    #[must_use]
    pub fn new(base: Base, tramos: Option<TramosBrazo>, medidas: Option<Medidas>) -> Ajuste {
        let uno = Base1::new(base);
        let dos = tramos.map(|t| [Brazo2::new(&uno, t, "l"), Brazo2::new(&uno, t, "r")]);
        let tres = medidas.map(|m| {
            let a = Alturas::de(&uno);
            Piernas {
                a,
                muslo: m.muslo / (a.cadera - a.rodilla),
                espinilla: m.espinilla / (a.rodilla - a.tobillo),
                pie: m.tobillo / a.tobillo,
                tronco: m.tronco / (a.hombro - a.cadera),
            }
        });
        Ajuste {
            base,
            tramos,
            medidas,
            uno,
            dos,
            tres,
        }
    }

    #[must_use]
    pub fn base(&self) -> Base {
        self.base
    }

    #[must_use]
    pub fn tramos(&self) -> Option<TramosBrazo> {
        self.tramos
    }

    #[must_use]
    pub fn medidas(&self) -> Option<Medidas> {
        self.medidas
    }

    /// A rest point `p` of segment `seg` (asset frame) in the world, fitted: y up, facing +z,
    /// its left toward +x, the floor at y = 0, the shoulders' joints in the plane z = 0.
    #[must_use]
    pub fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3] {
        let mut q = self.uno.al_mundo(seg, p);
        if let (Some(dos), Some((tramo, l))) = (&self.dos, seg.rsplit_once('_')) {
            let brazo = match l {
                "l" => Some(&dos[0]),
                "r" => Some(&dos[1]),
                _ => None,
            };
            if let Some(b) = brazo {
                match tramo {
                    "upper_arm" => q[1] = b.estira(true, q[1]),
                    "forearm" | "hand" | "grip" => q[1] = b.estira(false, q[1]),
                    _ => {}
                }
            }
        }
        if let Some(t) = &self.tres {
            let a = &t.a;
            q[1] = match seg.trim_end_matches("_l").trim_end_matches("_r") {
                "thigh" => a.cadera + (q[1] - a.cadera) * t.muslo,
                "shin" => a.rodilla + (q[1] - a.rodilla) * t.espinilla,
                "foot" => q[1] * t.pie,
                "pelvis" | "torso" => a.hombro + (q[1] - a.hombro) * t.tronco,
                _ => q[1],
            };
        }
        q
    }

    /// The joint of segment `seg`, fitted, in the world; `None` when the rig has no `seg`. It is
    /// the segment's own joint: with stage 3, where its parent's stretched end lies differs (a pose
    /// places or chains the joints: `Sagital`, `Angulos`).
    #[must_use]
    pub fn junta(&self, seg: &str) -> Option<[f64; 3]> {
        cuerpo_de(self.base.variante)
            .junta_en_reposo(seg)
            .map(|p| self.al_mundo(seg, p))
    }

    /// The four lengths the sagittal pose uses: stage 3's, or those stages 1–2 give.
    pub(crate) fn largos(&self) -> Medidas {
        self.medidas.unwrap_or_else(|| Medidas::de(&self.base))
    }
}
