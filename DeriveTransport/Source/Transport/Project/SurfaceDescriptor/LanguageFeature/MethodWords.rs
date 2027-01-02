//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::MethodWords: the lowercase words of one fact method after stripping its markers
//!
//! ## Contract
//!
//! - `Fn(Method, Strips, Suffixes) -> Vec<String>`: splits the method through
//!   `SplitWords::Fn`, drops one leading strip word and one trailing suffix
//!   word when present.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// The lowercase words of one fact method after stripping its leading and
/// trailing marker words.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Method: &str,

	Strips: &[&str],

	Suffixes: &[&str],
) -> Vec<String> {
	let mut Words = SplitWords::Fn(Method);

	if let Some(First) = Words.first().cloned() {
		if Strips.contains(&First.as_str()) {
			Words.remove(0);
		}
	}

	if let Some(Last) = Words.last().cloned() {
		if Suffixes.contains(&Last.as_str()) {
			Words.pop();
		}
	}

	Words
}

use super::SplitWords;
