//! # Build::Driver::Verify::Resources: Resource expectations for the crawled graph.

/// Resource expectations for the crawled graph.
#[derive(Debug, Serialize)]
pub(crate) struct VerifyResources<'a> {
	/// Minimum number of crawled resource nodes.
	pub(super) Min: usize,

	/// URL substrings that must appear in the crawled graph.
	pub(super) Required: &'a [String],
}

use serde::Serialize;

use self::VerifyResources as Resources;
