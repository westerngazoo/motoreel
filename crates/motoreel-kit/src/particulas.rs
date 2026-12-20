//! The frozen moment's suspended particles: chalk dust off the hands and sweat drops off the
//! back of the head, hanging in the air while time stands still, as 3D beads in the toy's world.
//!
//! **Drawing, not model** (`fisico`): they are the bullet time's signature, not a measurement,
//! and the caption says so. Both toys get the same kind and the same number (a cloud on one
//! only would suggest a harder grip; the force in the hands is the same). Nothing rises relative
//! to its emitter: a drop leaves the head sideways or down (plus the head's own velocity) and falls
//! with g at the scene's scale; the chalk spreads out and settles slowly.
//!
//! **Why beads in the scene, not dots on top.** As meshes they ride the camera: the depth sort
//! hides the ones behind the body, and the orbit gives them their parallax for free (a near
//! bead slides across a far one). They read the scene's clock ([`crate::tiempo::Rampa`]), so
//! they slow and stop with the toys.

use garust::Motor3;
use motoreel::{Material, Object, Track};

use crate::kit::{add, scale, Shape, V3};

/// What a particle is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    /// Chalk (magnesium carbonate) dust off the hands.
    Magnesia,
    /// A sweat drop off the head.
    Gota,
}

/// One particle: where and when it leaves (scene time, s), its velocity then (m/s) and its
/// radius (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particula {
    pub tipo: Tipo,
    pub desde: V3,
    pub sale: f64,
    pub vel: V3,
    pub radio: f64,
}

/// g (m/s²), the drops' fall.
pub const G: f64 = 9.81;
/// The chalk's drag time (s): its outward speed dies out over about this long, and it settles
/// at [`ASIENTA`] m/s.
pub const ARRASTRE: f64 = 0.3;
pub const ASIENTA: f64 = 0.05;

impl Particula {
    /// Where it is at scene time `t` (m), or `None` before it leaves or once below the floor.
    #[must_use]
    pub fn en(&self, t: f64) -> Option<V3> {
        let a = t - self.sale;
        if a < 0.0 {
            return None;
        }
        let p = match self.tipo {
            Tipo::Gota => add(
                self.desde,
                [
                    self.vel[0] * a,
                    self.vel[1] * a - 0.5 * G * a * a,
                    self.vel[2] * a,
                ],
            ),
            Tipo::Magnesia => {
                let k = ARRASTRE * (1.0 - (-a / ARRASTRE).exp());
                add(
                    self.desde,
                    [
                        self.vel[0] * k,
                        self.vel[1] * k - ASIENTA * a,
                        self.vel[2] * k,
                    ],
                )
            }
        };
        (p[1] > 0.0).then_some(p)
    }
}

/// A tiny deterministic generator (SplitMix64, S. Vigna): the same seed, the same cloud.
struct Azar(u64);

impl Azar {
    fn sig(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in [a, b).
    fn entre(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.sig()
    }
}

/// How many of each per toy, before a scene leaves out the ones in its way (the same for both:
/// `fisico`).
pub const MAGNESIA_POR_MANO: usize = 60;
pub const GOTAS: usize = 60;

/// Where the drops leave from: this far from the head's centre (m), at least 0.10 m off its
/// surface (`designer`: a drop on the face hid the eyes).
pub const NUCA: f64 = 0.25;

/// Where an emitter is (m) and how fast it moves (m/s) when its particles leave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emisor {
    pub en: V3,
    pub vel: V3,
}

impl Emisor {
    /// Where it is `a` s later (it moves on in a straight line over the 0.12 s the
    /// particles take to leave).
    fn en(&self, a: f64) -> V3 {
        add(self.en, scale(self.vel, a))
    }

    /// A point of the toy moving with the rep: `punto(u)` is where it is at the rep's place `u`
    /// ∈ [0, 1]; the emitter is there at `u`, with its velocity (m/s) when the rep runs at `du`
    /// per second (a central difference, one-sided at the rep's ends).
    #[must_use]
    pub fn de(punto: impl Fn(f64) -> V3, u: f64, du: f64) -> Emisor {
        let h = 1e-4;
        let (a, b) = (punto((u - h).max(0.0)), punto((u + h).min(1.0)));
        let paso = (u + h).min(1.0) - (u - h).max(0.0);
        Emisor {
            en: punto(u),
            vel: scale(crate::kit::sub(b, a), du / paso),
        }
    }
}

/// The distance (px) from `p` to the segment `a`–`b` on the canvas: how far a particle is from a
/// mark drawn over the toys (the scenes leave out the ones in a mark's way).
#[must_use]
pub fn distancia_a_segmento(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let s = if l2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - s * dx).hypot(p.1 - a.1 - s * dy)
}

