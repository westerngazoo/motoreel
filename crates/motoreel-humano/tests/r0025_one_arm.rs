//! R-0025 / SPEC-0025: the one-arm sagittal pose. One module per row of SPEC-0025 §2.7.
//!
//! "Drawn" is what the pose returns (SPEC-0025 §2.6): the drawn shoulder, elbow and wrist are
//! `Sagital::articulacion` of `upper_arm_s`, `forearm_s` and `hand_s`. Motors are compared bit
//! for bit through `Postura::pista(seg).eval(0.0).to_matrix()`. World points are
//! `[x, up, forward]`, left is +x; a sagittal point is (forward, up).

mod common;

use std::f64::consts::{FRAC_PI_2, PI};
use std::fs;
use std::path::Path;

use common::neutro;
use garust::Motor3;
use motoreel::{
    Camera, Faceted, FrameSink, Layer, Light, Look, Mesh, Object, PpmSink, Scene, Shape,
};
use motoreel_humano::{
    figura_en, piel, Ajuste, Angulos, Base, Brazos, Capas, Carne, ErrorPose, Fondo, Grupo, Huesos,
    Lado, Manos, Medidas, PoseSagital, Postura, Ropa, Sagital, TramosBrazo, P2,
};

// ---------------------------------------------------------------------------------------------
// The 1.75 m body of the consumer's configuration (fitAI), from Winter's anthropometric table
// (D. A. Winter, *Biomechanics and Motor Control of Human Movement*, 4th ed., Table 4.1): each
// length a fraction of the body height H.
// ---------------------------------------------------------------------------------------------

/// The body height, m.
const H: f64 = 1.75;
/// The shoulder's joint (acromion) above the floor, × H.
const W_HOMBRO: f64 = 0.818;
/// Thigh (greater trochanter to knee: 0.530 − 0.285), × H.
const W_MUSLO: f64 = 0.245;
/// Shank (knee to ankle: 0.285 − 0.039), × H.
const W_ESPINILLA: f64 = 0.246;
/// The ankle's height above the floor, × H.
const W_TOBILLO: f64 = 0.039;
/// The trunk, as `Medidas` reads it (the vertical from the hip's joint to the shoulder's): what
/// makes `alto_hombro = tobillo + espinilla + muslo + tronco` hold, `0.818 − 0.530`, × H.
const W_TRONCO: f64 = W_HOMBRO - (W_TOBILLO + W_ESPINILLA + W_MUSLO);
/// Upper arm (shoulder to elbow), × H.
const W_BRAZO: f64 = 0.186;
/// Forearm (elbow to wrist), × H.
const W_ANTEBRAZO: f64 = 0.146;
/// Wrist to grip: the grip at the hand's centre of mass, 0.506 of the hand (0.108 H) from the
/// wrist, × H.
const W_MUNECA_AGARRE: f64 = 0.506 * 0.108;

/// The served upper arm `U` (fitAI's `upper_arm` length), m.
const U: f64 = W_BRAZO * H;
/// The served forearm `F` (fitAI's `forearm` length), m.
const F: f64 = W_ANTEBRAZO * H;

/// The tolerance of SPEC-0025 §2.6's exactness chain, m and rad.
const TOL: f64 = 1e-9;

const LADOS: [Lado; 2] = [Lado::Izquierdo, Lado::Derecho];

/// Both arms hanging: what fitAI's arm exercises leave the idle arm doing.
const COLGANDO: Brazos = Brazos::Rectos { hacia: (0.0, -1.0) };

/// Upper-arm angles across (−π, 2π), 0 included.
const BRAZOS: [f64; 9] = [-3.0, -1.0, 0.0, 0.6, FRAC_PI_2, 2.5, PI, 4.4, 6.2];
/// Elbow flexions across (−π, 2π), 0 included.
const CODOS: [f64; 7] = [-2.0, 0.0, 0.4, 1.7, 2.53, 3.6, 6.0];

/// The rig's suffix of a side (`Lado::sufijo` is crate-private).
fn suf(lado: Lado) -> &'static str {
    match lado {
        Lado::Izquierdo => "l",
        Lado::Derecho => "r",
    }
}

fn otro(lado: Lado) -> Lado {
    match lado {
        Lado::Izquierdo => Lado::Derecho,
        Lado::Derecho => Lado::Izquierdo,
    }
}

/// Stage 1 for the 1.75 m body: the shoulder at its height, the grip at `U + F + wrist→grip`.
fn base_175() -> Base {
    Base::new(W_HOMBRO * H, (W_BRAZO + W_ANTEBRAZO + W_MUNECA_AGARRE) * H)
        .expect("Winter's 1.75 m body is within 0.5x to 2x the asset's")
}

