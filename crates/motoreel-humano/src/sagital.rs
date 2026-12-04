//! The figure posed in the sagittal plane from a model's joints: a squat, a leg press
//! (SPEC-0023 §2.6; fbf's `humano_sagital`, its helpers as they were, the sign probe included).
//!
//! A model gives the hip, the knee and the ankle in the plane seen from the side, and the
//! trunk's lean. With the fit's lengths ([`Ajuste::medidas`], or those stages 1–2 give), the
//! drawn hip, knee and ankle are the model's points, and the shoulder is at
//! `cadera + L·(sin torso, cos torso)` (forward, up), `L = hypot(tronco, dz)`, `dz` the fitted
//! rest offset of the shoulder's joint ahead of the hip's. The arms reach a grip by two links,
//! the elbow down and back. A joint turns; nothing bends.
//!
//! A model point (forward, up) is the world's (z, y).
//!
//! [`Sagital::con_un_brazo`] re-poses one arm by two angles and names it the working side: the
//! curl, the pushdown (R-0025, SPEC-0025).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use garust::pga::Point;
use garust::{Motor3, Pga3};
use motoreel::Track;

use crate::ajuste::Ajuste;
use crate::error::ErrorPose;
use crate::postura::{Lado, Postura};

type V3 = [f64; 3];

/// A point of the sagittal plane (m): forward, up.
pub type P2 = (f64, f64);

/// What the arms do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Brazos {
    /// Both hands on a bar or on handles across the body at `en` (their axis), each `abre` m
    /// outside its shoulder, the elbows down and back.
    Agarre { en: P2, abre: f64 },
    /// Both arms straight, pointing along `hacia` (a direction in the plane).
    Rectos { hacia: P2 },
}

/// A pose in the sagittal plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseSagital {
    pub cadera: P2,
    pub rodilla: P2,
    pub tobillo: P2,
    /// The trunk's lean from the vertical (rad; forward positive).
    pub torso: f64,
    /// The head's and the neck's lean from the vertical (rad; forward positive).
    pub cabeza: f64,
    /// The foot's pitch from flat on the floor (rad; toes up positive).
    pub pie: f64,
    pub brazos: Brazos,
}

/// The figure in a [`PoseSagital`]: each segment's motor, on a fit.
#[derive(Clone, Debug)]
pub struct Sagital {
    motores: BTreeMap<String, Motor3>,
    ajuste: Ajuste,
    pelvis_encima: bool,
    /// The trunk's motor, which carries the shoulders (`con_un_brazo` re-poses an arm from it).
    tronco: Motor3,
    /// The working side, once `con_un_brazo` names one.
    lado: Option<Lado>,
}

fn aplica(m: &Motor3, p: V3) -> V3 {
    let (x, y, z) = Point::new(p[0], p[1], p[2]).transform(m).to_euclidean();
    [x, y, z]
}

/// A turn of `ang` rad about an axis through the origin, right-handed: the plane's blade and
/// the sign that makes it so (found once by turning a point: the kernel's own convention is
/// not this module's to assume).
fn giro(
    blade: usize,
    ang: f64,
    prueba: V3,
    positivo: fn(V3) -> f64,
    signo: &'static OnceLock<f64>,
) -> Motor3 {
    let s = *signo.get_or_init(|| {
        if positivo(aplica(&Motor3::rotor(0.5, Pga3::basis(blade)), prueba)) > 0.0 {
            1.0
        } else {
            -1.0
        }
    });
    Motor3::rotor(s * ang, Pga3::basis(blade))
}

/// A right-handed turn about +x through the origin: +y goes toward +z.
fn gira_x(ang: f64) -> Motor3 {
    static SIGNO: OnceLock<f64> = OnceLock::new();
    giro(0b0110, ang, [0.0, 1.0, 0.0], |p| p[2], &SIGNO)
}

/// A right-handed turn about +z: +x goes toward +y.
fn gira_z(ang: f64) -> Motor3 {
    static SIGNO: OnceLock<f64> = OnceLock::new();
    giro(0b0011, ang, [1.0, 0.0, 0.0], |p| p[1], &SIGNO)
}

fn traslada(p: V3) -> Motor3 {
    Motor3::translator(p[0], p[1], p[2])
}

