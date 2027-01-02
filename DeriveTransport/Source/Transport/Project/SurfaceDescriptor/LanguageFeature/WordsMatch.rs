//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::WordsMatch: whether every variant word matches a method word
//!
//! ## Contract
//!
//! - `Fn(Variant, Method) -> bool`: every variant word must match a method word
//!   through `WordMatches::Fn`; an empty method matches nothing and a missing
//!   `document` token is tolerated when the variant has more than one word.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// Whether every variant word matches a method word, tolerating a missing
/// `document` token.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Variant: &[String],
	Method: &[String],
) -> bool {
	if Method.is_empty() {
		return false;
	}

	let Missing_Document = Variant.len() > 1
		&& Variant.iter().any(|Each| Each == "document")
		&& !Method.iter().any(|Each| Each == "document");

	Variant.iter().all(|Word| {
		if Missing_Document && Word == "document" {
			return true;
		}

		Method.iter().any(|Each| WordMatches::Fn(Word, Each))
	})
}

use super::WordMatches;
