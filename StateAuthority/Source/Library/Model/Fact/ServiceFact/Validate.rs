//! # StateAuthority::Model::Fact::ServiceFact::Validate: validate one ServiceFact row

/// Validates one ServiceFact row: BagKey are required.
pub fn Fn(Body: &ServiceFact) -> Result<(), String> {
	if Body.BagKey.trim().is_empty() {
		return Err(format!(
			"state-authority ServiceFact: BagKey are required"
		));
	}

	Ok(())
}

use crate::Model::Fact::ServiceFact::Struct::Struct as ServiceFact;