/// Stages 1–2–3 for the 1.75 m body: the consumer's configuration (SPEC-0025 §2.7). Stage 2's
/// upper arm is the served `U`, its elbow-to-grip `F + wrist→grip`.
fn ajuste_175() -> Ajuste {
    let base = base_175();
    let tramos = TramosBrazo::new(&base, U, (W_ANTEBRAZO + W_MUNECA_AGARRE) * H)
        .expect("Winter's arm is within bounds");
    let medidas = Medidas::new(W_MUSLO * H, W_ESPINILLA * H, W_TRONCO * H, W_TOBILLO * H)
        .expect("Winter's legs and trunk are within bounds");
    Ajuste::new(base, Some(tramos), Some(medidas))
}

/// The fits under test (SPEC-0025 §2.7): the identity; stages 1–2 on another body, the upper arm
/// 10 % longer and the elbow-to-grip 5 % shorter than stage 1 gives; stages 1–2–3 at 1.75 m.
fn ajustes() -> Vec<(&'static str, Ajuste)> {
    let base = Base::new(1.45, 0.65).expect("a base");
    let de = TramosBrazo::de(&base);
    let tramos =
        TramosBrazo::new(&base, 1.10 * de.brazo(), 0.95 * de.antebrazo()).expect("in bounds");
    vec![
        ("identity", Ajuste::new(Base::del_cuerpo(), None, None)),
        ("stages 1-2", Ajuste::new(base, Some(tramos), None)),
        ("stages 1-2-3", ajuste_175()),
    ]
}

/// A standing pose, the trunk leaning `torso` rad, the arms hanging.
fn de_pie(torso: f64) -> PoseSagital {
    PoseSagital {
        cadera: (0.0, 0.93),
        rodilla: (0.01, 0.50),
        tobillo: (0.0, 0.07),
        torso,
        cabeza: 0.0,
        pie: 0.0,
        brazos: COLGANDO,
    }
}

fn junta(a: &Ajuste, seg: &str) -> [f64; 3] {
    a.junta(seg)
        .unwrap_or_else(|| panic!("the rig has `{seg}`"))
}

fn art(s: &Sagital, seg: &str) -> [f64; 3] {
    s.articulacion(seg)
        .unwrap_or_else(|| panic!("the rig has `{seg}`"))
}

