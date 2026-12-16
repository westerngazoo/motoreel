//! R-0023 / SPEC-0023: the human figure. One module per acceptance criterion.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use common::{bits, caja, fuera, hash, neutro, planos, referencia, sha256, volumen, xyz};
use garust::{Motor3, Pga3};
use motoreel::{
    Axes, Camera, Faceted, Layer, Light, Look, Material, Mesh, Obj, Object, PpmSink, Scene, Shape,
    Track,
};
use motoreel_humano::{
    contornos, cuerpo, figura_en, Ajuste, Angulos, Base, Brazos, Capas, Carne, Cuerpo, ErrorCuerpo,
    ErrorMedidas, ErrorPose, Fondo, Grupo, Huesos, Lado, Manos, Medidas, PoseSagital, Postura,
    Ropa, Sagital, TramosBrazo,
};

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

fn leer(nombre: &str) -> String {
    fs::read_to_string(assets().join(nombre)).unwrap_or_else(|e| panic!("{nombre}: {e}"))
}

fn capa(archivo: &str) -> Vec<(String, Mesh)> {
    Obj::parse(&leer(archivo), Axes::ZUp)
        .expect("parses")
        .meshes(|_| Some(neutro(0, 0, 0, Layer::Solid)))
        .expect("binds")
}

/// The neutral looks of rotorf-sico's exporter (the same literal colours).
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

/// The fbf fit: the inputs as fbf computes them, read as bits from the reference.
fn ajuste_fbf() -> Ajuste {
    let r: BTreeMap<String, f64> = referencia()
        .into_iter()
        .filter(|(k, _)| k == "entrada")
        .map(|(_, v)| (v[0].clone(), bits(&v[1])))
        .collect();
    let base = Base::new(r["base.alto_hombro"], r["base.hombro_agarre"]).expect("fbf's base");
    let medidas = Medidas::new(
        r["medidas.muslo"],
        r["medidas.espinilla"],
        r["medidas.tronco"],
        r["medidas.tobillo"],
    )
    .expect("fbf's lengths");
    Ajuste::new(base, None, Some(medidas))
}

/// The reference's poses: (name, depth) → the pose and whether its pelvis goes on top.
fn poses_fbf() -> Vec<(String, PoseSagital, bool)> {
    let r = referencia();
    let mut out = Vec::new();
    for nombre in ["sentadilla", "prensa"] {
        for k in ["0", "0.5", "1"] {
            let campo = |c: &str| {
                r.iter()
                    .find(|(key, v)| key == "pose" && v[0] == nombre && v[1] == k && v[2] == c)
                    .map(|(_, v)| v[3..].to_vec())
            };
            let p2 = |c: &str| {
                let v = campo(c).expect(c);
                (bits(&v[0]), bits(&v[1]))
            };
            let ang = campo("angulos").expect("angles");
            let brazos = match (campo("agarre"), campo("rectos")) {
                (Some(v), _) => Brazos::Agarre {
                    en: (bits(&v[0]), bits(&v[1])),
                    abre: bits(&v[2]),
                },
                (None, Some(v)) => Brazos::Rectos {
                    hacia: (bits(&v[0]), bits(&v[1])),
                },
                _ => panic!("arms"),
            };
            let pose = PoseSagital {
                cadera: p2("cadera"),
                rodilla: p2("rodilla"),
                tobillo: p2("tobillo"),
                torso: bits(&ang[0]),
                cabeza: bits(&ang[1]),
                pie: bits(&ang[2]),
                brazos,
            };
            out.push((
                format!("{nombre} {k}"),
                pose,
                campo("pelvis_encima").expect("pelvis")[0] == "true",
            ));
        }
    }
    out
}

fn sagital(pose: &PoseSagital, encima: bool) -> Sagital {
    let s = Sagital::new(pose, ajuste_fbf()).expect("a valid pose");
    if encima {
        s.con_pelvis_encima()
    } else {
        s
    }
}

fn cerca(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() <= tol)
}

mod ac1 {
    use super::*;

    /// The four files are the bytes the fbf reels were reviewed with (rotorf-sico, a807fee).
    #[test]
    fn the_asset_is_the_reviewed_bytes() {
        for (archivo, suma) in [
            (
                "skin.obj",
                "e7e8d2d47a35fb430ec3642f2b6cefd2acdbd2e4548c26d12dff10d267bd0fe2",
            ),
            (
                "muscle.obj",
                "0ff9b61a6d9ec9ec28fd8e9c0b6c67f3d751c4aeedafe693515ea292d4958f6c",
            ),
            (
                "bone.obj",
                "05dbe4fe23e3537fe7d825d2fdc13e97a9af22146844ae405c3be80db8b236e0",
            ),
            (
                "joints.tsv",
                "f0c81c8764e8de13a0216308dec81edbc68a5d80b9501508788c3f8bcef2ea4c",
            ),
        ] {
            let bytes = fs::read(assets().join(archivo)).expect(archivo);
            assert_eq!(sha256(&bytes), suma, "{archivo}");
        }
    }
}

mod ac2 {
    use super::*;

    #[test]
    fn every_asset_file_has_a_licence_row() {
        let licencias = leer("LICENSES.md");
        for archivo in ["skin.obj", "muscle.obj", "bone.obj", "joints.tsv"] {
            assert!(
                licencias
                    .lines()
                    .any(|l| l.starts_with(&format!("| `{archivo}` |"))),
                "{archivo} has no row"
            );
        }
        for debe in ["CC0", "MakeHuman", "MPFB", "GPL", "rotorf-sico"] {
            assert!(licencias.contains(debe), "LICENSES.md names {debe}");
        }
    }
}

mod ac3 {
    use super::*;

    fn segmentos() -> BTreeSet<String> {
        motoreel::rig::joints(&leer("joints.tsv"))
            .expect("the rig")
            .into_iter()
            .map(|j| j.segment)
            .collect()
    }

    /// Every muscle and bone rides a rig segment and lies, whole, 4 mm or more inside one skin
    /// part of its segment (a hand's bone inside both hands, open and closed).
    #[test]
    fn every_part_rides_a_segment_inside_its_skin() {
        let rig = segmentos();
        let pieles: Vec<(String, Mesh)> = capa("skin.obj")
            .into_iter()
            .filter(|(n, _)| !n.ends_with("_ink"))
            .collect();
        let mut cuenta = 0;
        for archivo in ["muscle.obj", "bone.obj"] {
            for (parte, malla) in capa(archivo) {
                let seg = motoreel::rig::segment(&parte);
                assert!(rig.contains(seg), "{parte} rides no segment");
                let hondos: Vec<f64> = pieles
                    .iter()
                    .filter(|(n, _)| motoreel::rig::segment(n) == seg)
                    .map(|(_, p)| {
                        malla
                            .vertices()
                            .iter()
                            .map(|v| fuera(p, xyz(v)))
                            .fold(f64::MIN, f64::max)
                    })
                    .collect();
                let peor = if seg.starts_with("hand_") {
                    hondos.iter().copied().fold(f64::MIN, f64::max)
                } else {
                    hondos.iter().copied().fold(f64::MAX, f64::min)
                };
                assert!(
                    !hondos.is_empty() && peor <= -0.004,
                    "{parte}: {:.1} mm",
                    -peor * 1000.0
                );
                cuenta += 1;
            }
        }
        assert!(cuenta > 100, "{cuenta}");
        // every skin part rides a segment too, and the grips are rows
        assert!(
            pieles
                .iter()
                .all(|(n, _)| rig.contains(motoreel::rig::segment(n)))
                && rig.contains("grip_l")
                && rig.contains("grip_r")
        );
    }

