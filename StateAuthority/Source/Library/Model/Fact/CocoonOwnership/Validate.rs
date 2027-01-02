//! # StateAuthority::Model::Fact::CocoonOwnership::Validate: validate one CocoonOwnership row

/// Validates one CocoonOwnership row: Source, Set are required.
pub fn Fn(Body: &CocoonOwnership) -> Result<(), String> {
	if Body.Source.trim().is_empty() || Body.Set.trim().is_empty() {
		return Err(format!(
			"state-authority CocoonOwnership: Source, Set are required"
		));
	}

	Ok(())
}

use crate::Model::Fact::CocoonOwnership::Struct::Struct as CocoonOwnership;
