//! Helpers of R-0023's tests: SHA-256 (FIPS 180-4) and FNV-1a 64 written out, so the crate's
//! dependency graph stays `motoreel` and `garust` (SPEC-0023 §6); the reference file's reader;
//! the convex-hull geometry the containment and separation tests use; the neutral looks and the
//! golden frame R-0023 and R-0029 share.

#![allow(dead_code)]

use std::fs;
use std::path::Path;

use garust::{Motor3, Pga3};
use motoreel::{
    Camera, Faceted, Layer, Light, Look, Material, Mesh, Object, PpmSink, Rgb, Scene, Shape,
};
use motoreel_humano::{
    contornos, figura_en, Ajuste, Angulos, Base, Capas, Carne, Fondo, Grupo, Huesos, Lado, Manos,
    Ropa, Variante,
};

/// SHA-256 of `data`, as lowercase hex (FIPS 180-4).
#[must_use]
pub fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// FNV-1a, 64 bits, as rotorf-sico's exporter writes it.
pub struct Fnv(pub u64);

impl Fnv {
    #[must_use]
    pub fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    pub fn bytes(&mut self, b: &[u8]) {
        for x in b {
            self.0 ^= u64::from(*x);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    pub fn f(&mut self, v: f64) {
        self.bytes(&v.to_bits().to_le_bytes());
    }
    pub fn u(&mut self, v: usize) {
        self.bytes(&(v as u64).to_le_bytes());
    }
}

fn capa(l: Layer) -> u8 {
    match l {
        Layer::Solid => 0,
        Layer::Skin => 1,
        Layer::Inner => 2,
    }
}

/// The exporter's hash of a sequence of objects (rotorf-sico, `referencia_humano.rs`).
#[must_use]
pub fn hash(objetos: &[Object]) -> u64 {
    let mut h = Fnv::new();
    h.u(objetos.len());
    for o in objetos {
        match &o.shape {
            Shape::Mesh(m) => {
                h.bytes(&[1]);
                h.u(m.vertices().len());
                for v in m.vertices() {
                    let (x, y, z) = v.to_euclidean();
                    h.f(x);
                    h.f(y);
                    h.f(z);
                }
                h.u(m.faces().len());
                for f in m.faces() {
                    h.u(f.indices.len());
                    for i in &f.indices {
                        h.u(*i);
                    }
                    h.u(f.material);
                }
                h.u(m.materials().len());
                for mat in m.materials() {
                    for t in mat.tones() {
                        h.bytes(&[t.r, t.g, t.b]);
                    }
                    h.f(mat.opacity());
                    h.bytes(&[capa(mat.layer())]);
                }
            }
            _ => h.bytes(&[0]),
        }
        for fila in o.track.eval(0.0).to_matrix() {
            for v in fila {
                h.f(v);
            }
        }
    }
    h.0
}

/// A one-tone material of a literal colour, in `layer`.
#[must_use]
pub fn neutro(r: u8, g: u8, b: u8, layer: Layer) -> Material {
    Material::new(&[Rgb { r, g, b }])
        .expect("one tone")
        .with_layer(layer)
}

/// A point's euclidean coordinates.
#[must_use]
pub fn xyz(p: &garust::pga::Point) -> [f64; 3] {
    let (x, y, z) = p.to_euclidean();
    [x, y, z]
}

/// Each face's plane, wound outward: a point on it and its unit normal.
#[must_use]
pub fn planos(m: &Mesh) -> Vec<([f64; 3], [f64; 3])> {
    let vs: Vec<[f64; 3]> = m.vertices().iter().map(xyz).collect();
    m.faces()
        .iter()
        .map(|f| {
            let (a, b, c) = (vs[f.indices[0]], vs[f.indices[1]], vs[f.indices[2]]);
            let (u, v) = (
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
            );
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            (a, [n[0] / l, n[1] / l, n[2] / l])
        })
        .collect()
}

/// How far `q` is outside the convex hull `m` (m; negative inside).
#[must_use]
pub fn fuera(m: &Mesh, q: [f64; 3]) -> f64 {
    planos(m)
        .into_iter()
        .map(|(a, n)| n[0] * (q[0] - a[0]) + n[1] * (q[1] - a[1]) + n[2] * (q[2] - a[2]))
        .fold(f64::MIN, f64::max)
}

/// A closed mesh's signed volume (positive when wound outward).
#[must_use]
pub fn volumen(m: &Mesh) -> f64 {
    let vs: Vec<[f64; 3]> = m.vertices().iter().map(xyz).collect();
    let cruz = |u: [f64; 3], v: [f64; 3]| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    m.faces()
        .iter()
        .map(|f| {
            let (a, b, c) = (vs[f.indices[0]], vs[f.indices[1]], vs[f.indices[2]]);
            let x = cruz(b, c);
            (a[0] * x[0] + a[1] * x[1] + a[2] * x[2]) / 6.0
        })
        .sum()
}

/// The axis-aligned box of a mesh.
#[must_use]
pub fn caja(m: &Mesh) -> ([f64; 3], [f64; 3]) {
    m.vertices()
        .iter()
        .map(xyz)
        .fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), q| {
            (
                [lo[0].min(q[0]), lo[1].min(q[1]), lo[2].min(q[2])],
                [hi[0].max(q[0]), hi[1].max(q[1]), hi[2].max(q[2])],
            )
        })
}

/// The reference file exported from rotorf-sico, as (key, values) lines.
#[must_use]
pub fn referencia() -> Vec<(String, Vec<String>)> {
    include_str!("../golden/r0023_fbf_reference.txt")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let w: Vec<String> = l.split_whitespace().map(str::to_owned).collect();
            (w[0].clone(), w[1..].to_vec())
        })
        .collect()
}

/// A hex `to_bits` back to its `f64`.
#[must_use]
pub fn bits(hex: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(hex, 16).expect("hex bits"))
}

#[test]
fn sha256_test_vectors() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

/// The neutral looks of rotorf-sico's exporter (the same literal colours).
pub fn ropa() -> Ropa {
    Ropa {
        piel: neutro(100, 150, 200, Layer::Skin),
        short: neutro(40, 50, 90, Layer::Skin),
        tenis: neutro(230, 230, 230, Layer::Skin),
        tinta: neutro(10, 10, 20, Layer::Skin),
        hueso_rayos: neutro(220, 240, 250, Layer::Inner),
    }
}

pub fn carne() -> Carne {
    Carne {
        musculo: neutro(190, 80, 80, Layer::Skin),
        sombra: neutro(120, 40, 50, Layer::Skin),
        carga: neutro(250, 140, 30, Layer::Skin),
        hueso: neutro(160, 170, 200, Layer::Skin),
        neutro: neutro(150, 155, 170, Layer::Skin),
    }
}

/// A variant's figure half out of its skin, the glute lit, from a three-quarter view: one PPM.
pub fn cuadro_de(variante: Variante, nombre: &str) -> Vec<u8> {
    let p = Angulos::new(
        Ajuste::new(Base::del_cuerpo_de(variante), None, None),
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
