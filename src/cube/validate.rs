use crate::cube::model::{Color, Cube, CubieCube, CORNER_FACELETS, EDGE_FACELETS};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    DuplicateCenters(Color),
    InvalidColorCount { color: Color, found: usize },
    InvalidCornerPiece(usize),
    DuplicateCornerPiece,
    InvalidEdgePiece(usize),
    DuplicateEdgePiece,
    CornerTwistParity,
    EdgeFlipParity,
    PermutationParity,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::DuplicateCenters(c) => {
                write!(
                    f,
                    "Duplicate center color ({}) — all 6 centers must be different.",
                    c.name()
                )
            }
            ValidationError::InvalidColorCount { color, found } => {
                write!(
                    f,
                    "Expected 9 {} stickers (found {}).",
                    color.name(),
                    found
                )
            }
            ValidationError::InvalidCornerPiece(slot) => {
                let names = ["URF", "UFL", "ULB", "UBR", "DFR", "DLF", "DBL", "DRB"];
                let _ = CORNER_FACELETS[0];
                write!(
                    f,
                    "Corner at {} has an impossible color combination.",
                    names.get(*slot).copied().unwrap_or("?")
                )
            }
            ValidationError::DuplicateCornerPiece => {
                write!(f, "Two corner slots contain the exact same corner piece.")
            }
            ValidationError::InvalidEdgePiece(slot) => {
                let names = [
                    "UR", "UF", "UL", "UB", "DR", "DF", "DL", "DB", "FR", "FL", "BL", "BR",
                ];
                let _ = EDGE_FACELETS[0];
                write!(
                    f,
                    "Edge at {} has an impossible color combination.",
                    names.get(*slot).copied().unwrap_or("?")
                )
            }
            ValidationError::DuplicateEdgePiece => {
                write!(f, "Two edge slots contain the exact same edge piece.")
            }
            ValidationError::CornerTwistParity => {
                write!(
                    f,
                    "Corner twist parity invalid — one corner is twisted in place."
                )
            }
            ValidationError::EdgeFlipParity => {
                write!(
                    f,
                    "Edge flip parity invalid — one edge is flipped in place."
                )
            }
            ValidationError::PermutationParity => {
                write!(
                    f,
                    "Permutation parity invalid — two pieces are swapped."
                )
            }
        }
    }
}

impl std::error::Error for ValidationError {}

pub(crate) fn validate_cubie_parity(cc: &CubieCube) -> Result<(), ValidationError> {
    let co_sum: u32 = cc.co.iter().map(|&v| v as u32).sum();
    if co_sum % 3 != 0 {
        return Err(ValidationError::CornerTwistParity);
    }
    let eo_sum: u32 = cc.eo.iter().map(|&v| v as u32).sum();
    if eo_sum % 2 != 0 {
        return Err(ValidationError::EdgeFlipParity);
    }
    if cc.corner_parity() != cc.edge_parity() {
        return Err(ValidationError::PermutationParity);
    }
    Ok(())
}

/// Validate a 54-sticker cube state and return its `CubieCube` if solvable.
pub fn validate_cube(cube: &Cube) -> Result<CubieCube, ValidationError> {
    CubieCube::from_cube(cube)
}
