//! The human figure (R-0023): a faceted body of real proportions in rigid segments, with its
//! muscle groups and its skeleton under the skin, fitted to a person's lengths ([`Ajuste`]),
//! posed in the sagittal plane ([`Sagital`]) or by joint angles ([`Angulos`]), and drawn by
//! layers ([`figura_en`]). The contract is `docs/human-figure.md`.
//!
//! Every function works on an embedded body: the heroic one, [`cuerpo`], unless a [`Base`] or a
//! pose names the other [`Variante`] (R-0029). The API is in Spanish (R-0023 OQ-2); nothing is
//! re-exported into `motoreel`.

mod ajuste;
mod angulos;
mod capas;
mod cuerpo;
mod error;
mod postura;
mod sagital;

pub use ajuste::{Ajuste, Base, Medidas, TramosBrazo};
pub use angulos::{Angulos, Manos};
pub use capas::{
    contornos, figura_en, Capas, Carne, Fondo, Grupo, Huesos, Ropa, APAGA, TINTA_SE_VA,
};
pub use cuerpo::{cuerpo, cuerpo_de, Cuerpo, Variante};
pub use error::{ErrorCuerpo, ErrorMedidas, ErrorPose};
pub use postura::{mover, piel, Lado, Postura};
pub use sagital::{Brazos, PoseSagital, Sagital, P2};
