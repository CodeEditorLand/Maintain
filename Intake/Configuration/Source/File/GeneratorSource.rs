//! # Intake::File::GeneratorSource: the identity of the generator source
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<String>`: digest of every file under
//!   `Cargo.toml` and `Configuration/Source/`.
//!
//! ## Limits
//!
//! - One leaf of `Intake::File`; the parent module owns the shared contract.

/// The identity of the code that generated an artifact.
///
/// This is the generator's *source* identity: the digest of every file under
/// `Cargo.toml` and `Configuration/Source/`. It is not proof of the compiled
/// macro binary or of the toolchain that built it.
///
/// # Errors
///
/// Returns `Err` when a watch cannot be emitted, a path is a symlink, a path
/// is not UTF-8, or a file or directory cannot be read.
pub fn Fn(Root: &Path) -> Result<String> {
	let mut Parts: Vec<(String, String)> = Vec::new();

	for Each in ["Cargo.toml", "Configuration/Source"] {
		let Path = Root.join(Each);

		Compositional::Build::Build::BuildBuild::Emit_Watch(
			&Path.display().to_string(),
		)?;

		super::Walk::Fn(Root, &Path, &mut Parts)?;
	}

	Parts.sort();

	crate::Codec::Seal::Fn(&Parts)
}

use std::path::Path;

use crate::Contract::Result::ContractResultType as Result;