fn resta(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn norma(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn cerca(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() <= tol)
}

/// A segment's motor at t = 0, as the bits of its matrix.
fn motor_bits(p: &dyn Postura, seg: &str) -> Vec<u64> {
    p.pista(seg)
        .eval(0.0)
        .to_matrix()
        .iter()
        .flatten()
        .map(|x| x.to_bits())
        .collect()
}

/// Every segment of the embedded rig.
fn segmentos() -> Vec<String> {
    let tsv = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/joints.tsv"))
        .expect("joints.tsv");
    motoreel::rig::joints(&tsv)
        .expect("the rig")
        .into_iter()
        .map(|j| j.segment)
        .collect()
}

/// The three segments of the arm on side `lado`.
fn brazo_de(lado: Lado) -> [String; 3] {
    let l = suf(lado);
    [
        format!("upper_arm_{l}"),
        format!("forearm_{l}"),
        format!("hand_{l}"),
    ]
}

/// A one-arm pose on `ajuste` from `q`.
fn un_brazo(q: &PoseSagital, ajuste: Ajuste, lado: Lado, brazo: f64, flexion: f64) -> Sagital {
    Sagital::new(q, ajuste)
        .expect("a valid pose")
        .con_un_brazo(lado, brazo, flexion)
        .expect("finite angles draw")
}

// Neutral looks of the figure. They are R-0023's `ropa()`/`carne()` written again: those are
// private to `r0023_human_figure.rs`, and this run of the qa agent adds one file only; moving
// both into `common` is the follow-up that removes the copy.

fn ropa() -> Ropa {
    Ropa {
        piel: neutro(100, 150, 200, Layer::Skin),
        short: neutro(40, 50, 90, Layer::Skin),
        tenis: neutro(230, 230, 230, Layer::Skin),
        tinta: neutro(10, 10, 20, Layer::Skin),
        hueso_rayos: neutro(220, 240, 250, Layer::Inner),
    }
}

fn carne() -> Carne {
    Carne {
        musculo: neutro(190, 80, 80, Layer::Skin),
        sombra: neutro(120, 40, 50, Layer::Skin),
        carga: neutro(250, 140, 30, Layer::Skin),
        hueso: neutro(160, 170, 200, Layer::Skin),
        neutro: neutro(150, 155, 170, Layer::Skin),
    }
}

/// The lit meshes of `p` with group `g` lit to 1 over the muscles: each mesh's posed vertices'
/// mean x (its side: left is +x).
fn encendidas(p: &dyn Postura, g: Grupo) -> Vec<f64> {
    let c = carne();
    let lit = c.musculo.mix(&c.carga, 1.0);
    figura_en(&ropa(), &c, p, Capas::MUSCULO.con(g, 1.0), Vec::new())
        .expect("draws")
        .iter()
        .filter_map(|o| match &o.shape {
            Shape::Mesh(m) if m.materials() == [lit] => {
                let motor = o.track.eval(0.0);
                let xs: Vec<f64> = m
                    .vertices()
                    .iter()
                    .map(|v| v.transform(&motor).to_euclidean().0)
                    .collect();
                Some(xs.iter().sum::<f64>() / xs.len() as f64)
            }
            _ => None,
        })
        .collect()
}

/// The skin's mesh of the hand of segment `seg` as `p` draws it (exactly one is drawn).
fn mano(p: &dyn Postura, seg: &str) -> Mesh {
    let mut manos: Vec<Mesh> = piel(&ropa(), p, false)
        .expect("the skin")
        .into_iter()
        .filter(|(s, _, _)| s == seg)
        .map(|(_, m, _)| m)
        .collect();
    assert_eq!(manos.len(), 1, "one skin part for `{seg}`");
    manos.remove(0)
}

/// The fist and the open hand of `seg` on fit `a`, from `Angulos` (the hands' vertices are the
/// fit's, `Ajuste::al_mundo`, whatever the pose).
fn puno_y_abierta(a: Ajuste, seg: &str) -> (Mesh, Mesh) {
    let pose = |manos| Angulos::new(a, &[], Motor3::identity(), manos, None).expect("rest");
    (
        mano(&pose(Manos::Cerradas), seg),
        mano(&pose(Manos::Abiertas), seg),
    )
}

// ---------------------------------------------------------------------------------------------
// fitAI's served frames, synthetic (R-0025 §2's formulas, written here, not fitAI's code).
// ---------------------------------------------------------------------------------------------

/// One frame fitAI serves for one arm: the angles (rad, converted from its degrees) and the
/// points, (forward, up).
#[derive(Clone, Copy, Debug)]
struct Servido {
    a: f64,
    phi: f64,
    hombro: P2,
    codo: P2,
    muneca: P2,
}

/// The served shoulder: fixed, a little ahead of the origin, at Winter's shoulder height.
const HOMBRO_SERVIDO: P2 = (0.04, W_HOMBRO * H);

fn servido(a: f64, phi: f64) -> Servido {
    let s = HOMBRO_SERVIDO;
    let codo = (s.0 + U * a.sin(), s.1 - U * a.cos());
    let muneca = (codo.0 + F * (a + phi).sin(), codo.1 - F * (a + phi).cos());
    Servido {
        a,
        phi,
        hombro: s,
        codo,
        muneca,
    }
}

/// `n + 1` frames with the upper arm at `a_grados` and the elbow from `de` to `a` degrees.
fn barrido(a_grados: f64, de: f64, hasta: f64, n: u32) -> Vec<Servido> {
    (0..=n)
        .map(|k| {
            let phi = de + (hasta - de) * f64::from(k) / f64::from(n);
            servido(a_grados.to_radians(), phi.to_radians())
        })
        .collect()
}

/// A curl (a = 0, φ 0° → 145°) and a pushdown (a = 0, φ 100° → 0°): SPEC-0025 §2.7, AC3.
fn sweep() -> Vec<Servido> {
    let mut frames = barrido(0.0, 0.0, 145.0, 29);
    frames.extend(barrido(0.0, 100.0, 0.0, 20));
    frames
}

/// The standing pose on `ajuste` whose drawn shoulder on side `lado` is the served one: knee and
/// ankle under the hip, the trunk upright; built once, then hip, knee and ankle shifted by the
/// drawn shoulder's miss (the shoulder rides the hip rigidly at a fixed lean).
fn de_pie_en_hombro(ajuste: Ajuste, lado: Lado) -> PoseSagital {
    let m = ajuste
        .medidas()
        .unwrap_or_else(|| Medidas::de(&ajuste.base()));
    let tobillo = m.tobillo();
    let rodilla = tobillo + m.espinilla();
    let cadera = rodilla + m.muslo();
    let tanteo = PoseSagital {
        cadera: (0.0, cadera),
        rodilla: (0.0, rodilla),
        tobillo: (0.0, tobillo),
        torso: 0.0,
        cabeza: 0.0,
        pie: 0.0,
        brazos: COLGANDO,
    };
    let s = Sagital::new(&tanteo, ajuste).expect("standing");
    let h = art(&s, &format!("upper_arm_{}", suf(lado)));
    let (df, du) = (HOMBRO_SERVIDO.0 - h[2], HOMBRO_SERVIDO.1 - h[1]);
    let mueve = |p: P2| (p.0 + df, p.1 + du);
    PoseSagital {
        cadera: mueve(tanteo.cadera),
        rodilla: mueve(tanteo.rodilla),
        tobillo: mueve(tanteo.tobillo),
        ..tanteo
    }
}

/// The (forward, up) of a world point.
fn plano(p: [f64; 3]) -> P2 {
    (p[2], p[1])
}

fn lejos(a: P2, b: P2) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

mod ac1 {
    use super::*;

    /// A pose built by `Sagital::new` alone names no working side and closes both hands, as
    /// every `Sagital` did before R-0025; a limb group lights on both sides.
    #[test]
    fn a_new_pose_has_no_working_side_and_both_hands_closed() {
        for (nombre, a) in ajustes() {
            let s = Sagital::new(&de_pie(0.0), a).expect("a valid pose");
            assert_eq!(s.lado(), None, "{nombre}");
            for seg in ["hand_l", "hand_r"] {
                assert!(s.puno(seg), "{nombre}: {seg} closed");
                assert!(
                    mano(&s, seg) == puno_y_abierta(a, seg).0,
                    "{nombre}: {seg} drawn as a fist"
                );
            }
            assert_eq!(encendidas(&s, Grupo::Biceps).len(), 2, "{nombre}");
        }
    }

    /// `con_pelvis_encima` and `con_un_brazo` compose in either order (SPEC-0025 §2.1).
    #[test]
    fn the_pelvis_on_top_composes_in_either_order() {
        let a = ajuste_175();
        let q = de_pie(0.1);
        let antes = Sagital::new(&q, a)
            .expect("valid")
            .con_pelvis_encima()
            .con_un_brazo(Lado::Derecho, 0.4, 1.1)
            .expect("finite");
        let despues = Sagital::new(&q, a)
            .expect("valid")
            .con_un_brazo(Lado::Derecho, 0.4, 1.1)
            .expect("finite")
            .con_pelvis_encima();
        for s in [&antes, &despues] {
            assert!(s.pelvis_encima());
            assert_eq!(s.lado(), Some(Lado::Derecho));
        }
        for seg in segmentos() {
            assert_eq!(
                motor_bits(&antes, &seg),
                motor_bits(&despues, &seg),
                "{seg}"
            );
        }
    }
}

mod vertical {
    use super::*;

    /// The arm hangs vertically in every fit: its three joints share x and z bit for bit, so
    /// `lu` and `lw` (differences of y) are true lengths (SPEC-0025 §2.2).
    #[test]
    fn the_arms_joints_share_x_and_z_in_every_fit() {
        for (nombre, a) in ajustes() {
            for lado in LADOS {
                let [h, e, w] = brazo_de(lado).map(|s| junta(&a, &s));
                for (j, seg) in [(e, "forearm"), (w, "hand")] {
                    assert_eq!(
                        (j[0].to_bits(), j[2].to_bits()),
                        (h[0].to_bits(), h[2].to_bits()),
                        "{nombre} {lado:?}: {seg} {j:?} against the shoulder {h:?}"
                    );
                }
            }
        }
    }
}

mod ac2 {
    use super::*;

    /// Both sides × the three fits × angles across (−π, 2π) × an upright and a leaning trunk:
    /// the shoulder where the trunk carries it; the elbow at `shoulder + lu·(sin a, −cos a)`; the
    /// links join; the forearm along `(sin(a + φ), −cos(a + φ))`; the three joints at one x.
    #[test]
    fn the_working_arm_follows_its_two_angles() {
        for (nombre, a) in ajustes() {
            for torso in [0.0, 0.25] {
                let q = de_pie(torso);
                for lado in LADOS {
                    let [sh, se, sw] = brazo_de(lado);
                    let (jh, je, jw) = (junta(&a, &sh), junta(&a, &se), junta(&a, &sw));
                    let (lu, lw) = (jh[1] - je[1], je[1] - jw[1]);
                    for brazo in BRAZOS {
                        for codo in CODOS {
                            let s = un_brazo(&q, a, lado, brazo, codo);
                            let ctx = format!(
                                "{nombre}, torso {torso}, {lado:?}, brazo {brazo}, codo {codo}"
                            );
                            let (h, e, w) = (art(&s, &sh), art(&s, &se), art(&s, &sw));
                            // the shoulder: where the trunk carries it, as `new` places it
                            let llevado = s.posado("torso", jh);
                            assert!(cerca(h, llevado, TOL), "{ctx}: shoulder {h:?} {llevado:?}");
                            // the elbow on its angle
                            let esperado = [h[0], h[1] - lu * brazo.cos(), h[2] + lu * brazo.sin()];
                            assert!(cerca(e, esperado, TOL), "{ctx}: elbow {e:?} {esperado:?}");
                            // the links join: each segment carries its far end onto the next joint
                            let fin_brazo = s.posado(&sh, je);
                            assert!(cerca(fin_brazo, e, TOL), "{ctx}: {fin_brazo:?} {e:?}");
                            let fin_antebrazo = s.posado(&se, jw);
                            assert!(
                                cerca(fin_antebrazo, w, TOL),
                                "{ctx}: {fin_antebrazo:?} {w:?}"
                            );
                            // the forearm's axis
                            let d = resta(w, e).map(|x| x / lw);
                            let c = brazo + codo;
                            let df = [0.0, -c.cos(), c.sin()];
                            assert!(cerca(d, df, TOL), "{ctx}: forearm {d:?} against {df:?}");
                            // the hand turns with the forearm, so the grip keeps the asset's
                            // offset from the forearm's axis (a joint is its own motor's fixed
                            // point: only a point off the joint sees the hand's turn)
                            let jg = junta(&a, &format!("grip_{}", suf(lado)));
                            let (en_mano, en_antebrazo) = (s.posado(&sw, jg), s.posado(&se, jg));
                            assert!(
                                cerca(en_mano, en_antebrazo, TOL),
                                "{ctx}: grip {en_mano:?} against {en_antebrazo:?}"
                            );
                            // one sagittal plane: the shoulder's x
                            assert!(
                                (e[0] - h[0]).abs() <= TOL && (w[0] - h[0]).abs() <= TOL,
                                "{ctx}: x {} {} {}",
                                h[0],
                                e[0],
                                w[0]
                            );
                        }
                    }
                }
            }
        }
    }

    /// Hanging (`a = φ = 0`), the working arm is straight down from its shoulder: the elbow `lu`
    /// and the wrist `lu + lw` below it, nothing forward.
    #[test]
    fn zero_angles_hang_the_arm() {
        let a = ajuste_175();
        for lado in LADOS {
            let s = un_brazo(&de_pie(0.0), a, lado, 0.0, 0.0);
            let [sh, se, sw] = brazo_de(lado);
            let (jh, je, jw) = (junta(&a, &sh), junta(&a, &se), junta(&a, &sw));
            let h = art(&s, &sh);
            let e = [h[0], h[1] - (jh[1] - je[1]), h[2]];
            let w = [h[0], h[1] - (jh[1] - jw[1]), h[2]];
            assert!(cerca(art(&s, &se), e, TOL), "{lado:?}");
            assert!(cerca(art(&s, &sw), w, TOL), "{lado:?}");
        }
    }
}

mod ac3 {
    use super::*;

    /// A curl and a pushdown served by fitAI, on the consumer's fit with `TramosBrazo::brazo` the
    /// served upper arm: the drawn shoulder is the served one (the test's placement), and the drawn
    /// elbow is the served elbow to 1e-9 m in every frame (fitAI's contract keeps 1e-6).
    #[test]
    fn the_drawn_elbow_is_the_served_elbow_over_a_sweep() {
        let a = ajuste_175();
        assert_eq!(
            a.tramos().map(|t| t.brazo()),
            Some(U),
            "stage 2 is the served upper arm"
        );
        for lado in LADOS {
            let q = de_pie_en_hombro(a, lado);
            let [sh, se, _] = brazo_de(lado);
            for f in sweep() {
                let s = un_brazo(&q, a, lado, f.a, f.phi);
                let ctx = format!("{lado:?}, a {}, φ {}", f.a, f.phi);
                let h = plano(art(&s, &sh));
                assert!(lejos(h, f.hombro) <= TOL, "{ctx}: shoulder {h:?}");
                let e = plano(art(&s, &se));
                assert!(
                    lejos(e, f.codo) <= TOL,
                    "{ctx}: elbow {e:?} against {:?}",
                    f.codo
                );
            }
        }
    }
}

mod ac4 {
    use super::*;

    /// Over the same sweep: the drawn wrist lies on the served elbow→wrist ray (to 1e-9 rad),
    /// and its distance to the served wrist is `|codo_muneca − forearm|` (to 1e-9 m), in every
    /// frame.
    #[test]
    fn the_drawn_wrist_is_on_the_served_ray_at_the_stated_offset() {
        let a = ajuste_175();
        for lado in LADOS {
            let q = de_pie_en_hombro(a, lado);
            let [_, _, sw] = brazo_de(lado);
            let desvio = (a.codo_muneca(lado) - F).abs();
            for f in sweep() {
                let s = un_brazo(&q, a, lado, f.a, f.phi);
                let ctx = format!("{lado:?}, a {}, φ {}", f.a, f.phi);
                let w = plano(art(&s, &sw));
                // the angle between the served ray and the served elbow → drawn wrist
                let (r, d) = (
                    (f.muneca.0 - f.codo.0, f.muneca.1 - f.codo.1),
                    (w.0 - f.codo.0, w.1 - f.codo.1),
                );
                let ang = (r.0 * d.1 - r.1 * d.0).atan2(r.0 * d.0 + r.1 * d.1);
                assert!(ang.abs() <= TOL, "{ctx}: {ang} rad off the served ray");
                let lejos_servida = lejos(w, f.muneca);
                assert!(
                    (lejos_servida - desvio).abs() <= TOL,
                    "{ctx}: the wrist {lejos_servida} m from the served one, not {desvio}"
                );
            }
        }
    }

    /// `codo_muneca` is the drawn elbow→wrist distance, on both sides, in every fit and pose.
    #[test]
    fn codo_muneca_is_the_drawn_elbow_to_wrist_distance() {
        for (nombre, a) in ajustes() {
            for lado in LADOS {
                let [_, se, sw] = brazo_de(lado);
                for (brazo, codo) in [(0.0, 0.0), (0.0, 2.53), (-1.0, 0.4), (4.4, 6.0)] {
                    let s = un_brazo(&de_pie(0.25), a, lado, brazo, codo);
                    let d = norma(resta(art(&s, &sw), art(&s, &se)));
                    assert!(
                        (d - a.codo_muneca(lado)).abs() <= TOL,
                        "{nombre} {lado:?} ({brazo}, {codo}): drawn {d}, codo_muneca {}",
                        a.codo_muneca(lado)
                    );
                }
            }
        }
    }

    /// `codo_muneca` is the fitted elbow's y minus the wrist's, bit for bit (SPEC-0025 §2.5), on
    /// each side; the two sides agree (the asset's arms are mirror images); stage 3 leaves it.
    #[test]
    fn codo_muneca_is_the_fits_elbow_to_wrist_on_each_side() {
        for (nombre, a) in ajustes() {
            for lado in LADOS {
                let [_, se, sw] = brazo_de(lado);
                let esperado = junta(&a, &se)[1] - junta(&a, &sw)[1];
                assert_eq!(
                    a.codo_muneca(lado).to_bits(),
                    esperado.to_bits(),
                    "{nombre} {lado:?}"
                );
            }
            let (l, r) = (a.codo_muneca(Lado::Izquierdo), a.codo_muneca(Lado::Derecho));
            assert!((l - r).abs() <= 1e-12, "{nombre}: {l} {r}");
            let sin_tres = Ajuste::new(a.base(), a.tramos(), None);
            for lado in LADOS {
                assert_eq!(
                    a.codo_muneca(lado).to_bits(),
                    sin_tres.codo_muneca(lado).to_bits(),
                    "{nombre} {lado:?}: stage 3 does not change it"
                );
            }
        }
    }

    /// Stage 2 stretches the elbow-to-grip linearly, so the wrist keeps the asset's share of it
    /// (R-0025 §2: 0.2699 of 0.3828); for the 1.75 m body the offset to Winter's forearm is the
    /// ≈8 mm R-0025 §2 states, not zero and not the elbow-to-grip.
    #[test]
    fn the_wrist_keeps_the_assets_share_of_the_forearm() {
        let reposo = Ajuste::new(Base::del_cuerpo(), None, None);
        let parte = reposo.codo_muneca(Lado::Izquierdo)
            / (junta(&reposo, "forearm_l")[1] - junta(&reposo, "grip_l")[1]);
        assert!((parte - 0.2699 / 0.3828).abs() < 1e-3, "{parte}");
        let a = ajuste_175();
        let tramos = a.tramos().expect("stage 2");
        for lado in LADOS {
            let k = a.codo_muneca(lado) / tramos.antebrazo();
            assert!((k - parte).abs() <= 1e-12, "{lado:?}: {k} against {parte}");
            let desvio = (a.codo_muneca(lado) - F).abs();
            assert!((0.006..0.010).contains(&desvio), "{lado:?}: {desvio} m");
        }
    }
}

mod ac5 {
    use super::*;

    /// The idle arm's three motors are `Sagital::new`'s for the same `PoseSagital`, bit for bit,
    /// whatever the working arm does; so is every segment outside the working arm. The working
    /// arm's own motors do change.
    #[test]
    fn the_idle_arm_is_posed_as_new_poses_it() {
        for (nombre, a) in ajustes() {
            for brazos in [
                COLGANDO,
                Brazos::Rectos { hacia: (0.4, -1.0) },
                Brazos::Agarre {
                    en: (0.30, 1.00),
                    abre: 0.06,
                },
            ] {
                let q = PoseSagital {
                    brazos,
                    ..de_pie(0.1)
                };
                let nueva = Sagital::new(&q, a).expect("a valid pose");
                for lado in LADOS {
                    let trabaja = brazo_de(lado);
                    for (brazo, codo) in [(0.0, 2.0), (-0.7, 0.3), (1.9, 1.2)] {
                        let s = nueva
                            .clone()
                            .con_un_brazo(lado, brazo, codo)
                            .expect("finite");
                        let ctx = format!("{nombre} {brazos:?} {lado:?} ({brazo}, {codo})");
                        for seg in segmentos().iter().filter(|g| !trabaja.contains(*g)) {
                            assert_eq!(
                                motor_bits(&s, seg),
                                motor_bits(&nueva, seg),
                                "{ctx}: {seg}"
                            );
                        }
                        assert_ne!(
                            motor_bits(&s, &trabaja[1]),
                            motor_bits(&nueva, &trabaja[1]),
                            "{ctx}: the working forearm moved"
                        );
                    }
                }
            }
        }
    }
}

mod ac6 {
    use super::*;

    /// A lit arm group lights one mesh, on the working side; so does a leg group (SPEC-0025
    /// §2.4: legs included). A trunk group still lights across both sides.
    #[test]
    fn a_lit_limb_group_lights_the_working_side_only() {
        for (nombre, a) in ajustes() {
            for lado in LADOS {
                let s = un_brazo(&de_pie(0.0), a, lado, 0.3, 1.4);
                assert_eq!(s.lado(), Some(lado), "{nombre}");
                let signo = match lado {
                    Lado::Izquierdo => 1.0,
                    Lado::Derecho => -1.0,
                };
                for g in [Grupo::Biceps, Grupo::Cuadriceps] {
                    let xs = encendidas(&s, g);
                    assert_eq!(xs.len(), 1, "{nombre} {lado:?} {g:?}: {xs:?}");
                    assert!(
                        xs[0] * signo > 0.0,
                        "{nombre} {lado:?} {g:?}: lit at mean x {}",
                        xs[0]
                    );
                }
                assert_eq!(encendidas(&s, Grupo::Gluteo).len(), 2, "{nombre} {lado:?}");
            }
        }
    }
}

mod ac7 {
    use super::*;

    /// The working hand is closed, the other open: `puno` says so and `piel` draws one fist and
    /// one open hand.
    #[test]
    fn the_working_hand_is_closed_and_the_other_open() {
        for (nombre, a) in ajustes() {
            for lado in LADOS {
                let s = un_brazo(&de_pie(0.0), a, lado, 0.0, 1.2);
                let (mt, mo) = (
                    format!("hand_{}", suf(lado)),
                    format!("hand_{}", suf(otro(lado))),
                );
                assert!(s.puno(&mt), "{nombre} {lado:?}: the working hand closed");
                assert!(!s.puno(&mo), "{nombre} {lado:?}: the idle hand open");
                assert!(
                    mano(&s, &mt) == puno_y_abierta(a, &mt).0,
                    "{nombre} {lado:?}: {mt} drawn as a fist"
                );
                assert!(
                    mano(&s, &mo) == puno_y_abierta(a, &mo).1,
                    "{nombre} {lado:?}: {mo} drawn open"
                );
            }
        }
    }
}

mod ac8 {
    use super::*;

    fn pose() -> Sagital {
        Sagital::new(&de_pie(0.0), ajuste_175()).expect("a valid pose")
    }

    /// NaN and ±∞ for either angle: `NoFinito` naming it, on both sides.
    #[test]
    fn a_non_finite_angle_is_refused_naming_it() {
        for lado in LADOS {
            for malo in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert_eq!(
                    pose().con_un_brazo(lado, malo, 0.5).err(),
                    Some(ErrorPose::NoFinito { campo: "brazo" }),
                    "{lado:?} brazo {malo}"
                );
                assert_eq!(
                    pose().con_un_brazo(lado, 0.5, malo).err(),
                    Some(ErrorPose::NoFinito { campo: "flexion" }),
                    "{lado:?} flexion {malo}"
                );
                // both bad: refused, naming one of them (the spec does not order them)
                assert!(
                    matches!(
                        pose().con_un_brazo(lado, malo, malo).err(),
                        Some(ErrorPose::NoFinito {
                            campo: "brazo" | "flexion"
                        })
                    ),
                    "{lado:?} both {malo}"
                );
            }
        }
        assert!(ErrorPose::NoFinito { campo: "flexion" }
            .to_string()
            .contains("flexion"));
    }

    /// Two finite angles whose sum is not (the forearm's angle overflows): refused, naming the
    /// flexion, since the forearm's direction is what cannot be drawn (R-0025 AC8, owner
    /// 2026-12-03).
    #[test]
    fn an_overflowing_forearm_angle_is_refused() {
        for lado in LADOS {
            for (brazo, flexion) in [(f64::MAX, f64::MAX), (-f64::MAX, -f64::MAX)] {
                assert_eq!(
                    pose().con_un_brazo(lado, brazo, flexion).err(),
                    Some(ErrorPose::NoFinito { campo: "flexion" }),
                    "{lado:?} ({brazo}, {flexion})"
                );
            }
        }
    }

    /// Any finite angle draws, far outside the anatomical range too: the pose is built, its arm
    /// joints are finite, and the figure is drawn.
    #[test]
    fn any_finite_angle_draws() {
        for lado in LADOS {
            for (brazo, codo) in [(10.0, -3.0), (-10.0, 3.0), (1e6, -1e6), (-7.5, 12.0)] {
                let s = pose()
                    .con_un_brazo(lado, brazo, codo)
                    .unwrap_or_else(|e| panic!("{lado:?} ({brazo}, {codo}): {e}"));
                for seg in brazo_de(lado) {
                    assert!(
                        art(&s, &seg).iter().all(|x| x.is_finite()),
                        "{lado:?} ({brazo}, {codo}): {seg}"
                    );
                }
                figura_en(&ropa(), &carne(), &s, Capas::PIEL, Vec::new()).expect("draws");
            }
        }
    }
}