    #[test]
    fn every_part_is_wound_outward() {
        for archivo in ["skin.obj", "muscle.obj", "bone.obj"] {
            for (parte, malla) in capa(archivo) {
                let v = volumen(&malla);
                // an ink hull is reversed on purpose: it is wound inward
                if parte.ends_with("_ink") {
                    assert!(v < 0.0, "{parte}");
                } else {
                    assert!(v > 0.0, "{parte} is wound inward");
                }
            }
        }
    }

    #[test]
    fn each_hand_comes_open_and_closed() {
        let piel = capa("skin.obj");
        for l in ["l", "r"] {
            for forma in ["hand", "fist"] {
                assert!(
                    piel.iter().any(|(n, _)| *n == format!("hand_{l}.{forma}")),
                    "hand_{l}.{forma}"
                );
            }
        }
    }

    /// `Cuerpo::parse` rejects a broken body with a typed error, never a panic.
    #[test]
    fn a_rig_without_a_shoulder_is_an_error() {
        let (piel, musculo, hueso) = (leer("skin.obj"), leer("muscle.obj"), leer("bone.obj"));
        let sin_hombro: String = leer("joints.tsv")
            .lines()
            .filter(|l| !l.starts_with("upper_arm_l\t"))
            .map(|l| format!("{l}\n"))
            .collect();
        assert!(matches!(
            Cuerpo::parse(&piel, &musculo, &hueso, &sin_hombro),
            Err(ErrorCuerpo::FaltaJunta {
                segmento: "upper_arm_l"
            })
        ));
        let mala = format!("{}thigh_l\tpelvis\tx\t1\t0\n", leer("joints.tsv"));
        assert!(matches!(
            Cuerpo::parse(&piel, &musculo, &hueso, &mala),
            Err(ErrorCuerpo::Rig(_))
        ));
        assert!(matches!(
            Cuerpo::parse("o a\nf 1 2 3\n", &musculo, &hueso, &leer("joints.tsv")),
            Err(ErrorCuerpo::Obj {
                archivo: "skin.obj",
                ..
            })
        ));
        assert!(Cuerpo::parse(&piel, &musculo, &hueso, &leer("joints.tsv")).is_ok());
        assert_eq!(
            cuerpo().junta_en_reposo("upper_arm_l"),
            Cuerpo::parse(&piel, &musculo, &hueso, &leer("joints.tsv"))
                .expect("ok")
                .junta_en_reposo("upper_arm_l")
        );
        assert!(cuerpo().junta_en_reposo("tail").is_none());
    }
}

mod ac4 {
    use super::*;

    /// With the muscles on, a face plane separates every landmark bone from every muscle near it.
    #[test]
    fn a_plane_separates_each_landmark_from_each_muscle() {
        let nombres = motoreel::rig::first_materials(&leer("bone.obj"));
        // The head's landmarks (skull, jaw) touch the neck's muscle and no plane separates
        // them: they are ordered by batch instead (`the_head_is_ordered_by_batch`).
        let cuerpo_ = |n: &str| !matches!(motoreel::rig::segment(n), "neck" | "head");
        let vistos: Vec<(String, Mesh)> = capa("bone.obj")
            .into_iter()
            .filter(|(n, _)| cuerpo_(n) && nombres.get(n).is_some_and(|m| m == "inner_landmark"))
            .collect();
        let musculos: Vec<(String, Mesh)> = capa("muscle.obj")
            .into_iter()
            .filter(|(n, _)| cuerpo_(n))
            .collect();
        let separa = |una: &Mesh, otra: &Mesh| {
            planos(una).into_iter().any(|(a, n)| {
                otra.vertices().iter().map(xyz).all(|q| {
                    n[0] * (q[0] - a[0]) + n[1] * (q[1] - a[1]) + n[2] * (q[2] - a[2]) >= -1e-6
                })
            })
        };
        let mut pares = 0;
        assert!(vistos.len() >= 16);
        for (h, mh) in &vistos {
            let (lo, hi) = caja(mh);
            for (m, mm) in &musculos {
                let (l2, h2) = caja(mm);
                if (0..3).any(|k| hi[k] + 0.03 < l2[k] || h2[k] + 0.03 < lo[k]) {
                    continue;
                }
                assert!(
                    separa(mh, mm) || separa(mm, mh),
                    "no plane between {h} and {m}"
                );
                pares += 1;
            }
        }
        assert!(pares >= 20, "{pares}");
    }

    /// With the muscles on, the neck's muscle is a batch after the body and the head's two
    /// landmarks (skull, jaw) the last batch, after it: their order is the batches', not a plane's.
    #[test]
    fn the_head_is_ordered_by_batch() {
        let p = Angulos::new(
            Ajuste::new(Base::del_cuerpo(), None, None),
            &[],
            Motor3::identity(),
            Manos::Abiertas,
            None,
        )
        .expect("rest");
        let objs = figura_en(&ropa(), &carne(), &p, Capas::MUSCULO, Vec::new()).expect("draws");
        let cortes: Vec<usize> = objs
            .iter()
            .enumerate()
            .filter(|(_, o)| !matches!(o.shape, Shape::Mesh(_)))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(cortes.len(), 2, "the neck's batch and the head's");
        assert_eq!(
            (cortes[1] - cortes[0] - 1, objs.len() - cortes[1] - 1),
            (1, 2),
            "neck.neck; head.skull and head.jaw"
        );
        let es_malla = |o: &Object| matches!(o.shape, Shape::Mesh(_));
        assert!(objs[cortes[1] + 1..].iter().all(es_malla));
    }

    #[test]
    fn the_layers_stay_low_poly() {
        for archivo in ["skin.obj", "muscle.obj", "bone.obj"] {
            let triangulos: usize = capa(archivo).iter().map(|(_, m)| m.faces().len()).sum();
            assert!(triangulos <= 4000, "{archivo}: {triangulos}");
        }
    }

    /// Bound by their names, the muscles are glass (skin) and the bones inner.
    #[test]
    fn muscles_are_glass_and_bones_inner() {
        let rayos = figura_en(
            &ropa(),
            &carne(),
            &Angulos::new(
                Ajuste::new(Base::del_cuerpo(), None, None),
                &[],
                Motor3::identity(),
                Manos::Abiertas,
                None,
            )
            .expect("rest"),
            Capas::RAYOS,
            Vec::new(),
        )
        .expect("draws");
        let capas_de = |o: &Object| match &o.shape {
            Shape::Mesh(m) => m.materials().iter().map(|x| x.layer()).collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        let todas: Vec<Layer> = rayos.iter().flat_map(capas_de).collect();
        assert!(todas.contains(&Layer::Inner) && todas.contains(&Layer::Skin));
    }
}

mod ac5 {
    use super::*;