/// The cloud of one toy: chalk off each hand in `manos` from scene time `sale_magnesia`, drops
/// off the back half of the head (the nape, away from the face, which looks toward +z) from
/// `sale_gotas`, each leaving over the next 0.12 s from where its emitter is then and with the
/// emitter's velocity added to its own (`fisico`: a drop off a rising head rises with it, then
/// falls; nothing rises relative to its emitter). `semilla` picks the cloud; the two toys take
/// the same seed (their clouds are the same, each in its toy's world).
#[must_use]
pub fn nube(
    manos: &[Emisor],
    cabeza: Emisor,
    sale_magnesia: f64,
    sale_gotas: f64,
    semilla: u64,
) -> Vec<Particula> {
    let mut az = Azar(semilla);
    let mut v = Vec::new();
    for m in manos {
        for _ in 0..MAGNESIA_POR_MANO {
            let ang = az.entre(0.0, std::f64::consts::TAU);
            let rapidez = az.entre(0.4, 1.0);
            let tarde = az.entre(0.0, 0.12);
            let desde = add(
                m.en(tarde),
                [
                    az.entre(-0.03, 0.03),
                    az.entre(-0.03, 0.02),
                    az.entre(-0.03, 0.03),
                ],
            );
            let vel = add(
                m.vel,
                [
                    rapidez * ang.cos(),
                    -az.entre(0.5, 1.1),
                    rapidez * ang.sin(),
                ],
            );
            v.push(Particula {
                tipo: Tipo::Magnesia,
                desde,
                sale: sale_magnesia + tarde,
                vel,
                radio: az.entre(0.02, 0.03),
            });
        }
    }
    for k in 0..GOTAS {
        // fanned over the back half, from one side round the nape to the other (sin ≤ 0: −z)
        let ang = std::f64::consts::PI * (1.0 + (k as f64 + az.entre(0.0, 0.8)) / GOTAS as f64);
        let rapidez = az.entre(0.55, 1.1);
        let tarde = az.entre(0.0, 0.12);
        let desde = add(
            cabeza.en(tarde),
            [NUCA * ang.cos(), az.entre(-0.05, 0.06), NUCA * ang.sin()],
        );
        let vel = add(
            cabeza.vel,
            [
                rapidez * ang.cos(),
                -az.entre(0.0, 0.3),
                rapidez * ang.sin(),
            ],
        );
        v.push(Particula {
            tipo: Tipo::Gota,
            desde,
            sale: sale_gotas + tarde,
            vel,
            radio: az.entre(0.02, 0.025),
        });
    }
    v
}

/// Two toys' clouds, each already rid of the particles in its own way, cut to the same number
/// of each kind (the smaller of the two counts, at most `cupo` = (chalk, drops)), in their
/// order: the same kind and the same number on both (`fisico`).
#[must_use]
pub fn parejas(libres: [Vec<Particula>; 2], cupo: (usize, usize)) -> [Vec<Particula>; 2] {
    let de = |v: &[Particula], tipo: Tipo| v.iter().filter(|p| p.tipo == tipo).count();
    let tope = |tipo: Tipo, n: usize| n.min(de(&libres[0], tipo)).min(de(&libres[1], tipo));
    let (magnesia, gotas) = (tope(Tipo::Magnesia, cupo.0), tope(Tipo::Gota, cupo.1));
    libres.map(|v| {
        let mut out: Vec<Particula> = v
            .iter()
            .filter(|p| p.tipo == Tipo::Magnesia)
            .take(magnesia)
            .copied()
            .collect();
        out.extend(
            v.iter()
                .filter(|p| p.tipo == Tipo::Gota)
                .take(gotas)
                .copied(),
        );
        out
    })
}

