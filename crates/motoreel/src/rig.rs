//! R-0021's rig contract, read: the joints of `joints.tsv`, a part's segment, each object's
//! first material, and a mesh recoloured face by face (SPEC-0023 §2.2). Shared by the anatomy
//! example and `motoreel-humano`, so neither carries its own copy.

use std::collections::BTreeMap;

use crate::{Material, Mesh, MeshFace};

/// One row of `joints.tsv`: a segment, its parent (`None` for the root) and its joint (the
/// asset's frame, metres).
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub segment: String,
    pub parent: Option<String>,
    pub at: [f64; 3],
}

/// Why `joints.tsv` could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RigError {
    /// A row that is not `segment parent x y z` with three numbers: its line number (1-based,
    /// the header is line 1) and its text.
    Row { number: usize, line: String },
}

impl std::fmt::Display for RigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RigError::Row { number, line } => {
                write!(f, "joints.tsv line {number}: bad row {line:?}")
            }
        }
    }
}

impl std::error::Error for RigError {}

/// The rig's rows in file order (the root first, every parent before its children, as R-0021
/// writes them). The first line is a header; empty lines are skipped; a parent of `-` is none.
///
/// # Errors
/// [`RigError::Row`] for the first row without five tab-separated fields or with a coordinate
/// that is not a number.
pub fn joints(tsv: &str) -> Result<Vec<Joint>, RigError> {
    tsv.lines()
        .enumerate()
        .skip(1)
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            let c: Vec<&str> = l.split('\t').collect();
            let n = |k: usize| c.get(k).and_then(|s| s.trim().parse::<f64>().ok());
            match (c.len(), n(2), n(3), n(4)) {
                (5, Some(x), Some(y), Some(z)) => Ok(Joint {
                    segment: c[0].to_string(),
                    parent: (c[1] != "-").then(|| c[1].to_string()),
                    at: [x, y, z],
                }),
                _ => Err(RigError::Row {
                    number: i + 1,
                    line: l.to_string(),
                }),
            }
        })
        .collect()
}

/// The segment a part belongs to: `forearm_r.radius` → `forearm_r` (everything before the
/// first dot; a name without one is its own segment).
#[must_use]
pub fn segment(part: &str) -> &str {
    part.split('.').next().unwrap_or(part)
}

/// Each object's first `usemtl` name in an OBJ text, by object name.
#[must_use]
pub fn first_materials(obj: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut current: Option<String> = None;
    for l in obj.lines() {
        if let Some(o) = l.strip_prefix("o ") {
            current = Some(o.trim().to_string());
        } else if let (Some(m), Some(o)) = (l.strip_prefix("usemtl "), current.as_ref()) {
            out.entry(o.clone()).or_insert_with(|| m.trim().to_string());
        }
    }
    out
}

/// `mesh` with every face's material chosen by `choose`, given the face's centroid (the mean
/// of its vertices, euclidean): one material per distinct choice, in first-use order. Faces,
/// their order and the vertices are kept.
///
/// # Panics
/// Never: the vertices and faces are a valid mesh's, and every face's material index is one of
/// the materials it builds.
#[must_use]
pub fn recolor(mesh: &Mesh, choose: impl Fn([f64; 3]) -> Material) -> Mesh {
    let vs = mesh.vertices();
    let mut mats: Vec<Material> = Vec::new();
    let faces = mesh
        .faces()
        .iter()
        .map(|f| {
            let k = f.indices.len() as f64;
            let c = f.indices.iter().fold([0.0; 3], |a, &i| {
                let (x, y, z) = vs[i].to_euclidean();
                [a[0] + x / k, a[1] + y / k, a[2] + z / k]
            });
            let m = choose(c);
            let i = mats.iter().position(|x| *x == m).unwrap_or_else(|| {
                mats.push(m);
                mats.len() - 1
            });
            MeshFace::new(f.indices.clone(), i)
        })
        .collect();
    Mesh::new(vs.to_vec(), faces, mats)
        .unwrap_or_else(|e| panic!("a recoloured valid mesh is valid: {e}"))
}
