//! # Script::Release::Updater::Bundle::Bundle_Root: The first existing bundle root for the configured tier.

/// The first existing bundle root for the configured tier.
pub(crate) fn Fn(LandRoot:&Path, Level:&str) -> ErrorResultType<PathBuf> {

	let Candidates = [
		LandRoot.join(format!("Element/Mountain/Target/{Level}/bundle")),

		LandRoot.join(format!("Target/{Level}/bundle")),
	];

	for Each in &Candidates {
		if Each.is_dir() {
			return Ok(Each.clone());
		}
	}

	Err(RuntimeErrorEnum::Refused(format!(
		"bundle root absent: {}; run `Maintain Build` before generating the \
		 updater manifest",
		Candidates[0].display()
	)))
}

use std::path::{
	Path,
	PathBuf,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
