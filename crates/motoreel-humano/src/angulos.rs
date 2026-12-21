//! The figure posed by joint angles (SPEC-0023 §2.6): a rotor per segment about its fitted
//! joint, composed root to leaf by the rig's `parent` column, then placed.
//!
//! **The chain.** Stage 3 of the fit stretches each segment about its own joint, so with
//! [`crate::Medidas`] the segments do not meet at rest (the thigh's lower end is not the
//! shank's joint). Here each segment's joint is carried to where its parent's stretch puts it
//! (`Ajuste::al_mundo(parent, rest joint)`), so the posed figure is one chain whose hip–knee,
//! knee–ankle and hip–shoulder (vertical) distances are the given lengths. The chain hangs from the
//! shoulders (stage 3 keeps them at the base's height); its soles are on the floor when the
//! base and the lengths agree, and [`Angulos::new`]'s `lugar` places it otherwise. Without
//! stage 3 every segment already meets its parent, and the chain is the fitted rest.

use std::collections::BTreeMap;

use garust::pga::Point;
use garust::Motor3;
use motoreel::Track;

use crate::ajuste::Ajuste;
use crate::cuerpo::{cuerpo_de, Variante};
use crate::error::ErrorPose;
use crate::postura::{Lado, Postura};

/// How the hands are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manos {
    Abiertas,
    /// Closed fists: they hold something.
    Cerradas,
}

/// The figure posed by joint angles: each segment's motor in the world.
#[derive(Clone, Debug)]
pub struct Angulos {
    ajuste: Ajuste,
    motores: BTreeMap<String, Motor3>,
    manos: Manos,
    lado: Option<Lado>,
}

fn aplica(m: &Motor3, p: [f64; 3]) -> [f64; 3] {
    let (x, y, z) = Point::new(p[0], p[1], p[2]).transform(m).to_euclidean();
    [x, y, z]
}

/// What [`cadena`] reads.
struct Contexto<'a> {
    ajuste: &'a Ajuste,
    padres: &'a BTreeMap<&'a str, Option<&'a str>>,
    giros: &'a BTreeMap<&'a str, Motor3>,
}

/// The motor of segment `seg` before `lugar`, its parent's first (memoised in `hechos`): the
/// parent's motor, then `seg`'s joint carried to where the parent's stretch puts it, turned by
/// its rotor about it: `G(padre) · T(e) · R · T(−j)`.
fn cadena(seg: &str, cx: &Contexto<'_>, hechos: &mut BTreeMap<String, Motor3>) -> Motor3 {
    if let Some(m) = hechos.get(seg) {
        return *m;
    }
    let reposo = cuerpo_de(cx.ajuste.base().variante())
        .junta_en_reposo(seg)
        .unwrap_or_else(|| panic!("a row of the embedded rig, or its parent: `{seg}`"));
    let j = cx.ajuste.al_mundo(seg, reposo);
    let (arriba, e) = match cx.padres.get(seg).copied().flatten() {
        Some(p) => (cadena(p, cx, hechos), cx.ajuste.al_mundo(p, reposo)),
        None => (Motor3::identity(), j),
    };
    let giro = cx.giros.get(seg).copied().unwrap_or_else(Motor3::identity);
    let m = arriba
        .compose(&Motor3::translator(e[0], e[1], e[2]))
        .compose(&giro)
        .compose(&Motor3::translator(-j[0], -j[1], -j[2]));
    hechos.insert(seg.to_string(), m);
    m
}

impl Angulos {
    /// The figure fitted by `ajuste`, each segment of `giros` turned by its rotor about its
    /// fitted joint, relative to its parent (the rotor's axes are the world's at the fitted rest
    /// pose), the whole placed by `lugar`. A segment not named keeps its parent's motion.
    ///
    /// # Errors
    /// [`ErrorPose::Segmento`] for a segment the rig does not have, [`ErrorPose::Repetido`] for
    /// one named twice, [`ErrorPose::SinPartes`] for a grip, [`ErrorPose::NoEsRotor`] for a motor
    /// that moves the origin by more than 1e-12 m (or is not finite).
    pub fn new(
        ajuste: Ajuste,
        giros: &[(&str, Motor3)],
        lugar: Motor3,
        manos: Manos,
        lado: Option<Lado>,
    ) -> Result<Angulos, ErrorPose> {
        let c = cuerpo_de(ajuste.base().variante());
        let mut giros_por: BTreeMap<&str, Motor3> = BTreeMap::new();
        for (seg, giro) in giros {
            let segmento = (*seg).to_string();
            if !c.filas.iter().any(|(s, _)| s == seg) {
                return Err(ErrorPose::Segmento { segmento });
            }
            if !c.con_partes.contains(*seg) {
                return Err(ErrorPose::SinPartes { segmento });
            }
            let o = aplica(giro, [0.0; 3]);
            if o.iter().any(|v| !v.is_finite()) || o[0].hypot(o[1]).hypot(o[2]) > 1e-12 {
                return Err(ErrorPose::NoEsRotor { segmento });
            }
            if giros_por.insert(seg, *giro).is_some() {
                return Err(ErrorPose::Repetido { segmento });
            }
        }
        let padres: BTreeMap<&str, Option<&str>> = c
            .filas
            .iter()
            .map(|(s, p)| (s.as_str(), p.as_deref()))
            .collect();
        let cx = Contexto {
            ajuste: &ajuste,
            padres: &padres,
            giros: &giros_por,
        };
        let mut hechos = BTreeMap::new();
        let motores = c
            .filas
            .iter()
            .map(|(seg, _)| (seg.clone(), lugar.compose(&cadena(seg, &cx, &mut hechos))))
            .collect();
        Ok(Angulos {
            ajuste,
            motores,
            manos,
            lado,
        })
    }

    /// Where the joint of segment `seg` is in this pose (m, world); `None` when the rig has no
    /// `seg`.
    #[must_use]
    pub fn articulacion(&self, seg: &str) -> Option<[f64; 3]> {
        let m = self.motores.get(seg)?;
        self.ajuste.junta(seg).map(|j| aplica(m, j))
    }
}

impl Postura for Angulos {
    fn pista(&self, seg: &str) -> Track {
        Track::hold(
            self.motores
                .get(seg)
                .copied()
                .unwrap_or_else(Motor3::identity),
        )
    }

    fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3] {
        self.ajuste.al_mundo(seg, p)
    }

    fn puno(&self, _seg: &str) -> bool {
        self.manos == Manos::Cerradas
    }

    fn lado(&self) -> Option<Lado> {
        self.lado
    }

    fn variante(&self) -> Variante {
        self.ajuste.base().variante()
    }
}
