//! SPEC-0023 §2.2: the rig helpers (R-0021's rig contract, shared by the anatomy example and
//! `motoreel-humano`). A correct use and a rejected one of each fallible function.

use motoreel::rig::{first_materials, joints, recolor, segment, Joint, RigError};
use motoreel::{Material, Mesh, MeshFace, Rgb};

const TSV: &str =
    "segment\tparent\tx\ty\tz\npelvis\t-\t0\t0.97\t0\nthigh_l\tpelvis\t0\t0.92\t-0.105\n\n";

#[test]
fn joints_reads_the_rig() {
    let j = joints(TSV).expect("a valid rig");
    assert_eq!(
        j,
        vec![
            Joint {
                segment: "pelvis".into(),
                parent: None,
                at: [0.0, 0.97, 0.0]
            },
            Joint {
                segment: "thigh_l".into(),
                parent: Some("pelvis".into()),
                at: [0.0, 0.92, -0.105]
            },
        ]
    );
}

#[test]
fn a_bad_row_is_an_error_with_its_number() {
    let tsv = "segment\tparent\tx\ty\tz\npelvis\t-\t0\t0.97\t0\nthigh_l\tpelvis\tx\t0.92\t0\n";
    assert_eq!(
        joints(tsv),
        Err(RigError::Row {
            number: 3,
            line: "thigh_l\tpelvis\tx\t0.92\t0".into()
        })
    );
    let short = "segment\tparent\tx\ty\tz\npelvis\t-\t0\t0.97\n";
    assert!(matches!(
        joints(short),
        Err(RigError::Row { number: 2, .. })
    ));
    assert!(RigError::Row {
        number: 3,
        line: "x".into()
    }
    .to_string()
    .contains('3'));
}

#[test]
fn segment_of_a_part() {
    assert_eq!(segment("forearm_r.radius"), "forearm_r");
    assert_eq!(segment("torso.scapula.001"), "torso");
    assert_eq!(segment("pelvis"), "pelvis");
}

#[test]
fn first_materials_by_object() {
    let obj = "o a.x\nv 0 0 0\nusemtl one\nf 1 1 1\nusemtl two\no b.y\nusemtl three\n";
    let m = first_materials(obj);
    assert_eq!(m.get("a.x").map(String::as_str), Some("one"));
    assert_eq!(m.get("b.y").map(String::as_str), Some("three"));
    assert_eq!(m.len(), 2);
}

#[test]
fn recolor_by_centroid() {
    let tone = |r: u8| Material::new(&[Rgb { r, g: 0, b: 0 }]).expect("one tone");
    let p = |x: f64, y: f64, z: f64| garust::pga::Point::new(x, y, z);
    // two triangles of a tetrahedron's hull, one above y = 0.5 by its centroid, one below
    let verts = vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(0.0, 0.0, 1.0),
    ];
    let faces = vec![
        MeshFace::new(vec![0, 2, 1], 0),
        MeshFace::new(vec![0, 1, 3], 0),
        MeshFace::new(vec![0, 3, 2], 0),
        MeshFace::new(vec![1, 2, 3], 0),
    ];
    let mesh = Mesh::new(verts, faces, vec![tone(9)]).expect("a tetrahedron");
    let out = recolor(&mesh, |c| if c[1] > 0.2 { tone(200) } else { tone(50) });
    assert_eq!(out.materials().len(), 2, "one material per distinct choice");
    assert_eq!(out.faces().len(), 4);
    assert_eq!(out.vertices().len(), 4);
}
