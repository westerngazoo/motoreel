//! The figure drawn by layers (SPEC-0023 §2.7; fbf's `humano_capas`, the materials from the
//! caller): the skin, the muscle groups and the skeleton.
//!
//! **What the layers say.** Where each group and bone sits, to the eye's scale: convex faceted
//! volumes on rigid segments. Nothing bulges, stretches or slides when a joint turns, and a
//! group lit ([`Capas::enciende`]) is never «activation»: nothing here computes a muscle's force.
//!
//! **The finishes.** Muscles are [`motoreel::Layer::Skin`]: outside they show once the skin is
//! peeled, and under the x-ray they turn to glass with it. The bones are drawn one of two ways
//! ([`Huesos`]): the landmarks seen, like any surface, on a figure without its skin; or all of
//! them [`motoreel::Layer::Inner`], hidden outside and lit under the x-ray.
//!
//! **The order with the muscles on.** A landmark and a muscle never touch, and a face plane of
//! one has the other wholly on its far side whenever they are neighbours, so motoreel orders
//! them exactly from any camera. The bones under a muscle cross its hull, which no order of
//! whole objects can paint: with the muscles on they are left out.
//!
//! **The composition contract.** A scene adds [`contornos`], then one empty edges object (which
//! ends their depth group), then its own set and [`figura_en`]. `figura_en` returns the inside
//! (bones per [`Huesos`], then muscles), the skin, the scene's `con`; then, each after an empty
//! edges object, the skin's pelvis (when [`Postura::pelvis_encima`]), the neck and the head.

use motoreel::{rig, Material, Mesh, MeshError, Object, Peel};

use crate::cuerpo::cuerpo;
use crate::postura::{mover, piel, Postura};

/// The material of a bone that shows with the muscles on.
const VISTO: &str = "inner_landmark";

/// The skin's materials, by the asset's names: `skin_blue` → `piel`, `skin_shorts` → `short`,
/// `skin_shoe` → `tenis`, `skin_ink` → `tinta`; and the x-ray's bone (`Huesos::Rayos`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ropa {
    pub piel: Material,
    pub short: Material,
    pub tenis: Material,
    pub tinta: Material,
    pub hueso_rayos: Material,
}

/// The looks of what is under the skin when it is seen from outside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carne {
    /// A muscle at rest.
    pub musculo: Material,
    /// The muscle's shadow tone, flat: what the other groups go toward while one is lit.
    pub sombra: Material,
    /// The colour a lit group goes toward.
    pub carga: Material,
    /// The landmarks' bone with the muscles on.
    pub hueso: Material,
    /// The groups without data ([`Fondo::SinDato`]): a neutral that is no level of the scale.
    pub neutro: Material,
}

/// A muscle group a scene can light. Each is a region of the figure, not one muscle
/// ([`Grupo::material`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grupo {
    Deltoides,
    Pectoral,
    Dorsal,
    Trapecio,
    Biceps,
    Triceps,
    Antebrazo,
    Abdomen,
    Gluteo,
    Cuadriceps,
    Isquiotibiales,
    Pantorrilla,
}

impl Grupo {
    /// Every group, in the order above.
    pub const TODOS: [Grupo; 12] = [
        Grupo::Deltoides,
        Grupo::Pectoral,
        Grupo::Dorsal,
        Grupo::Trapecio,
        Grupo::Biceps,
        Grupo::Triceps,
        Grupo::Antebrazo,
        Grupo::Abdomen,
        Grupo::Gluteo,
        Grupo::Cuadriceps,
        Grupo::Isquiotibiales,
        Grupo::Pantorrilla,
    ];

    /// The group's material name in `muscle.obj`: `muscle_biceps` is the front of the upper arm
    /// (the elbow's flexors), `muscle_quads` the front of the thigh up to the groin (see
    /// `docs/human-figure.md` for every region).
    #[must_use]
    pub fn material(self) -> &'static str {
        match self {
            Grupo::Deltoides => "muscle_deltoid",
            Grupo::Pectoral => "muscle_pec",
            Grupo::Dorsal => "muscle_lat",
            Grupo::Trapecio => "muscle_traps",
            Grupo::Biceps => "muscle_biceps",
            Grupo::Triceps => "muscle_triceps",
            Grupo::Antebrazo => "muscle_forearm",
            Grupo::Abdomen => "muscle_abs",
            Grupo::Gluteo => "muscle_glutes",
            Grupo::Cuadriceps => "muscle_quads",
            Grupo::Isquiotibiales => "muscle_hamstrings",
            Grupo::Pantorrilla => "muscle_calves",
        }
    }
}

/// How the skeleton is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Huesos {
    /// Left out.
    Ninguno,
    /// The landmarks only (`inner_landmark`), as any surface, in [`Carne::hueso`].
    Vistos,
    /// The whole skeleton in [`Ropa::hueso_rayos`], `Layer::Inner`: hidden by the outside
    /// finish, lit under the x-ray.
    Rayos,
}