mod ac9 {
    use super::*;

    /// A curl frame on the consumer's fit, half out of its skin, the biceps lit, from a
    /// three-quarter view (R-0023's camera): one PPM, written under `CARGO_TARGET_TMPDIR`.
    fn cuadro(nombre: &str) -> Vec<u8> {
        let a = ajuste_175();
        let f = servido(0.0, 1.2);
        let p = un_brazo(
            &de_pie_en_hombro(a, Lado::Derecho),
            a,
            Lado::Derecho,
            f.a,
            f.phi,
        );
        let capas = Capas {
            piel: Some(0.5),
            musculo: 1.0,
            enciende: [Some((Grupo::Biceps, 1.0)), None, None],
            hueso: Huesos::Vistos,
            fondo: Fondo::Apaga,
        };
        let mut scene = Scene::new(1.0);
        let around = Motor3::from_unit_quaternion(0.96, 0.0, 0.28, 0.0);
        let down = Motor3::from_unit_quaternion(0.99, -0.14, 0.0, 0.0);
        scene.camera = Camera::orthographic(
            Motor3::translator(0.0, 0.95, 0.0)
                .compose(&around)
                .compose(&down)
                .compose(&Motor3::translator(0.0, 0.0, 5.0)),
        );
        let mut objetos = motoreel_humano::contornos(&ropa(), &p, capas.piel).expect("hulls");
        objetos.push(Object::edges(Vec::new()));
        objetos.extend(figura_en(&ropa(), &carne(), &p, capas, Vec::new()).expect("draws"));
        for o in objetos {
            scene.add(o);
        }
        let faceted = Faceted::new(3, 0.004).expect("valid");
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nombre);
        if dir.exists() {
            fs::remove_dir_all(&dir).expect("clean");
        }
        let mut sink = PpmSink::with_view(&dir, (90, 180), (1.2, 2.4)).expect("sink");
        sink.frame(
            0,
            &scene.eval_with(
                0.0,
                &Look {
                    finish: &faceted,
                    light: Light::new([-0.6, 0.6, 0.52]).expect("light"),
                    seed: 3,
                },
            ),
        )
        .expect("frame");
        fs::read(dir.join("frame_00000.ppm")).expect("read")
    }

    #[test]
    fn two_renders_and_four_threads_are_byte_identical() {
        let a = cuadro("r0025_twice_a");
        assert!(!a.is_empty());
        assert!(a == cuadro("r0025_twice_b"), "a second render differs");
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..4)
                .map(|i| s.spawn(move || cuadro(&format!("r0025_threads_{i}"))))
                .collect();
            for h in hs {
                assert!(h.join().expect("thread") == a, "a thread's render differs");
            }
        });
    }
}

