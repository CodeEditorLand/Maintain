//! # StateAuthority::Model::Fact::Projection::Validate: validate one Projection row

/// Validates one Projection row: Component, Path, Role are required.
pub fn Fn(Body: &Projection) -> Result<(), String> {
	if Body.Component.trim().is_empty()
		|| Body.Path.trim().is_empty()
		|| Body.Role.trim().is_empty()
	{
		return Err(format!(
			"state-authority Projection: Component, Path, Role are required"
		));
	}

	Ok(())
}

use crate::Model::Fact::Projection::Struct::Struct as Projection;
