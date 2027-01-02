//! # StateAuthority::Model::Entry::Mirror::Validate: validate one Mirror row

/// Validates one Mirror row: Path, Symbol, Status are required.
pub fn Fn(Body: &Mirror) -> Result<(), String> {
	if Body.Path.trim().is_empty()
		|| Body.Symbol.trim().is_empty()
		|| Body.Status.trim().is_empty()
	{
		return Err(format!(
			"state-authority Mirror: Path, Symbol, Status are required"
		));
	}

	Ok(())
}

use crate::Model::Entry::Mirror::Struct::Struct as Mirror;
