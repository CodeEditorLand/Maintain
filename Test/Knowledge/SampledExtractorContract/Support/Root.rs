//! # Test::Knowledge::SampledExtractorContract::Support::Root: The crate root (`Element/Maintain`).

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};

/// The crate root (`Element/Maintain`).
pub(crate) fn Fn() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }
