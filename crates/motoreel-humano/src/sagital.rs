//! The figure posed in the sagittal plane from a model's joints: a squat, a leg press
//! (SPEC-0023 §2.6; fbf's `humano_sagital`, its helpers as they were, the sign probe included).
//!
//! A model gives the hip, the knee and the ankle in the plane seen from the side, and the
//! trunk's lean. With the fit's lengths ([`Ajuste::medidas`], or those stages 1–2 give), the
//! drawn hip, knee and ankle are the model's points, and the shoulder is at
//! `cadera + L·(sin torso, cos torso)` (forward, up), `L = hypot(tronco, dz)`, `dz` the fitted
//! rest offset of the shoulder's joint ahead of the hip's. The arms reach a grip by two links,
//! the elbow down and back ([`Brazos::Agarre`]), with the elbow under the grip seen from the
//! side ([`Brazos::AgarreCodoBajo`]), or toward a direction ([`Brazos::AgarreHacia`]). A joint
//! turns; nothing bends.
//!
//! A model point (forward, up) is the world's (z, y).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use garust::pga::Point;
use garust::twolink::{two_link_joint, TwoLinkError};
use garust::{Motor3, Pga3};
use motoreel::Track;

use crate::ajuste::Ajuste;
use crate::cuerpo::Variante;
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
    /// Both hands on a bar at `en`, each `abre` m outside its shoulder, **the elbow under the
    /// bar seen from the side**: at the grip's forward coordinate, the forearm in the frontal
    /// plane, the elbow out to its side and, of the two elbows that join the links, the one on
    /// the larger `s·x − y` side (`s` the side): "down" is that branch rule, not an absolute
    /// position (an overhead press).
    AgarreCodoBajo { en: P2, abre: f64 },
    /// Both hands on a bar at `en`, each `abre` m outside its shoulder, **the elbow on the side
    /// of the shoulder-to-grip line that `codo` names** (a direction in the plane: forward, up),
    /// e.g. up and back for a row's close. `codo = (−0.5, −1)` is [`Brazos::Agarre`]'s own rule.
    AgarreHacia { en: P2, abre: f64, codo: P2 },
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

/// The upper arm's and the forearm's directions from `hombro` to the grip `mano` with the elbow
/// at the grip's forward coordinate (z): in the plane z = the grip's, the upper arm reaches
/// `r = √(lu² − Δz²)` (shortened by the forward reach) from the shoulder's foot in that plane,
/// and `garust::twolink::two_link_joint` joins it to the forearm `lf` on the side the hint
/// `(s, −1)` names: of the two elbows, the one with the larger `s·x − y` (out to side `s` and
/// down). The caller has checked that the grip is 1 mm or more from the shoulder.
///
/// # Errors
/// [`ErrorPose::SinCodoBajo`] when no such elbow exists, checked before the call because
/// `two_link_joint` clamps instead: `Δz ≥ lu`; the grip within 1e-9 of the shoulder's foot, where
/// the elbow's place along the axis, `a = d/2 + (r² − lf²)/(2d)`, is ill-conditioned (it decides
/// only when `r ≈ lf`; otherwise `d < |r − lf|` also rejects it);
/// the circles apart (`d > r + lf` or `d < |r − lf|`; tangent is accepted); and when the hint names
/// no side (the grip straight along it: two elbows tie).
fn codo_bajo(hombro: V3, mano: V3, s: f64, lu: f64, lf: f64) -> Result<(V3, V3), ErrorPose> {
    let r2 = lu * lu - (mano[2] - hombro[2]).powi(2);
    let d = (mano[0] - hombro[0]).hypot(mano[1] - hombro[1]);
    if r2 <= 0.0 || d < 1e-9 {
        return Err(ErrorPose::SinCodoBajo);
    }
    let r = r2.sqrt();
    if d > r + lf || d < (r - lf).abs() {
        return Err(ErrorPose::SinCodoBajo);
    }
    let pie = [hombro[0], hombro[1], mano[2]];
    let codo = unir(pie, mano, r, lf, [s, -1.0, 0.0], ErrorPose::SinCodoBajo)?;
    Ok(tramos(hombro, codo, mano))
}