mod ac10 {
    use super::*;

    /// `docs/human-figure.md` states the one-arm pose in §4 and the fitted elbow→wrist length.
    #[test]
    fn the_contract_names_the_one_arm_pose() {
        let doc = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/human-figure.md"),
        )
        .expect("docs/human-figure.md");
        let cuatro = doc
            .split("\n## 4.")
            .nth(1)
            .and_then(|resto| resto.split("\n## 5.").next())
            .expect("the contract has a §4 followed by a §5");
        assert!(
            cuatro.contains("con_un_brazo"),
            "§4 does not state `con_un_brazo`"
        );
        assert!(
            doc.contains("codo_muneca"),
            "the contract does not name `codo_muneca`"
        );
    }
}

mod twice {
    use super::*;

    /// The same side twice is one call with the last angles, bit for bit.
    #[test]
    fn the_same_side_twice_is_the_last_call() {
        let a = ajuste_175();
        let q = de_pie(0.0);
        for lado in LADOS {
            let dos = un_brazo(&q, a, lado, 0.3, 0.4)
                .con_un_brazo(lado, 1.1, 0.9)
                .expect("finite");
            let una = un_brazo(&q, a, lado, 1.1, 0.9);
            for seg in segmentos() {
                assert_eq!(motor_bits(&dos, &seg), motor_bits(&una, &seg), "{seg}");
            }
            assert_eq!(dos.lado(), Some(lado));
            for seg in ["hand_l", "hand_r"] {
                assert_eq!(dos.puno(seg), una.puno(seg), "{lado:?} {seg}");
            }
        }
    }

