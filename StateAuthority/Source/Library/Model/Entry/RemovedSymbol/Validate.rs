//! # StateAuthority::Model::Entry::RemovedSymbol::Validate: validate one RemovedSymbol row

/// Validates one RemovedSymbol row: Symbol are required.
pub fn Fn(Body: &RemovedSymbol) -> Result<(), String> {
	if Body.Symbol.trim().is_empty() {
		return Err(format!(
			"state-authority RemovedSymbol: Symbol are required"
		));
	}

	Ok(())
}

use crate::Model::Entry::RemovedSymbol::Struct::Struct as RemovedSymbol;