    /// Each stage puts the joints at the lengths it was given.
    #[test]
    fn the_fit_puts_the_joints_at_the_lengths() {
        let base = Base::new(1.50, 0.62).expect("a base");
        let a = Ajuste::new(base, None, None);
        let j = |a: &Ajuste, s: &str| a.junta(s).expect(s);
        assert!((j(&a, "upper_arm_l")[1] - 1.50).abs() < 1e-12);
        assert!((j(&a, "upper_arm_l")[1] - j(&a, "grip_l")[1] - 0.62).abs() < 1e-12);
        // stage 3 stretches each segment about its own joint: the posed chain meets at the lengths
        let m = Medidas::new(0.46, 0.41, 0.52, 0.07).expect("lengths");
        let a = Ajuste::new(base, None, Some(m));
        let p = Angulos::new(a, &[], Motor3::identity(), Manos::Abiertas, None).expect("rest");
        let w = |s: &str| p.articulacion(s).expect(s);
        for l in ["l", "r"] {
            let w = |s: &str| w(&format!("{s}_{l}"));
            assert!((w("thigh")[1] - w("shin")[1] - 0.46).abs() < 1e-12, "{l}");
            assert!((w("shin")[1] - w("foot")[1] - 0.41).abs() < 1e-12, "{l}");
            assert!(
                (w("upper_arm")[1] - w("thigh")[1] - 0.52).abs() < 1e-12,
                "{l}"
            );
        }
        // the shoulders stay at the base's height; the ankle is `tobillo` above the sole
        assert!((w("upper_arm_l")[1] - 1.50).abs() < 1e-12);
        assert!((j(&a, "foot_l")[1] - 0.07).abs() < 1e-12);
        assert_eq!(
            (m.muslo(), m.espinilla(), m.tronco(), m.tobillo()),
            (0.46, 0.41, 0.52, 0.07)
        );
    }

    #[test]
    fn the_arm_in_two_puts_the_elbow_and_the_grip_at_their_lengths() {
        let base = Base::new(1.45, 0.65).expect("a base");
        let t = TramosBrazo::new(&base, 0.30, 0.36).expect("two lengths");
        let a = Ajuste::new(base, Some(t), None);
        for l in ["l", "r"] {
            let (h, e, g) = (
                a.junta(&format!("upper_arm_{l}")).expect("h"),
                a.junta(&format!("forearm_{l}")).expect("e"),
                a.junta(&format!("grip_{l}")).expect("g"),
            );
            assert!(
                (h[1] - e[1] - 0.30).abs() < 1e-12 && (e[1] - g[1] - 0.36).abs() < 1e-12,
                "{l}: {h:?} {e:?} {g:?}"
            );
        }
        // the hand moves with the forearm's end
        let sin = Ajuste::new(base, None, None);
        assert!(a.junta("hand_l").expect("w")[1] != sin.junta("hand_l").expect("w")[1]);
    }

    #[test]
    fn bad_lengths_are_typed_errors_naming_the_field() {
        assert!(matches!(
            Base::new(f64::NAN, 0.6),
            Err(ErrorMedidas::NoFinito {
                campo: "alto_hombro",
                ..
            })
        ));
        assert!(matches!(
            Base::new(1.4, -0.6),
            Err(ErrorMedidas::NoPositivo {
                campo: "hombro_agarre",
                ..
            })
        ));
        assert!(matches!(
            Medidas::new(0.4, 5.0, 0.5, 0.07),
            Err(ErrorMedidas::FueraDeRango {
                campo: "espinilla",
                ..
            })
        ));
        assert!(matches!(
            Medidas::new(0.4, 0.4, 0.5, 0.0),
            Err(ErrorMedidas::NoPositivo {
                campo: "tobillo",
                ..
            })
        ));
        let base = Base::del_cuerpo();
        assert!(matches!(
            TramosBrazo::new(&base, 0.01, 0.3),
            Err(ErrorMedidas::FueraDeRango { campo: "brazo", .. })
        ));
        assert!(matches!(
            TramosBrazo::new(&base, 0.3, f64::INFINITY),
            Err(ErrorMedidas::NoFinito {
                campo: "antebrazo",
                ..
            })
        ));
        assert!(ErrorMedidas::NoPositivo {
            campo: "tobillo",
            valor: 0.0
        }
        .to_string()
        .contains("tobillo"));
    }

    /// The asset's own lengths are the identity, up to rounding.
    #[test]
    fn the_assets_own_lengths_are_the_identity() {
        let base = Base::del_cuerpo();
        let todo = Ajuste::new(base, Some(TramosBrazo::de(&base)), Some(Medidas::de(&base)));
        let nada = Ajuste::new(base, None, None);
        for seg in [
            "pelvis",
            "torso",
            "neck",
            "head",
            "upper_arm_l",
            "forearm_r",
            "hand_l",
            "grip_r",
            "thigh_l",
            "shin_r",
            "foot_l",
        ] {
            let (a, b) = (todo.junta(seg).expect(seg), nada.junta(seg).expect(seg));
            assert!(cerca(a, b, 1e-15 * 4.0), "{seg}: {a:?} {b:?}");
        }
        // and stage 1's identity is the asset turned into the world, shoulders at z = 0
        let h = cuerpo().junta_en_reposo("upper_arm_l").expect("shoulder");
        let w = nada.junta("upper_arm_l").expect("shoulder");
        assert!(cerca(w, [-h[2], h[1], 0.0], 1e-15));
    }
}

mod ac6 {
    use super::*;

    /// A standing pose with the arms reaching `en`, each hand `abre` out of its shoulder, the
    /// elbow under the grip (`AgarreCodoBajo`).
    fn codo_bajo(en: (f64, f64), abre: f64) -> PoseSagital {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        PoseSagital {
            brazos: Brazos::AgarreCodoBajo { en, abre },
            ..q
        }
    }

    /// The fbf fit with the arm split as Winter's model splits it (0.52 of shoulder to grip in
    /// the upper arm): a press model's elbow under the bar needs an upper arm as long as that.
    fn ajuste_press() -> Ajuste {
        let a = ajuste_fbf();
        let base = a.base();
        let brazo = 0.52 * base.hombro_agarre();
        let tramos =
            TramosBrazo::new(&base, brazo, base.hombro_agarre() - brazo).expect("the split");
        Ajuste::new(base, Some(tramos), a.medidas())
    }