/// The beads at scene time `t`: each a small low-poly sphere in `magnesia` or `gota`.
#[must_use]
pub fn objetos(nube: &[Particula], t: f64, magnesia: Material, gota: Material) -> Vec<Object> {
    let quieto = Track::hold(Motor3::identity());
    nube.iter()
        .filter_map(|p| {
            let c = p.en(t)?;
            let (forma, m) = match p.tipo {
                Tipo::Magnesia => (Shape::sphere(c, p.radio, 4, 2), magnesia),
                Tipo::Gota => (
                    Shape::sphere(c, p.radio, 6, 3).scaled([0.85, 1.25, 0.85], c),
                    gota,
                ),
            };
            Some(Object::mesh(forma.mesh(m)).with_track(quieto.clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUIETA: [f64; 3] = [0.0; 3];

    fn manos() -> [Emisor; 2] {
        [
            Emisor {
                en: [0.2, 2.3, 0.1],
                vel: QUIETA,
            },
            Emisor {
                en: [-0.2, 2.3, 0.1],
                vel: QUIETA,
            },
        ]
    }

    fn una() -> Vec<Particula> {
        nube(
            &manos(),
            Emisor {
                en: [0.0, 1.9, 0.0],
                vel: QUIETA,
            },
            6.5,
            6.9,
            7,
        )
    }

    /// The same seed is the same cloud; the count is per hand and per head.
    #[test]
    fn la_nube_es_determinista() {
        assert_eq!(una(), una());
        assert_eq!(una().len(), 2 * MAGNESIA_POR_MANO + GOTAS);
        assert_ne!(
            una(),
            nube(
                &manos(),
                Emisor {
                    en: [0.0, 1.9, 0.0],
                    vel: QUIETA
                },
                6.5,
                6.9,
                8
            )
        );
    }

    /// A drop off a rising head leaves with the head's velocity added to its own, from where
    /// the head is when it leaves, and then falls with g (`fisico`).
    #[test]
    fn la_gota_hereda_la_velocidad_de_la_cabeza() {
        let sube = [0.0, 0.85, 0.0];
        let quieta = una();
        let subiendo = nube(
            &manos(),
            Emisor {
                en: [0.0, 1.9, 0.0],
                vel: sube,
            },
            6.5,
            6.9,
            7,
        );
        for (a, b) in quieta
            .iter()
            .zip(&subiendo)
            .filter(|(a, _)| a.tipo == Tipo::Gota)
        {
            assert!((b.vel[1] - a.vel[1] - 0.85).abs() < 1e-12);
            let tarde = b.sale - 6.9;
            assert!((b.desde[1] - a.desde[1] - 0.85 * tarde).abs() < 1e-12);
            let y = |t: f64| b.en(b.sale + t).map(|q| q[1]).expect("above the floor");
            assert!(((y(0.1) - 2.0 * y(0.05) + y(0.0)) / 0.0025 + G).abs() < 1e-6);
        }
    }

    /// Nothing rises relative to its emitter (`fisico`): from a still emitter no particle is
    /// ever above where it left, and a drop falls with g.
    #[test]
    fn nada_sube_y_las_gotas_caen_con_g() {
        for p in una() {
            for k in 0..60 {
                if let Some(q) = p.en(p.sale + f64::from(k) * 0.01) {
                    assert!(q[1] <= p.desde[1] + 1e-12, "{p:?}");
                }
            }
            if p.tipo == Tipo::Gota {
                let y = |a: f64| p.en(p.sale + a).map(|q| q[1]);
                if let (Some(a), Some(b), Some(c)) = (y(0.0), y(0.05), y(0.1)) {
                    let acel = (c - 2.0 * b + a) / 0.0025;
                    assert!((acel + G).abs() < 1e-6, "{acel}");
                }
            }
        }
    }

    /// Before it leaves there is nothing; a frozen clock is a frozen cloud (the same objects
    /// at the same scene time).
    #[test]
    fn antes_de_salir_no_hay_y_congelada_no_se_mueve() {
        let n = una();
        assert!(n.iter().all(|p| p.en(p.sale - 0.01).is_none()));
        let m = Material::new(&[motoreel::Rgb::WHITE]).expect("ramp");
        assert_eq!(objetos(&n, 7.05, m, m).len(), objetos(&n, 7.05, m, m).len());
        assert!(!objetos(&n, 7.05, m, m).is_empty());
    }

    /// The drops leave from behind the face (z ≤ the head's centre), at least 0.10 m off a head
    /// of 0.145 m, and fly away from it.
    #[test]
    fn las_gotas_salen_de_la_nuca() {
        let cabeza = [0.0, 1.9, 0.0];
        for p in una().iter().filter(|p| p.tipo == Tipo::Gota) {
            let d = [p.desde[0] - cabeza[0], p.desde[2] - cabeza[2]];
            assert!(d[1] <= 1e-12 && d[0].hypot(d[1]) >= 0.245, "{p:?}");
            assert!(d[0] * p.vel[0] + d[1] * p.vel[2] > 0.0, "outward");
        }
    }

    /// A drop that reaches the floor is gone, not drawn under it.
    #[test]
    fn bajo_el_piso_no_hay() {
        let p = Particula {
            tipo: Tipo::Gota,
            desde: [0.0, 0.1, 0.0],
            sale: 0.0,
            vel: [0.0; 3],
            radio: 0.02,
        };
        assert!(p.en(0.1).is_some() && p.en(0.5).is_none());
    }
}
