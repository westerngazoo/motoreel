//! R-0029: the feminine variant beside the heroic figure. One module per acceptance criterion.

mod common;

use std::fs;
use std::path::Path;

use common::{carne, cuadro_de, ropa, xyz};
use garust::Motor3;
use motoreel::{Axes, Mesh, Obj, Shape, Track};
use motoreel_humano::{
    cuerpo, cuerpo_de, figura_en, Ajuste, Angulos, Base, Brazos, Capas, ErrorMedidas, Lado, Manos,
    Medidas, PoseSagital, Postura, Sagital, Variante,
};

/// The stature the assets are made at (`ESTATURA` in `fbf/tools/blender/humano.py`).
const ESTATURA: f64 = 1.75;

fn skin(v: Variante) -> Vec<(String, Mesh)> {
    let carpeta = match v {
        Variante::Heroico => "assets",
        Variante::Femenina => "assets/femenina",
    };
    let texto = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(carpeta)
            .join("skin.obj"),
    )
    .expect("skin.obj");
    Obj::parse(&texto, Axes::ZUp)
        .expect("parses")
        .meshes(|_| Some(common::neutro(0, 0, 0, motoreel::Layer::Solid)))
        .expect("binds")
}

/// Where the skin hulls of the pelvis, the torso and the thighs cross the level `y`, as points
/// (forward, right) of the horizontal plane.
fn corte(partes: &[(String, Mesh)], y: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for (nombre, malla) in partes {
        let seg = motoreel::rig::segment(nombre);
        if nombre.ends_with("_ink") || !matches!(seg, "pelvis" | "torso" | "thigh_l" | "thigh_r") {
            continue;
        }
        let vs: Vec<[f64; 3]> = malla.vertices().iter().map(xyz).collect();
        for f in malla.faces() {
            for k in 0..f.indices.len() {
                let (a, b) = (vs[f.indices[k]], vs[f.indices[(k + 1) % f.indices.len()]]);
                if (a[1] - y) * (b[1] - y) < 0.0 {
                    let t = (y - a[1]) / (b[1] - a[1]);
                    out.push((a[0] + t * (b[0] - a[0]), a[2] + t * (b[2] - a[2])));
                }
            }
        }
    }
    out
}

/// The perimeter of the convex hull of 2D points (a tape measure's length).
fn perimetro(mut pts: Vec<(f64, f64)>) -> f64 {
    pts.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    pts.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
    let mitad = |ps: &[(f64, f64)]| {
        let mut h: Vec<(f64, f64)> = Vec::new();
        for &p in ps {
            while h.len() >= 2 {
                let (a, b) = (h[h.len() - 2], h[h.len() - 1]);
                if (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) <= 0.0 {
                    h.pop();
                } else {
                    break;
                }
            }
            h.push(p);
        }
        h
    };
    let mut casco = mitad(&pts);
    casco.pop();
    let mut alreves = pts.clone();
    alreves.reverse();
    let mut otra = mitad(&alreves);
    otra.pop();
    casco.extend(otra);
    (0..casco.len())
        .map(|i| {
            let (a, b) = (casco[i], casco[(i + 1) % casco.len()]);
            (a.0 - b.0).hypot(a.1 - b.1)
        })
        .sum()
}

/// The waist-to-hip ratio of a variant's skin hulls, as `humano.py`'s `cintura_cadera` measures
/// it: the narrowest circumference between 0.58 H and 0.72 H over the circumference at the level
/// of the buttocks' greatest backward reach between 0.46 H and 0.56 H (the middle of that level
/// when a hull face holds it for a millimetre), 120 steps each.
fn cintura_cadera(v: Variante) -> f64 {
    let partes = skin(v);
    let nivel =
        |desde: f64, hasta: f64, i: usize| (desde + (hasta - desde) * i as f64 / 120.0) * ESTATURA;
    let cintura = (0..=120)
        .map(|i| perimetro(corte(&partes, nivel(0.58, 0.72, i))))
        .fold(f64::MAX, f64::min);
    let zs: Vec<f64> = (0..=120).map(|i| nivel(0.46, 0.56, i)).collect();
    let atras: Vec<f64> = zs
        .iter()
        .map(|z| {
            corte(&partes, *z)
                .iter()
                .map(|p| p.0)
                .fold(f64::MAX, f64::min)
        })
        .collect();
    let minimo = atras.iter().copied().fold(f64::MAX, f64::min);
    let nivel_cadera: Vec<f64> = zs
        .iter()
        .zip(&atras)
        .filter(|(_, x)| **x <= minimo + 1e-3)
        .map(|(z, _)| *z)
        .collect();
    let zh = nivel_cadera.iter().sum::<f64>() / nivel_cadera.len() as f64;
    cintura / perimetro(corte(&partes, zh))
}

