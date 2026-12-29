//! # Test::Knowledge::SampledExtractorContract::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {
	crate::Support::Root::Fn()
		.parent()
		.and_then(|Each| Each.parent())
		.expect("land root")
		.to_path_buf()
}

use std::path::PathBuf;
use Derive::Command::Extract as CommandExtract;
use Derive::Registration::Extract as RegistrationExtract;
