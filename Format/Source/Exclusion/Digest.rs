//! # Format::Exclusion::Digest: semantic input identity of the exclusion descriptor
//!
//! ## Contract
//!
//! - `Version`: the semantic generator version prefix shared by the exclusion
//!   mirror outputs.
//! - `Source(LandRoot) -> String`: semantic digest over the descriptor module
//!   directory and its barrel file through
//!   `Generator::Provenance::Digest::Declared::Inputs_Digest::Fn`, so any rule or
//!   renderer change invalidates the mirror cache slot.
//!
//! ## Limits
//!
//! - Owns input identity only; rendering and projection stay in `Render` and
//!   `Project`.

/// The semantic generator version prefix shared by every exclusion mirror
/// output.
pub const Version: &str = "Maintain.Format.Exclusion@1";

/// Semantic digest of the exclusion descriptor sources under `LandRoot`.
pub fn Source(LandRoot: &Path) -> String {
	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
		LandRoot,
		&[
			"Element/Maintain/Format/Source/Exclusion.rs",
			"Element/Maintain/Format/Source/Exclusion",
		],
	)
}

use std::path::Path;
