//! # StateAuthority::Model::Report::DerivedFrom::Validate: validate one DerivedFrom row

/// Validates one DerivedFrom row: UpstreamServices, CocoonOwnershipPolicy,
/// SkyBridgeDirectory are required.
pub fn Fn(Body: &DerivedFrom) -> Result<(), String> {
	if Body.UpstreamServices.trim().is_empty()
		|| Body.CocoonOwnershipPolicy.trim().is_empty()
		|| Body.SkyBridgeDirectory.trim().is_empty()
	{
		return Err(format!(
			"state-authority DerivedFrom: UpstreamServices, CocoonOwnershipPolicy, SkyBridgeDirectory are required"
		));
	}

	Ok(())
}

use crate::Model::Report::DerivedFrom::Struct::Struct as DerivedFrom;