fn en_reposo(v: Variante) -> Angulos {
    Angulos::new(
        Ajuste::new(Base::del_cuerpo_de(v), None, None),
        &[],
        Motor3::identity(),
        Manos::Abiertas,
        None,
    )
    .expect("rest")
}

mod ac1 {
    use super::*;

    /// A pose written before the variants keeps drawing the heroic body.
    struct Antigua(Angulos);

    impl Postura for Antigua {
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
            self.0.lado()
        }
    }

    #[test]
    fn the_heroic_body_stays_the_default() {
        assert_eq!(Variante::default(), Variante::Heroico);
        assert!(std::ptr::eq(cuerpo(), cuerpo_de(Variante::Heroico)));
        assert!(!std::ptr::eq(cuerpo(), cuerpo_de(Variante::Femenina)));
        assert_eq!(Base::del_cuerpo(), Base::del_cuerpo_de(Variante::Heroico));
        assert_eq!(
            Base::new(1.4, 0.6).expect("base"),
            Base::para(Variante::Heroico, 1.4, 0.6).expect("base")
        );
        assert_eq!(Base::del_cuerpo().variante(), Variante::Heroico);
        assert_eq!(
            Base::del_cuerpo_de(Variante::Femenina).variante(),
            Variante::Femenina
        );
        assert_ne!(
            cuerpo_de(Variante::Heroico).junta_en_reposo("upper_arm_l"),
            cuerpo_de(Variante::Femenina).junta_en_reposo("upper_arm_l")
        );
        assert_eq!(
            Antigua(en_reposo(Variante::Femenina)).variante(),
            Variante::Heroico
        );
    }

    fn vertices(objs: &[motoreel::Object]) -> Vec<[f64; 3]> {
        objs.iter()
            .filter_map(|o| match &o.shape {
                Shape::Mesh(m) => Some(m.vertices().iter().map(xyz).collect::<Vec<_>>()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    #[test]
    fn a_pose_draws_the_body_of_its_fits_variant() {
        let dibuja = |p: &dyn Postura| {
            vertices(&figura_en(&ropa(), &carne(), p, Capas::MUSCULO, Vec::new()).expect("draws"))
        };
        let (h, f) = (en_reposo(Variante::Heroico), en_reposo(Variante::Femenina));
        assert_eq!(f.variante(), Variante::Femenina);
        let (vh, vf) = (dibuja(&h), dibuja(&f));
        assert_ne!(vh, vf);
        // a pose that does not name a variant draws the heroic body, even under a feminine fit
        assert_ne!(dibuja(&Antigua(f)), dibuja(&en_reposo(Variante::Femenina)));
    }
}

mod ac2 {
    use super::*;

    /// The feminine figure's waist-to-hip ratio, measured on the committed skin hulls, is 0.70 to
    /// 0.72; the heroic one's is the build's own, far above it.
    #[test]
    fn the_waist_to_hip_ratio_is_fixed() {
        let f = cintura_cadera(Variante::Femenina);
        assert!((0.70..=0.72).contains(&f), "feminine {f:.4}");
        let h = cintura_cadera(Variante::Heroico);
        assert!((0.88..=0.89).contains(&h), "heroic {h:.4}");
    }
}

mod ac3 {
    use super::*;

    #[test]
    fn the_variants_own_lengths_are_the_identity() {
        let base = Base::del_cuerpo_de(Variante::Femenina);
        let nada = Ajuste::new(base, None, None);
        let _ = Medidas::de(&base);
        let h = cuerpo_de(Variante::Femenina)
            .junta_en_reposo("upper_arm_l")
            .expect("shoulder");
        let w = nada.junta("upper_arm_l").expect("shoulder");
        assert!(
            (w[0] + h[2]).abs() < 1e-15 && (w[1] - h[1]).abs() < 1e-15 && w[2].abs() < 1e-15,
            "{w:?} {h:?}"
        );
    }

    #[test]
    fn lengths_are_checked_against_the_variants_body() {
        for campo in [
            (f64::NAN, "alto_hombro"),
            (0.0, "alto_hombro"),
            (9.0, "alto_hombro"),
        ] {
            let e = Base::para(Variante::Femenina, campo.0, 0.6).expect_err("rejected");
            assert!(e.to_string().contains(campo.1), "{e}");
        }
        assert!(matches!(
            Base::para(Variante::Femenina, f64::NAN, 0.6),
            Err(ErrorMedidas::NoFinito {
                campo: "alto_hombro",
                ..
            })
        ));
        assert!(matches!(
            Medidas::para(Variante::Femenina, 0.45, 0.42, 0.5, -1.0),
            Err(ErrorMedidas::NoPositivo {
                campo: "tobillo",
                ..
            })
        ));
        assert!(Medidas::para(Variante::Femenina, 0.45, 0.42, 0.5, 0.08).is_ok());
    }

    /// A sagittal pose puts the feminine figure's hip, knee and ankle on its points, to 1e-9 m.
    #[test]
    fn a_sagittal_pose_puts_the_joints_on_its_points() {
        let base = Base::para(Variante::Femenina, 1.30, 0.58).expect("base");
        let medidas = Medidas::para(Variante::Femenina, 0.45, 0.42, 0.50, 0.08).expect("lengths");
        let ajuste = Ajuste::new(base, None, Some(medidas));
        let tobillo = (0.0, 0.08);
        let rodilla = (0.42 * 0.5_f64.sin(), 0.08 + 0.42 * 0.5_f64.cos());
        let cadera = (
            rodilla.0 - 0.45 * 1.0_f64.sin(),
            rodilla.1 + 0.45 * 1.0_f64.cos(),
        );
        let pose = PoseSagital {
            cadera,
            rodilla,
            tobillo,
            torso: 0.4,
            cabeza: 0.1,
            pie: 0.0,
            brazos: Brazos::Rectos { hacia: (0.0, -1.0) },
        };
        let s = Sagital::new(&pose, ajuste).expect("a valid pose");
        assert_eq!(s.variante(), Variante::Femenina);
        for l in ["l", "r"] {
            for (seg, p) in [("thigh", cadera), ("shin", rodilla), ("foot", tobillo)] {
                let w = s.articulacion(&format!("{seg}_{l}")).expect(seg);
                assert!(
                    (w[1] - p.1).abs() < 1e-9 && (w[2] - p.0).abs() < 1e-9,
                    "{seg}_{l} {w:?} against {p:?}"
                );
            }
        }
    }
}

mod ac4 {
    use super::*;

    fn golden(nombre: &str) -> Vec<u8> {
        cuadro_de(Variante::Femenina, nombre)
    }

    #[test]
    fn two_renders_and_four_threads_are_byte_identical() {
        let a = golden("r0029_twice_a");
        assert!(a == golden("r0029_twice_b"));
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..4)
                .map(|i| s.spawn(move || golden(&format!("r0029_threads_{i}"))))
                .collect();
            for h in hs {
                assert!(h.join().expect("thread") == a);
            }
        });
        assert!(a != cuadro_de(Variante::Heroico, "r0029_heroic"));
    }

    #[test]
    fn the_golden_matches() {
        let got = golden("r0029_golden");
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/r0029_feminine_figure.ppm");
        if std::env::var_os("MOTOREEL_BLESS").is_some_and(|v| v == "1") {
            fs::write(&path, &got).expect("bless");
            return;
        }
        let want = fs::read(&path).expect("the golden exists (MOTOREEL_BLESS=1 writes it)");
        assert!(got == want, "the frame differs from the golden");
    }
}
