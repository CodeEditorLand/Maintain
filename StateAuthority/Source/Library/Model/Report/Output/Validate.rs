//! # StateAuthority::Model::Report::Output::Validate: validate one Output row

/// Validates the state-authority output: schema/domain/version tags, summary
/// count and digest.
pub fn Fn(Body: &Output) -> Result<(), String> {
	if Body.Schema != Schema {
		return Err(format!(
			"state-authority schema `{}`, expected `{Schema}`",
			Body.Schema
		));
	}

	if Body.Domain != Domain_ID {
		return Err(format!(
			"state-authority domain `{}`, expected `{Domain_ID}`",
			Body.Domain
		));
	}

	if Body.Version != Version {
		return Err(format!(
			"state-authority version `{}`, expected `{Version}`",
			Body.Version
		));
	}

	if Body.Digest.trim().is_empty() {
		return Err(String::from("state-authority output: Digest is required"));
	}

	if Body.Summary.Domains != Body.Domains.len() {
		return Err(format!(
			"state-authority summary domains {} != domain rows {}",
			Body.Summary.Domains,
			Body.Domains.len()
		));
	}

	for Row in &Body.Domains {
		if Row.Domain.trim().is_empty() || Row.Authority.trim().is_empty() {
			return Err(format!(
				"state-authority domain `{}`: Domain and Authority are required",
				Row.Domain
			));
		}
	}

	Ok(())
}

use crate::Constant::Identity::Domain_ID::Const as Domain_ID;
use crate::Constant::Identity::Schema::Const as Schema;
use crate::Constant::Identity::Version::Const as Version;
use crate::Model::Report::Output::Struct::Struct as Output;