    /// An overhead press's grips, seen from the side: 12 cm in front of the shoulder at its
    /// height, straight up 26 cm, then over it. On both sides the drawn elbow is under the grip
    /// (the same forward coordinate, to 1e-9 m), out to its side, below the grip and on the
    /// branch the rule picks (the larger `s·x − y` side of the shoulder-to-grip line in the
    /// grip's plane), the upper arm at its fitted length (0.52 of shoulder to grip, to 1e-9 m),
    /// and the forearm from the elbow to the given grip at its fitted length (to 1e-9 m).
    #[test]
    fn the_elbow_under_the_bar_sits_under_it() {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        let a = ajuste_press();
        let lu = 0.52 * a.base().hombro_agarre();
        let lf = a.base().hombro_agarre() - lu;
        let h = Sagital::new(&q, a)
            .expect("a pose")
            .articulacion("upper_arm_l")
            .expect("a shoulder");
        let (z, y) = (h[2], h[1]);
        for en in [
            (z + 0.12, y),
            (z + 0.12, y + 0.13),
            (z + 0.12, y + 0.26),
            (z + 0.06, y + 0.45),
            (z, y + 0.6),
        ] {
            let s = Sagital::new(&codo_bajo(en, 0.07), a).expect("in reach");
            for (lado, l, x) in [(Lado::Izquierdo, "l", 1.0), (Lado::Derecho, "r", -1.0)] {
                let hombro = s
                    .articulacion(&format!("upper_arm_{l}"))
                    .expect("a shoulder");
                let codo = s.articulacion(&format!("forearm_{l}")).expect("an elbow");
                assert!(
                    (codo[2] - en.0).abs() < 1e-9,
                    "{en:?} {l}: the elbow at z {} against {}",
                    codo[2],
                    en.0
                );
                assert!(
                    x * (codo[0] - hombro[0]) > 0.0,
                    "{en:?} {l}: the elbow out to its side"
                );
                assert!(codo[1] < en.1, "{en:?} {l}: the elbow below the grip");
                // the branch: in the grip's plane, on the side of the shoulder-to-grip line the
                // hint (s, −1) points to
                let v = [x * 0.07, en.1 - hombro[1]];
                let n = v[0].hypot(v[1]);
                let k = (x * v[0] - v[1]) / n;
                let w = [x - k * v[0] / n, -1.0 - k * v[1] / n];
                assert!(
                    (codo[0] - hombro[0]) * w[0] + (codo[1] - hombro[1]) * w[1] > 0.0,
                    "{en:?} {l}: the elbow on the larger s·x − y side"
                );
                let largo =
                    |p: [f64; 3], q: [f64; 3]| (p[0] - q[0]).hypot(p[1] - q[1]).hypot(p[2] - q[2]);
                assert!(
                    (largo(codo, hombro) - lu).abs() < 1e-9,
                    "{en:?} {l}: the upper arm {} against {lu}",
                    largo(codo, hombro)
                );
                let g = s.agarre(lado);
                assert!(
                    (g[1] - en.1).abs() < 0.02 && (g[2] - en.0).abs() < 0.02,
                    "{en:?} {l}: {g:?}"
                );
                let mano = [hombro[0] + x * 0.07, en.1, en.0];
                assert!(
                    (largo(codo, mano) - lf).abs() < 1e-9,
                    "{en:?} {l}: the forearm {} against {lf}",
                    largo(codo, mano)
                );
            }
        }
    }

    /// The elbow under the bar is refused where it cannot be: a grip farther ahead than the upper
    /// arm reaches, a grip farther than both links reach (1.5 m above the shoulder), a grip inside
    /// what both links can fold to (straight ahead at shoulder height, `abre` 0: `d < |r − lf|`;
    /// the `d < 1e-9` guard has its own unit test, `codo_bajo_at_its_edges`), a grip on
    /// its shoulder, a field not finite.
    #[test]
    fn the_elbow_under_the_bar_rejects_what_it_cannot_reach() {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        let a = ajuste_press();
        let h = Sagital::new(&q, a)
            .expect("a pose")
            .articulacion("upper_arm_l")
            .expect("a shoulder");
        assert!(matches!(
            Sagital::new(&codo_bajo((h[2] + 0.6, h[1]), 0.07), a),
            Err(ErrorPose::SinCodoBajo)
        ));
        // the asset's own split: its forearm to the grip is longer than its upper arm
        assert!(matches!(
            Sagital::new(&codo_bajo((h[2] + 0.12, h[1]), 0.07), ajuste_fbf()),
            Err(ErrorPose::SinCodoBajo)
        ));
        assert!(matches!(
            Sagital::new(&codo_bajo((h[2], h[1] + 1.5), 0.07), a),
            Err(ErrorPose::SinCodoBajo)
        ));
        assert!(matches!(
            Sagital::new(&codo_bajo((h[2] + 0.12, h[1]), 0.0), a),
            Err(ErrorPose::SinCodoBajo)
        ));
        assert!(matches!(
            Sagital::new(&codo_bajo((h[2], h[1]), 0.0), a),
            Err(ErrorPose::Coinciden {
                de: "hombro",
                a: "agarre"
            })
        ));
        let p = codo_bajo((h[2] + 0.12, h[1]), f64::NAN);
        assert!(matches!(
            Sagital::new(&p, a),
            Err(ErrorPose::NoFinito { campo: "abre" })
        ));
        for en in [(f64::NAN, h[1]), (h[2] + 0.12, f64::INFINITY)] {
            assert!(matches!(
                Sagital::new(&codo_bajo(en, 0.07), a),
                Err(ErrorPose::NoFinito { campo: "agarre" })
            ));
        }
    }

    /// A standing pose with the arms reaching `en`, each hand `abre` out of its shoulder, the
    /// elbow toward `codo` (`AgarreHacia`).
    fn hacia(en: (f64, f64), abre: f64, codo: (f64, f64)) -> PoseSagital {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        PoseSagital {
            brazos: Brazos::AgarreHacia { en, abre, codo },
            ..q
        }
    }

    /// The fit's upper arm and forearm to the grip (m), from its rest joints.
    fn largos(a: &Ajuste) -> (f64, f64) {
        let j = |s: &str| a.junta(s).expect(s);
        let (h, e, g) = (j("upper_arm_l"), j("forearm_l"), j("grip_l"));
        (h[1] - e[1], e[1] - g[1])
    }

