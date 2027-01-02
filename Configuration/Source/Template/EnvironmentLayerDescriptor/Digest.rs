//! # Template::EnvironmentLayerDescriptor::Digest: semantic input identity of the env descriptor
//!
//! ## Contract
//!
//! - `Version`: the semantic generator version prefix shared by every
//!   environment-descriptor output identity; bump when descriptor output
//!   semantics change.
//! - `Source(LandRoot) -> String`: semantic digest over the descriptor module
//!   directory and its barrel file through
//!   `Generator::Provenance::Digest::Declared::Inputs_Digest::Fn`, so any authored
//!   env key, value, inventory row, alias or renderer change invalidates every
//!   projected output slot.
//!
//! ## Limits
//!
//! - Owns input identity only; rendering and file projection stay in `Render`
//!   and `Project`.

/// The semantic generator version prefix shared by every environment-descriptor
/// output.
pub const Version: &str = "Maintain.Template.EnvironmentLayerDescriptor@1";

/// Semantic digest of the descriptor sources under `LandRoot`.
pub fn Source(LandRoot: &Path) -> String {
	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
		LandRoot,
		&[
			"Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor.rs",
			"Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor",
		],
	)
}

use std::path::Path;