    /// The other side second: both arms posed, the first keeping its angles with its hand open and
    /// its groups unlit; the second side works.
    #[test]
    fn the_other_side_second_works_and_the_first_keeps_its_angles() {
        let a = ajuste_175();
        let q = de_pie(0.0);
        for primero in LADOS {
            let segundo = otro(primero);
            let s = un_brazo(&q, a, primero, 0.3, 0.4)
                .con_un_brazo(segundo, 1.1, 0.9)
                .expect("finite");
            let solo_primero = un_brazo(&q, a, primero, 0.3, 0.4);
            let solo_segundo = un_brazo(&q, a, segundo, 1.1, 0.9);
            for seg in brazo_de(primero) {
                assert_eq!(
                    motor_bits(&s, &seg),
                    motor_bits(&solo_primero, &seg),
                    "{primero:?} first: {seg} keeps its angles"
                );
            }
            for seg in brazo_de(segundo) {
                assert_eq!(
                    motor_bits(&s, &seg),
                    motor_bits(&solo_segundo, &seg),
                    "{segundo:?} second: {seg}"
                );
            }
            assert_eq!(s.lado(), Some(segundo));
            assert!(
                !s.puno(&format!("hand_{}", suf(primero))),
                "the first hand opens"
            );
            assert!(
                s.puno(&format!("hand_{}", suf(segundo))),
                "the second closes"
            );
            let xs = encendidas(&s, Grupo::Biceps);
            let signo = match segundo {
                Lado::Izquierdo => 1.0,
                Lado::Derecho => -1.0,
            };
            assert!(
                xs.len() == 1 && xs[0] * signo > 0.0,
                "{segundo:?}: the second side's biceps alone, {xs:?}"
            );
        }
    }
}
