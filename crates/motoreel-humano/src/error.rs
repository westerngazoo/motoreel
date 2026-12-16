//! The crate's typed errors: a body that does not load, a length that does not fit, a pose that
//! cannot be drawn (SPEC-0023 §2.3, §2.5, §2.6).

use std::fmt;

use motoreel::rig::RigError;
use motoreel::ObjError;

/// Why [`crate::Cuerpo::parse`] rejected a body.
#[derive(Debug)]
pub enum ErrorCuerpo {
    /// One of the three OBJ files did not parse.
    Obj {
        archivo: &'static str,
        error: ObjError,
    },
    /// `joints.tsv` has a row that does not read.
    Rig(RigError),
    /// The rig lacks a segment the crate reads by name.
    FaltaJunta { segmento: &'static str },
}

impl fmt::Display for ErrorCuerpo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorCuerpo::Obj { archivo, error } => write!(f, "{archivo}: {error}"),
            ErrorCuerpo::Rig(e) => write!(f, "joints.tsv: {e}"),
            ErrorCuerpo::FaltaJunta { segmento } => {
                write!(f, "joints.tsv has no row for `{segmento}`")
            }
        }
    }
}

impl std::error::Error for ErrorCuerpo {}

/// Why a length of the fit was rejected; `campo` names the argument.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ErrorMedidas {
    /// NaN or infinite.
    NoFinito { campo: &'static str, valor: f64 },
    /// Zero or negative.
    NoPositivo { campo: &'static str, valor: f64 },
    /// Outside 0.5× to 2× the asset's own length.
    FueraDeRango { campo: &'static str, valor: f64 },
}

impl fmt::Display for ErrorMedidas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorMedidas::NoFinito { campo, valor } => {
                write!(f, "`{campo}` is not finite ({valor})")
            }
            ErrorMedidas::NoPositivo { campo, valor } => {
                write!(f, "`{campo}` is not positive ({valor} m)")
            }
            ErrorMedidas::FueraDeRango { campo, valor } => write!(
                f,
                "`{campo}` is outside 0.5x to 2x the asset's own length ({valor} m)"
            ),
        }
    }
}

impl std::error::Error for ErrorMedidas {}

/// Why a pose was rejected.
#[derive(Clone, Debug, PartialEq)]
pub enum ErrorPose {
    /// A number of the pose is NaN or infinite.
    NoFinito { campo: &'static str },
    /// Two points that must be apart are within 1 mm.
    Coinciden { de: &'static str, a: &'static str },
    /// `Brazos::Rectos` with a zero direction, or `Brazos::AgarreHacia` with a zero `codo`.
    SinDireccion,
    /// `Brazos::AgarreCodoBajo` with no elbow under the grip that joins the upper arm and the
    /// forearm at their lengths (the grip too far ahead, too near or too far), or with two that
    /// tie (the grip along the branch's hint: `two_link_joint`'s `HintAlongAxis`).
    SinCodoBajo,
    /// `Brazos::AgarreHacia` with a grip the upper arm and the forearm cannot join at their
    /// lengths (farther than both, nearer than they fold to), or with a direction that names no
    /// side of the shoulder-to-grip line (along it).
    SinCodoHacia,
    /// A turn names a segment the rig does not have.
    Segmento { segmento: String },
    /// A turn names a segment twice.
    Repetido { segmento: String },
    /// A turn names a segment with no parts to turn (a grip).
    SinPartes { segmento: String },
    /// A turn's motor moves the origin: it is not a rotor about it.
    NoEsRotor { segmento: String },
}

impl fmt::Display for ErrorPose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorPose::NoFinito { campo } => write!(f, "`{campo}` is not finite"),
            ErrorPose::Coinciden { de, a } => {
                write!(f, "`{de}` and `{a}` are less than 1 mm apart")
            }
            ErrorPose::SinDireccion => write!(f, "the arms need a direction that is not zero"),
            ErrorPose::SinCodoBajo => {
                write!(f, "no elbow under the grip joins the arm's two lengths")
            }
            ErrorPose::SinCodoHacia => write!(
                f,
                "no elbow toward the given side joins the arm's two lengths to the grip"
            ),
            ErrorPose::Segmento { segmento } => write!(f, "the rig has no segment `{segmento}`"),
            ErrorPose::Repetido { segmento } => write!(f, "segment `{segmento}` is turned twice"),
            ErrorPose::SinPartes { segmento } => {
                write!(f, "segment `{segmento}` has no parts to turn")
            }
            ErrorPose::NoEsRotor { segmento } => write!(
                f,
                "the turn of `{segmento}` moves the origin: not a rotor about it"
            ),
        }
    }
}

impl std::error::Error for ErrorPose {}