    /// A row's grips, from hanging under the shoulder to closing behind it, with the elbow up and
    /// back (a row) and down and forward: on both sides the drawn elbow is on the side of the
    /// shoulder-to-grip line the direction names, the upper arm and the forearm (to the given
    /// grip) at their fitted lengths, to 1e-9 m.
    #[test]
    fn the_elbow_toward_a_direction_sits_on_its_side() {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        let a = ajuste_fbf();
        let (lu, lf) = largos(&a);
        let h = Sagital::new(&q, a)
            .expect("a pose")
            .articulacion("upper_arm_l")
            .expect("a shoulder");
        let (z, y) = (h[2], h[1]);
        for codo_hacia in [(-1.0, 0.5), (1.0, -1.0)] {
            for en in [
                (z, y - 0.5),
                (z - 0.1, y - 0.35),
                (z - 0.2, y - 0.2),
                (z - 0.25, y - 0.1),
            ] {
                let s = Sagital::new(&hacia(en, 0.08, codo_hacia), a).expect("in reach");
                for (l, x) in [("l", 1.0), ("r", -1.0)] {
                    let hombro = s
                        .articulacion(&format!("upper_arm_{l}"))
                        .expect("a shoulder");
                    let codo = s.articulacion(&format!("forearm_{l}")).expect("an elbow");
                    let mano = [hombro[0] + x * 0.08, en.1, en.0];
                    let resta = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
                    let punto = |p: [f64; 3], q: [f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
                    let largo = |p: [f64; 3]| punto(p, p).sqrt();
                    let eje = resta(mano, hombro);
                    let n = largo(eje);
                    let pista = [0.0, codo_hacia.1, codo_hacia.0];
                    let k = punto(pista, eje) / (n * n);
                    let w = [
                        pista[0] - k * eje[0],
                        pista[1] - k * eje[1],
                        pista[2] - k * eje[2],
                    ];
                    assert!(
                        punto(resta(codo, hombro), w) > 0.0,
                        "{codo_hacia:?} {en:?} {l}: the elbow on the named side"
                    );
                    assert!(
                        (largo(resta(codo, hombro)) - lu).abs() < 1e-9,
                        "{codo_hacia:?} {en:?} {l}: the upper arm"
                    );
                    assert!(
                        (largo(resta(mano, codo)) - lf).abs() < 1e-9,
                        "{codo_hacia:?} {en:?} {l}: the forearm"
                    );
                }
            }
        }
    }

    /// Given `Agarre`'s own hint (down and back), `AgarreHacia` draws `Agarre`'s elbow and hand,
    /// to 1e-12 m, wherever `Agarre` does not clamp.
    #[test]
    fn the_elbow_toward_agarres_hint_is_agarres() {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        let a = ajuste_fbf();
        let h = Sagital::new(&q, a)
            .expect("a pose")
            .articulacion("upper_arm_l")
            .expect("a shoulder");
        for en in [
            (h[2] + 0.3, h[1] - 0.2),
            (h[2] + 0.2, h[1] - 0.45),
            (h[2] + 0.45, h[1]),
        ] {
            let agarre = PoseSagital {
                brazos: Brazos::Agarre { en, abre: 0.1 },
                ..q
            };
            let (s, t) = (
                Sagital::new(&agarre, a).expect("in reach"),
                Sagital::new(&hacia(en, 0.1, (-0.5, -1.0)), a).expect("in reach"),
            );
            for seg in ["forearm_l", "forearm_r", "hand_l", "hand_r"] {
                let (p, r) = (
                    s.articulacion(seg).expect(seg),
                    t.articulacion(seg).expect(seg),
                );
                assert!(cerca(p, r, 1e-12), "{en:?} {seg}: {p:?} {r:?}");
            }
        }
    }

    /// The elbow toward a direction is refused where it cannot be: a grip farther than both links
    /// reach, nearer than they fold to, a direction along the shoulder-to-grip line
    /// (`SinCodoHacia`); a zero direction (`SinDireccion`, as straight arms'); a direction, a grip
    /// or an opening not finite, naming the field; a grip on its shoulder.
    #[test]
    fn the_elbow_toward_a_direction_rejects_what_it_cannot_join() {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        let a = ajuste_fbf();
        let h = Sagital::new(&q, a)
            .expect("a pose")
            .articulacion("upper_arm_l")
            .expect("a shoulder");
        let (z, y) = (h[2], h[1]);
        for p in [
            hacia((z, y + 1.5), 0.08, (-1.0, 0.5)),
            hacia((z + 0.04, y), 0.04, (-1.0, 0.5)),
            hacia((z, y - 0.5), 0.0, (0.0, -1.0)),
        ] {
            assert!(
                matches!(Sagital::new(&p, a), Err(ErrorPose::SinCodoHacia)),
                "{:?}",
                p.brazos
            );
        }
        assert!(matches!(
            Sagital::new(&hacia((z, y - 0.5), 0.08, (0.0, 0.0)), a),
            Err(ErrorPose::SinDireccion)
        ));
        let no = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
        for x in no {
            for (p, campo) in [
                (hacia((z, y - 0.5), 0.08, (x, 1.0)), "codo"),
                (hacia((z, y - 0.5), 0.08, (-1.0, x)), "codo"),
                (hacia((x, y - 0.5), 0.08, (-1.0, 0.5)), "agarre"),
                (hacia((z, x), 0.08, (-1.0, 0.5)), "agarre"),
                (hacia((z, y - 0.5), x, (-1.0, 0.5)), "abre"),
            ] {
                assert!(
                    matches!(Sagital::new(&p, a), Err(ErrorPose::NoFinito { campo: c }) if c == campo),
                    "{:?}",
                    p.brazos
                );
            }
        }
        assert!(matches!(
            Sagital::new(&hacia((z, y), 0.0, (-1.0, 0.5)), a),
            Err(ErrorPose::Coinciden {
                de: "hombro",
                a: "agarre"
            })
        ));
    }

    /// At three depths of a squat the drawn hip, knee and ankle are the pose's points and the
    /// shoulder is where the trunk's line puts it, to 1e-9 m.
    #[test]
    fn a_sagittal_pose_puts_the_joints_on_its_points() {
        let a = ajuste_fbf();
        let tronco = a.medidas().expect("lengths").tronco();
        let dz = a.junta("upper_arm_l").expect("h")[2] - a.junta("thigh_l").expect("c")[2];
        for (nombre, q, encima) in poses_fbf()
            .into_iter()
            .filter(|(n, _, _)| n.starts_with("sentadilla"))
        {
            let s = sagital(&q, encima);
            for l in ["l", "r"] {
                let en = |seg: &str, p: (f64, f64)| {
                    let w = s.articulacion(&format!("{seg}_{l}")).expect(seg);
                    assert!(
                        (w[1] - p.1).abs() < 1e-9 && (w[2] - p.0).abs() < 1e-9,
                        "{nombre}: {seg}_{l} {w:?} against {p:?}"
                    );
                };
                en("thigh", q.cadera);
                en("shin", q.rodilla);
                en("foot", q.tobillo);
                let largo = tronco.hypot(dz);
                let hombro = s.posado("torso", a.junta(&format!("upper_arm_{l}")).expect("h"));
                let (dy, dzz) = (hombro[1] - q.cadera.1, hombro[2] - q.cadera.0);
                assert!(
                    (dy - largo * q.torso.cos()).abs() < 1e-9
                        && (dzz - largo * q.torso.sin()).abs() < 1e-9,
                    "{nombre}: shoulder {hombro:?}"
                );
            }
        }
    }

    #[test]
    fn the_arm_reaches_its_grip() {
        for (nombre, q, encima) in poses_fbf() {
            let Brazos::Agarre { en, .. } = q.brazos else {
                continue;
            };
            let s = sagital(&q, encima);
            for lado in [Lado::Izquierdo, Lado::Derecho] {
                let g = s.agarre(lado);
                assert!(
                    (g[1] - en.1).abs() < 0.02 && (g[2] - en.0).abs() < 0.02,
                    "{nombre} {lado:?}: {g:?} against {en:?}"
                );
            }
        }
    }

    #[test]
    fn bad_poses_are_rejected() {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        let a = ajuste_fbf;
        assert!(matches!(
            Sagital::new(
                &PoseSagital {
                    torso: f64::NAN,
                    ..q
                },
                a()
            ),
            Err(ErrorPose::NoFinito { campo: "torso" })
        ));
        assert!(matches!(
            Sagital::new(
                &PoseSagital {
                    rodilla: q.cadera,
                    ..q
                },
                a()
            ),
            Err(ErrorPose::Coinciden {
                de: "cadera",
                a: "rodilla"
            })
        ));
        assert!(matches!(
            Sagital::new(
                &PoseSagital {
                    brazos: Brazos::Rectos { hacia: (0.0, 0.0) },
                    ..q
                },
                a()
            ),
            Err(ErrorPose::SinDireccion)
        ));
        // a grip on its shoulder: found after the trunk
        let s = Sagital::new(&q, a()).expect("valid");
        let h = s.posado("torso", a().junta("upper_arm_l").expect("h"));
        assert!(matches!(
            Sagital::new(
                &PoseSagital {
                    brazos: Brazos::Agarre {
                        en: (h[2], h[1]),
                        abre: h[0].abs().mul_add(-1.0, h[0].abs())
                    },
                    ..q
                },
                a()
            ),
            Err(ErrorPose::Coinciden {
                de: "hombro",
                a: "agarre"
            })
        ));
        assert!(ErrorPose::SinDireccion.to_string().len() > 4);
    }

    fn giro_x(ang: f64) -> Motor3 {
        Motor3::rotor(ang, Pga3::basis(0b0110))
    }

    #[test]
    fn turning_the_thigh_moves_knee_and_ankle_rigidly() {
        let a = Ajuste::new(Base::del_cuerpo(), None, None);
        let reposo = Angulos::new(a, &[], Motor3::identity(), Manos::Abiertas, None).expect("rest");
        let giro = giro_x(0.7);
        let girado = Angulos::new(
            a,
            &[("thigh_l", giro)],
            Motor3::identity(),
            Manos::Abiertas,
            None,
        )
        .expect("turned");
        let c = reposo.articulacion("thigh_l").expect("hip");
        let mueve = |p: [f64; 3]| {
            let (x, y, z) = garust::pga::Point::new(p[0] - c[0], p[1] - c[1], p[2] - c[2])
                .transform(&giro)
                .to_euclidean();
            [x + c[0], y + c[1], z + c[2]]
        };
        for seg in ["shin_l", "foot_l"] {
            let (r, g) = (
                reposo.articulacion(seg).expect(seg),
                girado.articulacion(seg).expect(seg),
            );
            assert!(
                cerca(g, mueve(r), 1e-12),
                "{seg}: {g:?} against {:?}",
                mueve(r)
            );
        }
        assert!(
            cerca(girado.articulacion("thigh_l").expect("hip"), c, 1e-12)
                && cerca(
                    girado.articulacion("shin_r").expect("knee"),
                    reposo.articulacion("shin_r").expect("knee"),
                    1e-12
                )
        );
    }

    #[test]
    fn turning_the_shank_leaves_hip_and_knee() {
        let a = Ajuste::new(Base::del_cuerpo(), None, None);
        let reposo = Angulos::new(a, &[], Motor3::identity(), Manos::Abiertas, None).expect("rest");
        let girado = Angulos::new(
            a,
            &[("shin_l", giro_x(-1.1))],
            Motor3::identity(),
            Manos::Abiertas,
            None,
        )
        .expect("turned");
        for seg in ["thigh_l", "shin_l"] {
            assert!(
                cerca(
                    girado.articulacion(seg).expect(seg),
                    reposo.articulacion(seg).expect(seg),
                    1e-12
                ),
                "{seg}"
            );
        }
        assert!(!cerca(
            girado.articulacion("foot_l").expect("ankle"),
            reposo.articulacion("foot_l").expect("ankle"),
            1e-3
        ));
    }

    /// A person's own lengths (stage 3) and turned joints: the chain keeps hip–knee at `muslo`
    /// and knee–ankle at `espinilla`, and the knee and the ankle turn rigidly about the hip.
    #[test]
    fn a_fitted_person_turned_stays_one_chain() {
        let m = Medidas::new(0.46, 0.41, 0.52, 0.07).expect("lengths");
        let a = Ajuste::new(Base::new(1.50, 0.62).expect("base"), None, Some(m));
        let lejos = |p: [f64; 3], q: [f64; 3]| {
            ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
        };
        let reposo = Angulos::new(a, &[], Motor3::identity(), Manos::Abiertas, None).expect("rest");
        let giro = giro_x(0.9);
        let girado = Angulos::new(
            a,
            &[
                ("thigh_l", giro),
                ("shin_l", giro_x(-1.4)),
                ("pelvis", giro_x(0.2)),
            ],
            Motor3::identity(),
            Manos::Abiertas,
            None,
        )
        .expect("turned");
        let w = |p: &Angulos, s: &str| p.articulacion(s).expect(s);
        for p in [&reposo, &girado] {
            assert!((lejos(w(p, "thigh_l"), w(p, "shin_l")) - 0.46).abs() < 1e-12);
            assert!((lejos(w(p, "shin_l"), w(p, "foot_l")) - 0.41).abs() < 1e-12);
        }
        // only the thigh turned: the knee goes about the chained hip, rigidly
        let solo = Angulos::new(
            a,
            &[("thigh_l", giro)],
            Motor3::identity(),
            Manos::Abiertas,
            None,
        )
        .expect("turned");
        let c = w(&reposo, "thigh_l");
        for seg in ["shin_l", "foot_l"] {
            let r = w(&reposo, seg);
            let (x, y, z) = garust::pga::Point::new(r[0] - c[0], r[1] - c[1], r[2] - c[2])
                .transform(&giro)
                .to_euclidean();
            assert!(
                cerca(w(&solo, seg), [x + c[0], y + c[1], z + c[2]], 1e-12),
                "{seg}"
            );
        }
        assert!(cerca(w(&solo, "thigh_l"), c, 1e-12));
    }

    #[test]
    fn no_turn_is_the_fitted_rest() {
        // stages 1 and 2 keep every segment on its parent: the chain is the fitted rest
        let base = Base::new(1.40, 0.60).expect("base");
        let a = Ajuste::new(
            base,
            Some(TramosBrazo::new(&base, 0.29, 0.33).expect("arm")),
            None,
        );
        let reposo = Angulos::new(
            a,
            &[],
            Motor3::identity(),
            Manos::Cerradas,
            Some(Lado::Derecho),
        )
        .expect("rest");
        for seg in [
            "pelvis",
            "thigh_l",
            "shin_r",
            "foot_l",
            "upper_arm_r",
            "forearm_l",
            "hand_r",
            "neck",
            "head",
        ] {
            assert!(
                cerca(
                    reposo.articulacion(seg).expect(seg),
                    a.junta(seg).expect(seg),
                    1e-12
                ),
                "{seg}"
            );
        }
        assert!(
            reposo.puno("hand_l")
                && reposo.lado() == Some(Lado::Derecho)
                && !reposo.pelvis_encima()
        );
    }

    #[test]
    fn bad_turns_are_rejected() {
        let a = Ajuste::new(Base::del_cuerpo(), None, None);
        let g = giro_x(0.3);
        let nuevo = |giros: &[(&str, Motor3)]| {
            Angulos::new(a, giros, Motor3::identity(), Manos::Abiertas, None)
        };
        assert!(matches!(
            nuevo(&[("tail", g)]),
            Err(ErrorPose::Segmento { .. })
        ));
        assert!(matches!(
            nuevo(&[("thigh_l", g), ("thigh_l", g)]),
            Err(ErrorPose::Repetido { .. })
        ));
        assert!(matches!(
            nuevo(&[("grip_l", g)]),
            Err(ErrorPose::SinPartes { .. })
        ));
        assert!(matches!(
            nuevo(&[("thigh_l", Motor3::translator(0.1, 0.0, 0.0))]),
            Err(ErrorPose::NoEsRotor { .. })
        ));
    }
}

mod ac7 {
    use super::*;

