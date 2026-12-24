//! # Test::Knowledge::SampledExtractorContract::Support::Literal_After: The first quoted string literal after `Callee(` - a simple lexical reader,

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};

/// The first quoted string literal after `Callee(` - a simple lexical reader,
/// independent of the extractor.
pub(crate) fn Fn(Text:&str, Callee:&str) -> Vec<String> {
