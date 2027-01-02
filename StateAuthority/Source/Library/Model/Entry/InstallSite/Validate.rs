//! # StateAuthority::Model::Entry::InstallSite::Validate: validate one InstallSite row

/// Validates one InstallSite row: Path, Symbol are required.
pub fn Fn(Body: &InstallSite) -> Result<(), String> {
	if Body.Path.trim().is_empty() || Body.Symbol.trim().is_empty() {
		return Err(format!(
			"state-authority InstallSite: Path, Symbol are required"
		));
	}

	Ok(())
}

use crate::Model::Entry::InstallSite::Struct::Struct as InstallSite;
