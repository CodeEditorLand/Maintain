//! # Test::Knowledge::SampledExtractorContract::Support::Upstream: The pinned VS Code TypeScript source root.

/// The pinned VS Code TypeScript source root.
pub(crate) fn Fn() -> PathBuf {
	crate::Support::LandRoot::Fn()
		.join("Dependency/Microsoft/Dependency/Editor/src")
}

use std::path::PathBuf;
use Derive::Command::Extract as CommandExtract;
use Derive::Registration::Extract as RegistrationExtract;