/// The turn that takes a hanging limb (pointing down, −y) to the unit direction `d`: about z
/// to its lateral lean, then about x.
fn hacia(d: V3) -> Motor3 {
    let psi = d[0].clamp(-1.0, 1.0).asin();
    gira_x((-d[2]).atan2(-d[1])).compose(&gira_z(psi))
}

/// A segment's motor: its rest joint `de` goes to `a`, turned by `giro` about it.
fn motor(de: V3, a: V3, giro: &Motor3) -> Motor3 {
    traslada(a)
        .compose(giro)
        .compose(&traslada([-de[0], -de[1], -de[2]]))
}

fn unidad(v: V3) -> V3 {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

fn lejos(a: P2, b: P2) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// One arm's three motors from its link directions `du` (upper arm) and `df` (forearm), the
/// shoulder at `hombro` (SPEC-0025 §2.2). The fitted arm hangs vertically (its joints share x and
/// z), so `lu` and `lw` are true lengths.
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
    let codo = [
        hombro[0] + lu * du[0],
        hombro[1] + lu * du[1],
        hombro[2] + lu * du[2],
    ];
    let muneca = [
        codo[0] + lw * df[0],
        codo[1] + lw * df[1],
        codo[2] + lw * df[2],
    ];
    motores.insert(format!("upper_arm_{l}"), motor(hr, hombro, &hacia(du)));
    motores.insert(format!("forearm_{l}"), motor(er, codo, &hacia(df)));
    motores.insert(format!("hand_{l}"), motor(wr, muneca, &hacia(df)));
}

/// The pose's numbers finite, its joints apart, its straight arms with a direction.
fn valida(q: &PoseSagital) -> Result<(), ErrorPose> {
    let mut campos = vec![
        ("cadera", q.cadera.0),
        ("cadera", q.cadera.1),
        ("rodilla", q.rodilla.0),
        ("rodilla", q.rodilla.1),
        ("tobillo", q.tobillo.0),
        ("tobillo", q.tobillo.1),
        ("torso", q.torso),
        ("cabeza", q.cabeza),
        ("pie", q.pie),
    ];
    match q.brazos {
        Brazos::Agarre { en, abre } => {
            campos.extend([("agarre", en.0), ("agarre", en.1), ("abre", abre)])
        }
        Brazos::Rectos { hacia } => campos.extend([("hacia", hacia.0), ("hacia", hacia.1)]),
    }
    if let Some((campo, _)) = campos.into_iter().find(|(_, v)| !v.is_finite()) {
        return Err(ErrorPose::NoFinito { campo });
    }
    if lejos(q.cadera, q.rodilla) < 1e-3 {
        return Err(ErrorPose::Coinciden {
            de: "cadera",
            a: "rodilla",
        });
    }
    if lejos(q.rodilla, q.tobillo) < 1e-3 {
        return Err(ErrorPose::Coinciden {
            de: "rodilla",
            a: "tobillo",
        });
    }
    if matches!(q.brazos, Brazos::Rectos { hacia } if hacia.0 == 0.0 && hacia.1 == 0.0) {
        return Err(ErrorPose::SinDireccion);
    }
    Ok(())
}

