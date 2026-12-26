//! # CLI::Run::Generate::Manual: generate or verify the build manual

/// Generate or verify the build manual for every profile, flavor, shell and
/// icon.
pub fn Fn(DryRun:bool, Check:bool) -> Type<()> {
	if Check
		&& crate::Manual::Run::Fn(&Root::Fn::Fn()?, DryRun, Check)
			.map_err(crate::Runtime::Error::Enum::Refused)?
	{
		eprintln!(
			"manual: Documentation/Manual is not what the build tables render"
		);

		std::process::exit(1);
	}

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
