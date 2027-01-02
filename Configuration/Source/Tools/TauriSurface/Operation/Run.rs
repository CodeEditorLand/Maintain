//! # Tools::TauriSurface::Operation::Run: run one `TauriSurface` operation; returns the process exit code.
//!
//! ## Contract
//!
//! - `Fn`: Run one `TauriSurface` operation; returns the process exit code.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Run one `TauriSurface` operation; returns the process exit code.
///
/// # Errors
///
/// Returns a rendered message when the descriptor or an input cannot be read
/// or parsed.
pub fn Fn(
	Root: &std::path::Path,

	Operation: Verb::Enum::Enum,
) -> Result<i32, String> {
	match Operation {
		Verb::Enum::Enum::Generate { Check } => Generate(Root, Check),

		Verb::Enum::Enum::Verify => Ok(Verify(Root)),

		Verb::Enum::Enum::Certificate { Out } => Certificate(Root, Out),
	}
}

use crate::Tools::TauriSurface::{
	Operation::{
		Certificate::Fn as Certificate,
		Generate::Fn as Generate,
		Verify::Fn as Verify,
	},
	Validation::Check::Fn as Check,
	Verb,
};
