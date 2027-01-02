//! # StateAuthority::Model::Fact::ServiceUpstream::Validate: validate one ServiceUpstream row

/// Validates one ServiceUpstream row: Table, ID, Symbol, Module are required.
pub fn Fn(Body: &ServiceUpstream) -> Result<(), String> {
	if Body.Table.trim().is_empty()
		|| Body.ID.trim().is_empty()
		|| Body.Symbol.trim().is_empty()
		|| Body.Module.trim().is_empty()
	{
		return Err(format!(
			"state-authority ServiceUpstream: Table, ID, Symbol, Module are required"
		));
	}

	Ok(())
}

use crate::Model::Fact::ServiceUpstream::Struct::Struct as ServiceUpstream;
