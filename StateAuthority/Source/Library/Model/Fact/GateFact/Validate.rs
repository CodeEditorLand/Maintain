//! # StateAuthority::Model::Fact::GateFact::Validate: validate one GateFact row

/// Validates one GateFact row: Symbol are required.
pub fn Fn(Body: &GateFact) -> Result<(), String> {
	if Body.Symbol.trim().is_empty() {
		return Err(format!("state-authority GateFact: Symbol are required"));
	}

	Ok(())
}

use crate::Model::Fact::GateFact::Struct::Struct as GateFact;