impl Sagital {
    /// The figure fitted by `ajuste`, in pose `q`.
    ///
    /// # Errors
    /// Before any arithmetic: [`ErrorPose::NoFinito`] naming the field, [`ErrorPose::Coinciden`]
    /// for a hip, knee or ankle within 1 mm of the next, [`ErrorPose::SinDireccion`] for straight
    /// arms along zero. After the trunk: [`ErrorPose::Coinciden`] `{ de: "hombro", a: "agarre" }`
    /// for a grip within 1 mm of its shoulder.
    pub fn new(q: &PoseSagital, ajuste: Ajuste) -> Result<Sagital, ErrorPose> {
        valida(q)?;
        let a = ajuste;
        let j = |seg: &str| a.junta_requerida(seg);
        let m = a.largos();
        let (femur, tibia, torso, alto) = (m.muslo(), m.espinilla(), m.tronco(), m.tobillo());
        let mut motores = BTreeMap::new();
        // the angle in the plane of a direction (up, forward) from the vertical, forward positive
        let lean = |dy: f64, dz: f64| dz.atan2(dy);
        let en = |x: f64, p: P2| [x, p.1, p.0];
        // the trunk: about the hips' middle, its hip-to-shoulder line to the model's lean
        let (hombro_r, cadera_r) = (j("upper_arm_l"), j("thigh_l"));
        let pivote = [0.0, hombro_r[1] - torso, cadera_r[2]];
        let tronco = motor(
            pivote,
            en(0.0, q.cadera),
            &gira_x(q.torso - lean(torso, hombro_r[2] - cadera_r[2])),
        );
        for seg in ["pelvis", "torso"] {
            motores.insert(seg.to_string(), tronco);
        }
        // the neck and the head: about the neck's joint, carried by the trunk
        let cuello_r = j("neck");
        let cabeza = motor(cuello_r, aplica(&tronco, cuello_r), &gira_x(q.cabeza));
        for seg in ["neck", "head"] {
            motores.insert(seg.to_string(), cabeza);
        }
        for (lado, s) in [(Lado::Izquierdo, 1.0), (Lado::Derecho, -1.0)] {
            let l = lado.sufijo();
            let j = |seg: &str| j(&format!("{seg}_{l}"));
            // the leg: each segment's rest line (down, as fitted) to the model's
            let (cr, rr, tr) = (j("thigh"), j("shin"), j("foot"));
            let muslo = gira_x(
                lean(q.rodilla.1 - q.cadera.1, q.rodilla.0 - q.cadera.0)
                    - lean(-femur, rr[2] - cr[2]),
            );
            motores.insert(format!("thigh_{l}"), motor(cr, en(cr[0], q.cadera), &muslo));
            let espinilla = gira_x(
                lean(q.tobillo.1 - q.rodilla.1, q.tobillo.0 - q.rodilla.0)
                    - lean(-tibia, tr[2] - rr[2]),
            );
            motores.insert(
                format!("shin_{l}"),
                motor(rr, en(rr[0], q.rodilla), &espinilla),
            );
            motores.insert(
                format!("foot_{l}"),
                motor([tr[0], alto, tr[2]], en(tr[0], q.tobillo), &gira_x(-q.pie)),
            );
            // the arm: from the shoulder the trunk carries
            let (hr, er, gr) = (j("upper_arm"), j("forearm"), j("grip"));
            let hombro = aplica(&tronco, hr);
            let (lu, lf) = (hr[1] - er[1], er[1] - gr[1]);
            let (du, df) = match q.brazos {
                Brazos::Rectos { hacia: d } => {
                    let d = unidad([0.0, d.1, d.0]);
                    (d, d)
                }
                Brazos::Agarre { en: barra, abre } => {
                    // two links to the grip, the elbow toward down and back
                    let mano = [hombro[0] + s * abre, barra.1, barra.0];
                    let v = [
                        mano[0] - hombro[0],
                        mano[1] - hombro[1],
                        mano[2] - hombro[2],
                    ];
                    let d = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    if d < 1e-3 {
                        return Err(ErrorPose::Coinciden {
                            de: "hombro",
                            a: "agarre",
                        });
                    }
                    let d = d.clamp((lu - lf).abs() + 1e-3, lu + lf - 1e-3);
                    let u = unidad(v);
                    let along = (lu * lu - lf * lf + d * d) / (2.0 * d);
                    let fuera = (lu * lu - along * along).max(0.0).sqrt();
                    let polo = [0.0, -1.0, -0.5];
                    let k = polo[0] * u[0] + polo[1] * u[1] + polo[2] * u[2];
                    let w = unidad([polo[0] - k * u[0], polo[1] - k * u[1], polo[2] - k * u[2]]);
                    let codo = [
                        hombro[0] + along * u[0] + fuera * w[0],
                        hombro[1] + along * u[1] + fuera * w[1],
                        hombro[2] + along * u[2] + fuera * w[2],
                    ];
                    let mano = [
                        hombro[0] + d * u[0],
                        hombro[1] + d * u[1],
                        hombro[2] + d * u[2],
                    ];
                    (
                        unidad([
                            codo[0] - hombro[0],
                            codo[1] - hombro[1],
                            codo[2] - hombro[2],
                        ]),
                        unidad([mano[0] - codo[0], mano[1] - codo[1], mano[2] - codo[2]]),
                    )
                }
            };
            pon_brazo(&mut motores, &a, lado, hombro, du, df);
        }
        Ok(Sagital {
            motores,
            ajuste: a,
            pelvis_encima: false,
            tronco,
            lado: None,
        })
    }