    fn reposo() -> Angulos {
        Angulos::new(
            Ajuste::new(Base::del_cuerpo(), None, None),
            &[],
            Motor3::identity(),
            Manos::Abiertas,
            None,
        )
        .expect("rest")
    }

    fn mallas(objs: &[Object]) -> usize {
        objs.iter()
            .filter(|o| matches!(o.shape, Shape::Mesh(_)))
            .count()
    }

    #[test]
    fn layers_give_the_parts_asked_for() {
        let p = reposo();
        let cuenta =
            |c: Capas| mallas(&figura_en(&ropa(), &carne(), &p, c, Vec::new()).expect("draws"));
        let (nm, nh) = (capa("muscle.obj").len(), capa("bone.obj").len());
        let vistos = motoreel::rig::first_materials(&leer("bone.obj"))
            .values()
            .filter(|m| *m == "inner_landmark")
            .count();
        // the skin: 17 parts (one hand of each kind: open hands here)
        assert_eq!(
            (
                cuenta(Capas::PIEL),
                cuenta(Capas::RAYOS),
                cuenta(Capas::MUSCULO)
            ),
            (17, nm + nh, nm + vistos)
        );
        assert_eq!(
            cuenta(Capas {
                piel: Some(1.0),
                ..Capas::RAYOS
            }),
            nm + nh,
            "a skin peeled whole is gone"
        );
        assert_eq!(
            cuenta(Capas {
                musculo: -1.0,
                ..Capas::RAYOS
            }),
            nh
        );
        assert_eq!(
            (
                contornos(&ropa(), &p, Some(0.0)).expect("hulls").len(),
                contornos(&ropa(), &p, Some(0.07)).expect("hulls").len(),
                contornos(&ropa(), &p, None).expect("hulls").len()
            ),
            (17, 17, 0)
        );
    }