/// The upper arm's and the forearm's directions from `hombro` to the grip `mano` with the elbow
/// on the side of the line between them that `pista` (forward, up) names: by
/// `garust::twolink::two_link_joint` with the hint `(0, pista.1, pista.0)` normalized, so a tiny
/// direction is not lost to garust's absolute tolerance. The caller has checked that the grip is
/// 1 mm or more from the shoulder and that `pista` is not zero ([`valida`]).
///
/// # Errors
/// [`ErrorPose::SinCodoHacia`] when the links cannot join the grip, checked before the call
/// because `two_link_joint` clamps instead: farther than `lu + lf` or nearer than `|lu − lf|`
/// (both edges joined); and when `pista` names no side (along the line).
fn codo_hacia(hombro: V3, mano: V3, pista: P2, lu: f64, lf: f64) -> Result<(V3, V3), ErrorPose> {
    let d = (mano[0] - hombro[0])
        .hypot(mano[1] - hombro[1])
        .hypot(mano[2] - hombro[2]);
    if d > lu + lf || d < (lu - lf).abs() {
        return Err(ErrorPose::SinCodoHacia);
    }
    // by the larger component first, so a huge direction does not overflow `hypot` to ∞
    let m = pista.0.abs().max(pista.1.abs());
    let (x, y) = (pista.0 / m, pista.1 / m);
    let n = x.hypot(y);
    let hint = [0.0, y / n, x / n];
    let codo = unir(hombro, mano, lu, lf, hint, ErrorPose::SinCodoHacia)?;
    Ok(tramos(hombro, codo, mano))
}

/// `garust::twolink::two_link_joint`, its errors as `error` (the caller's: both mean no such
/// elbow, as the caller's own checks before the call do).
fn unir(
    raiz: V3,
    punta: V3,
    l1: f64,
    l2: f64,
    hint: V3,
    error: ErrorPose,
) -> Result<V3, ErrorPose> {
    two_link_joint(raiz, punta, l1, l2, hint).map_err(|e| match e {
        TwoLinkError::HintAlongAxis | TwoLinkError::BadLength => error,
    })
}

/// The upper arm's and the forearm's directions: from `hombro` to `codo`, and on to `mano`.
fn tramos(hombro: V3, codo: V3, mano: V3) -> (V3, V3) {
    (
        unidad([
            codo[0] - hombro[0],
            codo[1] - hombro[1],
            codo[2] - hombro[2],
        ]),
        unidad([mano[0] - codo[0], mano[1] - codo[1], mano[2] - codo[2]]),
    )
}