/// What to draw of the figure at one instant. Out-of-range levels are clamped, never an error.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capas {
    /// The skin: `Some(0.0)` whole, `Some(u)` peeled at `u` ∈ (0, 1) (its ink hulls fade over the
    /// first [`TINTA_SE_VA`], then it opens in facets, head first), `None` or `Some(1.0)` gone.
    pub piel: Option<f64>,
    /// The muscles' opacity, clamped to [0, 1]; at 0 they are left out.
    pub musculo: f64,
    /// Up to three groups lit toward [`Carne::carga`], each to its own level (clamped to
    /// [0, 1]): a limb's group on the working side when the pose has one, on both otherwise.
    /// A level is a fade, or the moment at the joint the group extends over one scale; never
    /// activation (`docs/human-figure.md`).
    pub enciende: [Option<(Grupo, f64)>; 3],
    pub hueso: Huesos,
    /// What the groups not lit look like ([`Fondo`]).
    pub fondo: Fondo,
}

/// The groups not lit while others are. Levels and opacities are clamped to [0, 1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fondo {
    /// Toward [`Carne::sombra`] by [`APAGA`] times the brightest lit level.
    Apaga,
    /// Toward [`Carne::sombra`] by this level, the lit groups too at level 0: figures compared
    /// side by side share one.
    Sombra(f64),
    /// They carry no data (a scale colours the lit groups): [`Carne::neutro`] at this opacity
    /// times the muscles', so they never read as a level of the scale and the lit groups show
    /// through them. The lit groups go from [`Carne::musculo`] to [`Carne::carga`].
    SinDato(f64),
}

impl Capas {
    /// These layers with `grupo` lit to `k`, in the first free slot (none free: unchanged).
    #[must_use]
    pub fn con(self, grupo: Grupo, k: f64) -> Capas {
        let mut c = self;
        if let Some(libre) = c.enciende.iter_mut().find(|e| e.is_none()) {
            *libre = Some((grupo, k));
        }
        c
    }

    /// The figure as from outside: its whole skin, nothing under it.
    pub const PIEL: Capas = Capas {
        piel: Some(0.0),
        musculo: 0.0,
        enciende: [None; 3],
        hueso: Huesos::Ninguno,
        fondo: Fondo::Apaga,
    };
    /// No skin: the muscles, and the bones that show with them.
    pub const MUSCULO: Capas = Capas {
        piel: None,
        musculo: 1.0,
        enciende: [None; 3],
        hueso: Huesos::Vistos,
        fondo: Fondo::Apaga,
    };
    /// For the x-ray finish: no skin, the muscles as glass, the skeleton lit.
    pub const RAYOS: Capas = Capas {
        hueso: Huesos::Rayos,
        ..Capas::MUSCULO
    };
}

/// How far the other groups go toward the shadow while one is lit to 1.
pub const APAGA: f64 = 0.25;

/// How much of the skin's opening (of [`Capas::piel`]'s 0 to 1) its ink hulls take to go: they
/// fade first, all together, and only then does the first facet of skin lift.
pub const TINTA_SE_VA: f64 = 0.14;

/// The side suffix (`l`, `r`) of a limb's part; `None` for the trunk's.
fn lado_de(parte: &str) -> Option<&'static str> {
    let seg = rig::segment(parte);
    ["l", "r"]
        .into_iter()
        .find(|l| seg.strip_suffix(l).is_some_and(|s| s.ends_with('_')))
}

/// How the skin opens: each facet lifts 6 cm along its normal and fades, head first, the feet
/// starting 0.4 of the way in.
fn pelado() -> Peel {
    Peel::new(0.06, [0.0, 1.0, 0.0], (1.82, 0.0), 0.4)
        .unwrap_or_else(|e| panic!("constant arguments make a valid peel: {e}"))
}

fn opaco(m: Material, a: f64) -> Material {
    m.with_opacity(a)
        .unwrap_or_else(|e| panic!("an opacity clamped to [0, 1]: {e}"))
}

/// The body's ink hulls posed by `p`, with the skin at `piel` ([`Capas::piel`]): whole with a
/// whole skin, fading together over the first [`TINTA_SE_VA`] of its opening, none after. A
/// scene paints them first, then one empty edges object (the module's composition contract).
///
/// # Errors
/// The [`MeshError`] of a part moved by `p.al_mundo`.
pub fn contornos(
    ropa: &Ropa,
    p: &dyn Postura,
    piel_en: Option<f64>,
) -> Result<Vec<Object>, MeshError> {
    let Some(a) = piel_en
        .map(|u| 1.0 - (u / TINTA_SE_VA).clamp(0.0, 1.0))
        .filter(|a| *a > 0.0)
    else {
        return Ok(Vec::new());
    };
    let tinta = opaco(ropa.tinta, a);
    Ok(piel(ropa, p, true)?
        .into_iter()
        .map(|(_, malla, pista)| {
            Object::mesh(if a < 1.0 {
                rig::recolor(&malla, |_| tinta)
            } else {
                malla
            })
            .with_track(pista)
        })
        .collect())
}

