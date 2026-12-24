//! # Test::Knowledge::SampledExtractorContract::Support::Upstream: The pinned VS Code TypeScript source root.

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};

/// The pinned VS Code TypeScript source root.
pub(crate) fn Fn() -> PathBuf {
	crate::Support::LandRoot::Fn().join("Dependency/Microsoft/Dependency/Editor/src")
}
