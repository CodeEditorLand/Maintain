//! # CLI::Run::Generate::Manual: generate or verify the build manual

/// Generate or verify the build manual for every profile, flavor, shell and
/// icon.
pub fn Fn(DryRun: bool, Check: bool) -> ErrorResultType<()> {
	let Changed = crate::Manual::Run::Fn(&Root::Fn::Fn()?, DryRun, Check)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	if Check && Changed {
		eprintln!(
			"manual: Documentation/Manual is not what the build tables render"
		);

		std::process::exit(1);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
