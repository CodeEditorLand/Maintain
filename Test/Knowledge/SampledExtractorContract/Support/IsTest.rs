//! # Test::Knowledge::SampledExtractorContract::Support::IsTest: Whether a relative path names a test fixture rather than product source.

/// Whether a relative path names a test fixture rather than product source.
pub(crate) fn Fn(Relative:&str) -> bool {

	let Segments:Vec<&str> = Relative.split('/').collect();

	if Segments
		.iter()
		.any(|Each| matches!(*Each, "test" | "tests" | "__tests__"))

	{
		return true;
	}

	let Name = Segments.last().copied().unwrap_or("");

	Name.ends_with(".test.ts")

		|| Name.ends_with(".test.tsx")

		|| Name.ends_with(".test.mts")
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
