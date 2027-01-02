//! # StateAuthority::Model::Report::DomainRow::Validate: validate one DomainRow row

/// Validates one DomainRow row: Domain, Authority are required.
pub fn Fn(Body: &DomainRow) -> Result<(), String> {
	if Body.Domain.trim().is_empty() || Body.Authority.trim().is_empty() {
		return Err(format!(
			"state-authority DomainRow: Domain, Authority are required"
		));
	}

	Ok(())
}

use crate::Model::Report::DomainRow::Struct::Struct as DomainRow;