/// The figure in pose `p`, drawn by layers `c` in the looks `ropa` and `carne`, with the objects
/// `con` (what it holds or leans on) in the body's depth group, without its ink hulls
/// ([`contornos`]). See the module's composition contract for the order.
///
/// A limit a scene plans for: the skin's parts cross at the joints, so two of them have no order
/// of their own and their order changes with the camera; as the skin opens, a part's order also
/// changes when its first facet lifts. Hold the camera still from the start of the opening until
/// every part's facets are lifting.
///
/// # Errors
/// The [`MeshError`] of a part moved by `p.al_mundo`.
pub fn figura_en(
    ropa: &Ropa,
    carne: &Carne,
    p: &dyn Postura,
    c: Capas,
    con: Vec<Object>,
) -> Result<Vec<Object>, MeshError> {
    let d = cuerpo();
    // the body, then the skin's pelvis if the pose asks, the neck and the head: each a batch
    let mut lotes: [Vec<Object>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let lote = |seg: &str| match seg {
        "neck" => 2,
        "head" => 3,
        _ => 0,
    };
    let lote_piel = |seg: &str| {
        if seg == "pelvis" && p.pelvis_encima() {
            1
        } else {
            lote(seg)
        }
    };
    let mut pon = |parte: &str, malla: Mesh| -> Result<(), MeshError> {
        let seg = rig::segment(parte);
        lotes[lote(seg)]
            .push(Object::mesh(mover(&malla, |q| p.al_mundo(seg, q))?).with_track(p.pista(seg)));
        Ok(())
    };
    let atar = |e: motoreel::ObjError| -> Vec<(String, Mesh)> {
        panic!("the embedded layers bind every name: {e}")
    };
    // the inside first: the depth order draws a part enclosed in another under it
    match c.hueso {
        Huesos::Ninguno => {}
        Huesos::Rayos => {
            for (parte, malla) in d
                .hueso
                .meshes(|_| Some(ropa.hueso_rayos))
                .unwrap_or_else(atar)
            {
                pon(&parte, malla)?;
            }
        }
        // recoloured: the loader reads the layer off the material's name (`inner_…` is
        // `Layer::Inner` whatever it is bound to, R-0020)
        Huesos::Vistos => {
            for (parte, malla) in d.hueso.meshes(|_| Some(carne.hueso)).unwrap_or_else(atar) {
                if d.nombres.get(&parte).is_some_and(|n| n == VISTO) {
                    pon(&parte, rig::recolor(&malla, |_| carne.hueso))?;
                }
            }
        }
    }
    let opacidad = c.musculo.clamp(0.0, 1.0);
    if opacidad > 0.0 {
        let velado = |x: Material| opaco(x, opacidad);
        let lit: Vec<(&str, f64)> = c
            .enciende
            .iter()
            .flatten()
            .map(|(g, k)| (g.material(), k.clamp(0.0, 1.0)))
            .collect();
        let mayor = match c.fondo {
            Fondo::Apaga => APAGA * lit.iter().map(|(_, k)| *k).fold(0.0, f64::max),
            Fondo::Sombra(f) => f.clamp(0.0, 1.0),
            Fondo::SinDato(_) => 0.0,
        };
        let resto = match c.fondo {
            Fondo::SinDato(a) => opaco(carne.neutro, opacidad * a.clamp(0.0, 1.0)),
            Fondo::Apaga | Fondo::Sombra(_) => velado(carne.musculo.mix(&carne.sombra, mayor)),
        };
        let trabaja = p.lado().map(crate::postura::Lado::sufijo);
        for (parte, malla) in d.musculo.meshes(|_| Some(resto)).unwrap_or_else(atar) {
            let de_lado = lado_de(&parte).is_none_or(|l| trabaja.is_none_or(|t| l == t));
            let nivel = lit
                .iter()
                .find(|(g, _)| de_lado && d.nombres.get(&parte).is_some_and(|n| n == g))
                .map(|(_, k)| *k);
            pon(
                &parte,
                match nivel {
                    Some(k) => rig::recolor(&malla, |_| {
                        velado(
                            carne
                                .musculo
                                .mix(&carne.sombra, mayor * (1.0 - k))
                                .mix(&carne.carga, k),
                        )
                    }),
                    None => malla,
                },
            )?;
        }
    }
    let piel_en = c.piel.map(|u| u.clamp(0.0, 1.0)).filter(|u| *u < 1.0);
    if let Some(u) = piel_en {
        let alza = pelado();
        // the skin starts to open once its ink hulls are gone ([`contornos`])
        let u = ((u - TINTA_SE_VA) / (1.0 - TINTA_SE_VA)).max(0.0);
        for (seg, malla, pista) in piel(ropa, p, false)? {
            let malla = if u > 0.0 {
                alza.apply(&malla, u)
                    .unwrap_or_else(|e| panic!("a valid mesh peels: {e}"))
            } else {
                malla
            };
            lotes[lote_piel(&seg)].push(Object::mesh(malla).with_track(pista));
        }
    }
    let [cuerpo_, pelvis, cuello, cabeza] = lotes;
    let mut out = cuerpo_;
    out.extend(con);
    // an object that is not a mesh ends a depth group
    for lote in [pelvis, cuello, cabeza] {
        if !lote.is_empty() {
            out.push(Object::edges(Vec::new()));
            out.extend(lote);
        }
    }
    Ok(out)
}
