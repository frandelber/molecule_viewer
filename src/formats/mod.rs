pub mod mol;

use std::fmt;

/// Errors returned while parsing molecule files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MolError {
    UnexpectedEof(&'static str),
    UnsupportedVersion(String),
    InvalidCountsLine(String),
    InvalidAtomLine { line: usize, detail: String },
    InvalidBondLine { line: usize, detail: String },
}

impl fmt::Display for MolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MolError::UnexpectedEof(ctx) => write!(f, "unexpected end of file while reading {ctx}"),
            MolError::UnsupportedVersion(v) => {
                write!(f, "unsupported MOL version '{v}' (only V2000 is supported)")
            }
            MolError::InvalidCountsLine(line) => write!(f, "invalid V2000 counts line: '{line}'"),
            MolError::InvalidAtomLine { line, detail } => {
                write!(f, "invalid atom at line {line}: {detail}")
            }
            MolError::InvalidBondLine { line, detail } => {
                write!(f, "invalid bond at line {line}: {detail}")
            }
        }
    }
}

impl std::error::Error for MolError {}