    /// The same pose with the arm on side `lado` working: the upper arm `brazo` rad from hanging,
    /// the forearm `flexion` rad further, both forward positive, in the arm's own sagittal plane
    /// (its shoulder's, elbow's and wrist's joints share the shoulder's x). The other arm keeps
    /// what [`PoseSagital::brazos`] gave it (`Rectos { hacia: (0.0, -1.0) }` hangs it). The pose
    /// then names `lado` as its working side: that hand is drawn closed and the other open, and
    /// a lit limb group (an arm's or a leg's) lights on that side only.
    ///
    /// The drawn elbow is `shoulder + brazo_ajustado · (sin brazo, −cos brazo)` and the wrist lies
    /// on the forearm's line at [`Ajuste::codo_muneca`] from it (R-0025 AC2–AC4).
    ///
    /// Called again, the last call's side is the working one; an arm a call posed keeps that
    /// call's angles (SPEC-0025 §2.3).
    ///
    /// # Errors
    /// [`ErrorPose::NoFinito`] naming `brazo` or `flexion` when it is NaN or infinite, or naming
    /// `flexion` when `brazo + flexion` (the forearm's angle) overflows. Any other angle draws.
    pub fn con_un_brazo(
        mut self,
        lado: Lado,
        brazo: f64,
        flexion: f64,
    ) -> Result<Sagital, ErrorPose> {
        let antebrazo = brazo + flexion;
        for (campo, v) in [
            ("brazo", brazo),
            ("flexion", flexion),
            ("flexion", antebrazo),
        ] {
            if !v.is_finite() {
                return Err(ErrorPose::NoFinito { campo });
            }
        }
        let hr = self
            .ajuste
            .junta_requerida(&format!("upper_arm_{}", lado.sufijo()));
        let hombro = aplica(&self.tronco, hr);
        let du = [0.0, -brazo.cos(), brazo.sin()];
        let df = [0.0, -antebrazo.cos(), antebrazo.sin()];
        pon_brazo(&mut self.motores, &self.ajuste, lado, hombro, du, df);
        self.lado = Some(lado);
        Ok(self)
    }

    /// Where a point `p` of segment `seg`, as [`Postura::al_mundo`] gives it, is in this pose.
    #[must_use]
    pub fn posado(&self, seg: &str, p: [f64; 3]) -> [f64; 3] {
        self.motores.get(seg).map_or(p, |m| aplica(m, p))
    }

    /// The same pose with the skin's pelvis painted after the rest of the body
    /// ([`Postura::pelvis_encima`]).
    #[must_use]
    pub fn con_pelvis_encima(mut self) -> Sagital {
        self.pelvis_encima = true;
        self
    }

    /// Where the joint of segment `seg` (e.g. `thigh_l`: the hip) is in this pose (m, world);
    /// `None` when the rig has no `seg`.
    #[must_use]
    pub fn articulacion(&self, seg: &str) -> Option<[f64; 3]> {
        self.ajuste.junta(seg).map(|j| self.posado(seg, j))
    }

    /// The grip point of the hand on side `lado` in this pose (m, world).
    #[must_use]
    pub fn agarre(&self, lado: Lado) -> [f64; 3] {
        let l = lado.sufijo();
        let g = self.ajuste.junta_requerida(&format!("grip_{l}"));
        self.posado(&format!("hand_{l}"), g)
    }
}

impl Postura for Sagital {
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

    /// Every hand closed, or with a working side, only its own (`seg` ends in `_` + its suffix).
    fn puno(&self, seg: &str) -> bool {
        self.lado.is_none_or(|l| {
            seg.strip_suffix(l.sufijo())
                .is_some_and(|s| s.ends_with('_'))
        })
    }

    fn lado(&self) -> Option<Lado> {
        self.lado
    }

    fn pelvis_encima(&self) -> bool {
        self.pelvis_encima
    }
}
