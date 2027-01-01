//! # Intake::Contract::ArtifactLimit: the largest exported artifact
//!
//! ## Contract
//!
//! - `Const:usize`: the largest generated artifact a caller may export.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Contract`; the parent module owns the shared
//!   contract.

/// The largest generated artifact a caller may export.
pub const Const: usize = 4 * 1024 * 1024;