    /// Composed as the contract says: the hulls, an edges object, then the figure; its batches
    /// (pelvis, neck, head) each after an edges object.
    #[test]
    fn batches_come_in_order() {
        let (_, q, _) = poses_fbf().into_iter().next().expect("a pose");
        let s = sagital(&q, true);
        let mut escena = contornos(&ropa(), &s, Some(0.0)).expect("hulls");
        escena.push(Object::edges(Vec::new()));
        escena.extend(figura_en(&ropa(), &carne(), &s, Capas::PIEL, Vec::new()).expect("draws"));
        let cortes: Vec<usize> = escena
            .iter()
            .enumerate()
            .filter(|(_, o)| !matches!(o.shape, Shape::Mesh(_)))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(
            cortes.len(),
            4,
            "after the hulls, then pelvis, neck and head: {cortes:?}"
        );
        assert_eq!(cortes[0], 17, "the 17 hulls first");
        assert_eq!(escena.len() - cortes[3] - 1, 1, "the head's skin last");
        // without the pelvis on top: three breaks
        let s = sagital(&q, false);
        assert_eq!(
            figura_en(&ropa(), &carne(), &s, Capas::PIEL, Vec::new())
                .expect("draws")
                .iter()
                .filter(|o| !matches!(o.shape, Shape::Mesh(_)))
                .count(),
            2
        );
    }

    /// A pose with a working side: a limb's group lights that side only; a trunk's both.
    struct UnLado(Angulos);

    impl Postura for UnLado {
        fn pista(&self, seg: &str) -> Track {
            self.0.pista(seg)
        }
        fn al_mundo(&self, seg: &str, p: [f64; 3]) -> [f64; 3] {
            self.0.al_mundo(seg, p)
        }
        fn puno(&self, seg: &str) -> bool {
            self.0.puno(seg)
        }
        fn lado(&self) -> Option<Lado> {
            Some(Lado::Izquierdo)
        }
    }

    #[test]
    fn a_limb_group_lights_the_working_side() {
        let p = UnLado(reposo());
        let (r, c) = (ropa(), carne());
        let lit = c.musculo.mix(&c.carga, 1.0);
        let encendidas = |g: Grupo| {
            figura_en(&r, &c, &p, Capas::MUSCULO.con(g, 1.0), Vec::new())
                .expect("draws")
                .iter()
                .filter(|o| matches!(&o.shape, Shape::Mesh(m) if m.materials() == [lit]))
                .count()
        };
        assert_eq!(encendidas(Grupo::Deltoides), 1, "the working arm's");
        assert_eq!(
            encendidas(Grupo::Trapecio),
            1,
            "the trunk's, across both sides"
        );
        assert_eq!(
            encendidas(Grupo::Gluteo),
            2,
            "the glutes ride the pelvis: a trunk's group"
        );
        assert_eq!(encendidas(Grupo::Cuadriceps), 1, "the working leg's");
        for g in Grupo::TODOS {
            assert!(encendidas(g) >= 1, "{g:?}");
        }
    }

    /// Without a working side a limb's group lights both sides.
    #[test]
    fn without_a_working_side_a_limb_group_lights_both() {
        let p = reposo();
        let (r, c) = (ropa(), carne());
        let lit = c.musculo.mix(&c.carga, 1.0);
        let encendidas = |g: Grupo| {
            figura_en(&r, &c, &p, Capas::MUSCULO.con(g, 1.0), Vec::new())
                .expect("draws")
                .iter()
                .filter(|o| matches!(&o.shape, Shape::Mesh(m) if m.materials() == [lit]))
                .count()
        };
        assert_eq!(
            (encendidas(Grupo::Deltoides), encendidas(Grupo::Cuadriceps)),
            (2, 2)
        );
    }

    /// A shared `fondo` gives the unlit muscles of two figures one tone, whatever each lights;
    /// each lit group takes its own level.
    #[test]
    fn a_shared_background_and_levels_of_their_own() {
        let p = reposo();
        let (r, c) = (ropa(), carne());
        let nm = capa("muscle.obj").len();
        let resto = c.musculo.mix(&c.sombra, 0.4);
        let mallas = |cap: Capas| -> Vec<Vec<Material>> {
            figura_en(&r, &c, &p, cap, Vec::new())
                .expect("draws")
                .iter()
                .filter_map(|o| {
                    if let Shape::Mesh(m) = &o.shape {
                        Some(m.materials().to_vec())
                    } else {
                        None
                    }
                })
                .collect()
        };
        let con_resto = |cap: Capas| mallas(cap).iter().filter(|m| **m == [resto]).count();
        let fondo = Capas {
            fondo: Fondo::Sombra(0.4),
            ..Capas::MUSCULO
        };
        assert_eq!(con_resto(fondo.con(Grupo::Biceps, 0.3)), nm - 2);
        assert_eq!(con_resto(fondo.con(Grupo::Gluteo, 0.9)), nm - 2);
        assert_eq!(
            mallas(Capas {
                fondo: Fondo::Sombra(3.0),
                ..Capas::MUSCULO
            }),
            mallas(Capas {
                fondo: Fondo::Sombra(1.0),
                ..Capas::MUSCULO
            })
        );
        // two levels, two colours: each the shadow-to-load blend of its own level
        let dos = mallas(fondo.con(Grupo::Biceps, 0.3).con(Grupo::Gluteo, 0.8));
        for k in [0.3, 0.8] {
            let tono = c.musculo.mix(&c.sombra, 0.4 * (1.0 - k)).mix(&c.carga, k);
            assert_eq!(dos.iter().filter(|m| **m == [tono]).count(), 2, "level {k}");
        }
    }

