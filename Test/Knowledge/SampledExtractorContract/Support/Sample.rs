//! # Test::Knowledge::SampledExtractorContract::Support::Sample: Deterministic stratified sample: every `len / Max`-th file, at most `Max`.

/// Deterministic stratified sample: every `len / Max`-th file, at most `Max`.
pub(crate) fn Fn(
	Files:&[(PathBuf, String)],

	Max:usize,
) -> Vec<(PathBuf, String)> {

	let Stride = std::cmp::max(1, Files.len() / Max.max(1));

	Files.iter().step_by(Stride).take(Max).cloned().collect()
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