/// The pose's numbers finite, its joints apart, its straight arms and its elbow's direction not
/// zero.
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
        Brazos::Agarre { en, abre } | Brazos::AgarreCodoBajo { en, abre } => {
            campos.extend([("agarre", en.0), ("agarre", en.1), ("abre", abre)])
        }
        Brazos::AgarreHacia { en, abre, codo } => campos.extend([
            ("agarre", en.0),
            ("agarre", en.1),
            ("abre", abre),
            ("codo", codo.0),
            ("codo", codo.1),
        ]),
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
    if matches!(q.brazos, Brazos::Rectos { hacia: d } | Brazos::AgarreHacia { codo: d, .. }
        if d.0 == 0.0 && d.1 == 0.0)
    {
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
    /// arms along zero or [`Brazos::AgarreHacia`]'s `codo` zero (`NoFinito { campo: "codo" }`
    /// when it is not finite). After the trunk: [`ErrorPose::Coinciden`]
    /// `{ de: "hombro", a: "agarre" }` for a grip within 1 mm of its shoulder;
    /// [`ErrorPose::SinCodoBajo`] for [`Brazos::AgarreCodoBajo`] when no elbow under the grip
    /// joins the arm's two lengths; [`ErrorPose::SinCodoHacia`] for [`Brazos::AgarreHacia`] when
    /// the two links cannot join the grip or `codo` names no side of the shoulder-to-grip line.
    pub fn new(q: &PoseSagital, ajuste: Ajuste) -> Result<Sagital, ErrorPose> {
        valida(q)?;
        let a = ajuste;
        // every joint read here is one `Cuerpo::parse` requires
        let j = |seg: &str| {
            a.junta(seg)
                .unwrap_or_else(|| panic!("`Cuerpo::parse` requires `{seg}`"))
        };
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
        for (l, s) in [("l", 1.0), ("r", -1.0)] {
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
            let (hr, er, wr, gr) = (j("upper_arm"), j("forearm"), j("hand"), j("grip"));
            let hombro = aplica(&tronco, hr);
            let (lu, lf, lw) = (hr[1] - er[1], er[1] - gr[1], er[1] - wr[1]);
            // both grips: the hand `abre` out of its shoulder at the bar, 1 mm or more from it
            let mano = match q.brazos {
                Brazos::Agarre { en, abre }
                | Brazos::AgarreCodoBajo { en, abre }
                | Brazos::AgarreHacia { en, abre, .. } => {
                    let mano = [hombro[0] + s * abre, en.1, en.0];
                    if (mano[0] - hombro[0])
                        .hypot(mano[1] - hombro[1])
                        .hypot(mano[2] - hombro[2])
                        < 1e-3
                    {
                        return Err(ErrorPose::Coinciden {
                            de: "hombro",
                            a: "agarre",
                        });
                    }
                    mano
                }
                // straight arms reach no grip: unused
                Brazos::Rectos { .. } => hombro,
            };
            let (du, df) = match q.brazos {
                Brazos::Rectos { hacia: d } => {
                    let d = unidad([0.0, d.1, d.0]);
                    (d, d)
                }
                Brazos::AgarreCodoBajo { .. } => codo_bajo(hombro, mano, s, lu, lf)?,
                Brazos::AgarreHacia { codo, .. } => codo_hacia(hombro, mano, codo, lu, lf)?,
                Brazos::Agarre { .. } => {
                    // two links to the grip, the elbow toward down and back
                    let v = [
                        mano[0] - hombro[0],
                        mano[1] - hombro[1],
                        mano[2] - hombro[2],
                    ];
                    let d = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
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
                    tramos(hombro, codo, mano)
                }
            };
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
        Ok(Sagital {
            motores,
            ajuste: a,
            pelvis_encima: false,
        })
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
        let g = self
            .ajuste
            .junta(&format!("grip_{l}"))
            .unwrap_or_else(|| panic!("`Cuerpo::parse` requires `grip_{l}`"));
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

    fn puno(&self, _seg: &str) -> bool {
        true
    }

    fn lado(&self) -> Option<Lado> {
        None
    }

    fn pelvis_encima(&self) -> bool {
        self.pelvis_encima
    }

    fn variante(&self) -> Variante {
        self.ajuste.base().variante()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `codo_bajo`'s exact edges, on numbers a binary fraction holds: the forward reach equal to
    /// the upper arm is refused (the grip `lf` from the shoulder's foot, so no circle test would
    /// refuse it; `two_link_joint`'s `BadLength` would, at r = 0, so the explicit check is
    /// redundant and kept for clarity), the circles tangent are joined, a grip a hair (1e-10)
    /// from the shoulder's foot with `r = lf` is refused (only the `d < 1e-9` guard catches it),
    /// and a grip along the hint (two elbows tie) is refused rather than decided by rounding.
    #[test]
    fn codo_bajo_at_its_edges() {
        let (lu, lf) = (0.25, 0.5);
        assert_eq!(
            codo_bajo([0.0; 3], [0.3, 0.4, lu], 1.0, lu, lf),
            Err(ErrorPose::SinCodoBajo)
        );
        let (du, df) =
            codo_bajo([0.0; 3], [0.0, -(lu + lf), 0.0], 1.0, lu, lf).expect("tangent: joined");
        assert_eq!((du, df), ([0.0, -1.0, 0.0], [0.0, -1.0, 0.0]));
        assert_eq!(
            codo_bajo([0.0; 3], [0.375, -0.375, 0.0], 1.0, lu, lf),
            Err(ErrorPose::SinCodoBajo)
        );
        // r = √(0.625² − 0.5²) = 0.375 = lf: |r − lf| is 0, so only the guard refuses
        assert_eq!(
            codo_bajo([0.0; 3], [1e-10, 0.0, 0.5], 1.0, 0.625, 0.375),
            Err(ErrorPose::SinCodoBajo)
        );
    }

    /// `codo_hacia`'s exact edges, on numbers a binary fraction holds: the grip at `lu + lf` (the
    /// arm straight) and at `|lu − lf|` (folded flat) are joined, the elbow on the line; a hair
    /// past either is refused; a tiny direction (1e-13) and a huge one (`f64::MAX` in both) still
    /// name their side (normalized by the larger component, then by its length).
    #[test]
    fn codo_hacia_at_its_edges() {
        let (lu, lf) = (0.25, 0.5);
        let recto = codo_hacia([0.0; 3], [0.0, -(lu + lf), 0.0], (-1.0, 0.0), lu, lf);
        assert_eq!(recto, Ok(([0.0, -1.0, 0.0], [0.0, -1.0, 0.0])));
        let doblado = codo_hacia([0.0; 3], [0.0, -(lf - lu), 0.0], (-1.0, 0.0), lu, lf);
        assert_eq!(doblado, Ok(([0.0, 1.0, 0.0], [0.0, -1.0, 0.0])));
        for d in [lu + lf + 1e-9, lf - lu - 1e-9] {
            assert_eq!(
                codo_hacia([0.0; 3], [0.0, -d, 0.0], (-1.0, 0.0), lu, lf),
                Err(ErrorPose::SinCodoHacia)
            );
        }
        let (du, _) = codo_hacia([0.0; 3], [0.0, -0.5, 0.0], (1e-13, 0.0), lu, lf).expect("a side");
        assert!(du[2] > 0.0, "the elbow forward: {du:?}");
        let (du, _) =
            codo_hacia([0.0; 3], [0.0, -0.5, 0.0], (f64::MAX, f64::MAX), lu, lf).expect("a side");
        assert!(du[2] > 0.0, "a huge direction forward and up: {du:?}");
    }
}
