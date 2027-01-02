//! # Tools::TauriSurface::Constant::Artifact::RegenerateCommand: the one command that regenerates every artefact.
//!
//! ## Contract
//!
//! - `Const`: The one command that regenerates every artefact.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The one command that regenerates every artefact.
pub const Const: &str =
	"cargo run -q -p Maintain -- Tools TauriSurface Generate";