    /// With `Fondo::SinDato(a)`, the groups not lit are `Carne::neutro` at opacity `a` (they
    /// carry no data, so they never read as a level of the scale, and the lit ones show through);
    /// the lit groups keep their shadow-to-load tone at full opacity; `a` is clamped.
    #[test]
    fn groups_without_data_are_neutral_and_translucent() {
        let p = reposo();
        let (r, c) = (ropa(), carne());
        let nm = capa("muscle.obj").len();
        let mallas = |cap: Capas| -> Vec<Vec<Material>> {
            figura_en(&r, &c, &p, cap, Vec::new())
                .expect("draws")
                .iter()
                .filter_map(|o| {
                    if let Shape::Mesh(m) = &o.shape {
                        Some(m.materials().to_vec())
                    } else {
                        None
                    }
                })
                .collect()
        };
        let sin_dato = |a: f64| Capas {
            fondo: Fondo::SinDato(a),
            ..Capas::MUSCULO
        };
        let fantasma = c.neutro.with_opacity(0.5).expect("an opacity in range");
        let dos = mallas(
            sin_dato(0.5)
                .con(Grupo::Gluteo, 0.3)
                .con(Grupo::Cuadriceps, 0.8),
        );
        assert_eq!(
            dos.iter().filter(|m| **m == [fantasma]).count(),
            nm - 4,
            "the rest, neutral"
        );
        for k in [0.3, 0.8] {
            // the lit groups' tone: no shadow to take toward, all the way to the load at 1
            let tono = c.musculo.mix(&c.carga, k);
            assert_eq!(dos.iter().filter(|m| **m == [tono]).count(), 2, "level {k}");
        }
        assert_eq!(
            mallas(sin_dato(7.0)),
            mallas(sin_dato(1.0)),
            "clamped above"
        );
        assert_eq!(
            mallas(sin_dato(-1.0)),
            mallas(sin_dato(0.0)),
            "clamped below"
        );
    }

    #[test]
    fn levels_are_clamped() {
        let p = reposo();
        let (r, c) = (ropa(), carne());
        let materiales = |cap: Capas| {
            figura_en(&r, &c, &p, cap, Vec::new())
                .expect("draws")
                .iter()
                .filter_map(|o| {
                    if let Shape::Mesh(m) = &o.shape {
                        Some(m.materials().to_vec())
                    } else {
                        None
                    }
                })
                .collect::<Vec<Vec<Material>>>()
        };
        assert_eq!(
            materiales(
                Capas {
                    musculo: 3.0,
                    ..Capas::MUSCULO
                }
                .con(Grupo::Biceps, 7.0)
            ),
            materiales(Capas::MUSCULO.con(Grupo::Biceps, 1.0))
        );
        assert_eq!(
            materiales(Capas {
                piel: Some(-2.0),
                ..Capas::PIEL
            }),
            materiales(Capas::PIEL)
        );
        let cuatro = Capas::MUSCULO
            .con(Grupo::Gluteo, 1.0)
            .con(Grupo::Cuadriceps, 1.0)
            .con(Grupo::Biceps, 1.0)
            .con(Grupo::Triceps, 1.0);
        assert_eq!(cuatro.enciende.iter().flatten().count(), 3, "three at most");
    }
}

mod ac8 {
    use super::*;

    #[test]
    fn the_contract_names_every_segment_and_group() {
        let doc = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/human-figure.md"),
        )
        .expect("docs/human-figure.md");
        for j in motoreel::rig::joints(&leer("joints.tsv")).expect("rig") {
            assert!(
                doc.contains(&format!("`{}`", j.segment)),
                "the contract does not name {}",
                j.segment
            );
        }
        for g in Grupo::TODOS {
            assert!(
                doc.contains(&format!("`{}`", g.material())),
                "the contract does not name {}",
                g.material()
            );
        }
        for debe in [
            "inner_landmark",
            "inner_bone",
            "activation",
            "contornos",
            "figura_en",
            "TINTA_SE_VA",
        ] {
            assert!(doc.contains(debe), "{debe}");
        }
    }
}

mod ac9 {
    use super::*;

    /// The figure half out of its skin, the glute lit, from a three-quarter view: one PPM.
    fn golden(nombre: &str) -> Vec<u8> {
        let p = Angulos::new(
            Ajuste::new(Base::del_cuerpo(), None, None),
            &[("upper_arm_l", Motor3::rotor(-0.9, Pga3::basis(0b0011)))],
            Motor3::identity(),
            Manos::Cerradas,
            Some(Lado::Izquierdo),
        )
        .expect("a pose");
        let capas = Capas {
            piel: Some(0.5),
            musculo: 1.0,
            enciende: [Some((Grupo::Gluteo, 1.0)), None, None],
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
        let mut objetos = contornos(&ropa(), &p, capas.piel).expect("hulls");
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
        use motoreel::FrameSink;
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
        let a = golden("r0023_twice_a");
        assert!(a == golden("r0023_twice_b"));
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..4)
                .map(|i| s.spawn(move || golden(&format!("r0023_threads_{i}"))))
                .collect();
            for h in hs {
                assert!(h.join().expect("thread") == a);
            }
        });
    }

    #[test]
    fn the_golden_matches() {
        let got = golden("r0023_golden");
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/r0023_human_figure.ppm");
        if std::env::var_os("MOTOREEL_BLESS").is_some_and(|v| v == "1") {
            fs::write(&path, &got).expect("bless");
            return;
        }
        let want = fs::read(&path).expect("the golden exists (MOTOREEL_BLESS=1 writes it)");
        assert!(got == want, "the frame differs from the golden");
    }

    /// Whether this build's libm is the one the reference was exported with (macOS on Apple
    /// silicon, where the fbf reels render). `atan2`, `asin` and the sines and cosines of a
    /// rotor are not correctly rounded, and another platform's libm (glibc on the CI) can differ
    /// in the last bit: there the motors are compared to 1e-12 and the hashes, which no
    /// tolerance can read, are skipped.
    const LIBM_DE_LA_REFERENCIA: bool = cfg!(all(target_os = "macos", target_arch = "aarch64"));

    /// What fbf's code draws, bit for bit on the reference's platform (SPEC-0023 §2.8).
    #[test]
    fn the_fbf_reference_matches_bit_for_bit() {
        let r = referencia();
        let mut vistos = 0;
        for (id, q, encima) in poses_fbf() {
            let s = sagital(&q, encima);
            assert_eq!(s.pelvis_encima(), encima);
            for (key, v) in r.iter().filter(|(k, v)| {
                (k == "motor" || k == "hash") && format!("{} {}", v[0], v[1]) == id
            }) {
                if key == "motor" {
                    let got: Vec<String> = s
                        .pista(&v[2])
                        .eval(0.0)
                        .to_matrix()
                        .iter()
                        .flatten()
                        .map(|x| format!("{:016x}", x.to_bits()))
                        .collect();
                    if LIBM_DE_LA_REFERENCIA {
                        assert_eq!(got, v[3..].to_vec(), "{id}: the motor of {}", v[2]);
                    } else {
                        let cerca = got
                            .iter()
                            .zip(&v[3..])
                            .all(|(a, b)| (bits(a) - bits(b)).abs() <= 1e-12);
                        assert!(
                            cerca && got.len() == v.len() - 3,
                            "{id}: the motor of {}",
                            v[2]
                        );
                    }
                } else {
                    let capas = match v[3].as_str() {
                        "PIEL" => Capas::PIEL,
                        "MUSCULO" => Capas::MUSCULO,
                        _ => Capas::RAYOS,
                    };
                    let objs = if v[2] == "contornos" {
                        contornos(&ropa(), &s, capas.piel).expect("hulls")
                    } else {
                        figura_en(&ropa(), &carne(), &s, capas, Vec::new()).expect("draws")
                    };
                    // drawn everywhere; its hash read only on the reference's libm
                    if LIBM_DE_LA_REFERENCIA {
                        assert_eq!(
                            format!("{:016x}", hash(&objs)),
                            v[4],
                            "{id}: {} {}",
                            v[2],
                            v[3]
                        );
                    }
                }
                vistos += 1;
            }
        }
        assert_eq!(
            vistos,
            6 * (16 + 6),
            "every row of the reference (its hashes compared on the reference's libm only)"
        );
    }
}
